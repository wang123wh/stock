use actix_web::{HttpMessage, HttpResponse, Responder, get, post, web};
use chrono::NaiveDateTime;
use sqlx::MySqlPool;

use super::*;
use crate::{sql_script::SqlScript, utils::JwtUtil};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct RegisterRequest {
    username: String,
    password: String,
    confirm_password: String,
}

#[post("/register")]
async fn register(
    pool: web::Data<MySqlPool>,
    info: web::Json<RegisterRequest>,
) -> Result<HttpResponse, actix_web::error::Error> {
    if info.password != info.confirm_password {
        return Err(actix_web::error::ErrorBadRequest("Passwords do not match"));
    }
    let hashed_password = format!("{:x}", md5::compute(&info.password));
    match SqlScript::create_user(&pool, &info.username, &hashed_password).await {
        Err(e) => {
            log::error!("Failed to create user: {}", e);
            return Err(actix_web::error::ErrorInternalServerError(
                "Failed to create user",
            ));
        }
        Ok(_) => {
            return Ok(HttpResponse::Ok().json(ApiResponse::<()> {
                success: true,
                message: "User created successfully",
                data: None,
            }));
        }
    }
}

#[derive(serde::Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(serde::Serialize)]
struct LoginResponse {
    token: String,
    user: User,
}

#[post("/login")]
async fn login(
    pool: web::Data<MySqlPool>,
    jwt_secret: web::Data<String>,
    info: web::Json<LoginRequest>,
) -> impl Responder {
    let hashed_password = format!("{:x}", md5::compute(&info.password));
    match SqlScript::select_user_by_name_passwd(&pool, &info.username, &hashed_password).await {
        Ok(Some(user)) => {
            let info = info.0;
            let token =
                match JwtUtil::generate_token(user.user_id, info.username, jwt_secret.as_ref()) {
                    Ok(token) => token,
                    Err(e) => {
                        log::error!("Failed to generate token: {}", e);
                        return HttpResponse::InternalServerError().json(ApiResponse::<u8> {
                            success: false,
                            message: "Failed to generate token",
                            data: None,
                        });
                    }
                };
            HttpResponse::Ok().json(ApiResponse::<LoginResponse> {
                success: true,
                message: "Login successful",
                data: Some(LoginResponse { token, user }),
            })
        }
        Ok(None) => HttpResponse::Unauthorized().json(ApiResponse::<()> {
            success: false,
            message: "Invalid username or password",
            data: None,
        }),
        Err(e) => {
            log::error!("Failed to login user: {}", e);
            HttpResponse::InternalServerError().json(ApiResponse::<()> {
                success: false,
                message: "Failed to login user",
                data: None,
            })
        }
    }
}

#[post("/logout")]
async fn logout() -> impl Responder {
    HttpResponse::Ok().json(ApiResponse::<()> {
        success: true,
        message: "Logout successful",
        data: None,
    })
}

#[derive(serde::Deserialize)]
struct TradeRequest {
    pub stock_id: Option<i32>,
    pub stock_code: Option<String>,
    pub order_type: String,
    pub quantity: i32,
    pub price: f32,
}

#[post("/trade")]
async fn trade(
    pool: web::Data<MySqlPool>,
    info: web::Json<TradeRequest>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, actix_web::Error> {
    // 从请求中提取用户ID
    let extension = req.extensions();
    let user_id = extension.get::<i32>().unwrap();
    let info = info.0;

    // 验证股票信息
    let stock = match validate_stock(&pool, info.stock_id, info.stock_code).await {
        Ok(stock) => stock,
        Err(e) => {
            log::error!("Failed to select stock by id or code: {}", e);
            return Err(actix_web::error::ErrorBadRequest(e));
        }
    };

    // 验证用户信息
    let user = match validate_user(&pool, *user_id).await {
        Ok(user) => user,
        Err(e) => {
            log::error!("Failed to select user by id: {}", e);
            return Err(actix_web::error::ErrorUnauthorized(e));
        }
    };

    // 验证交易参数
    let (is_valid, order_id, message) = match validate_trade_params(
        &pool,
        *user_id,
        &stock,
        &info.order_type,
        info.quantity,
        info.price,
    )
    .await
    {
        Ok(d) => d,
        Err(e) => {
            log::error!("Failed to validate trade params: {}", e);
            return Err(actix_web::error::ErrorInternalServerError(
                "Failed to validate trade params",
            ));
        }
    };

    // 如果参数无效，返回错误响应
    if !is_valid {
        return Ok(HttpResponse::Ok().json(ApiResponse::<i32> {
            success: false,
            message,
            data: Some(order_id),
        }));
    }

    // 处理交易
    let trade_response = process_trade(
        &pool,
        user,
        stock,
        &info.order_type,
        info.quantity,
        info.price,
    )
    .await?;

    Ok(HttpResponse::Ok().json(ApiResponse::<TradeResponseData> {
        success: true,
        message: "Trade successful",
        data: Some(trade_response),
    }))
}

#[derive(serde::Deserialize)]
struct HoldingsParam {
    category: Option<String>,
}

#[get("/user/holdings")]
async fn get_holdings(
    pool: web::Data<MySqlPool>,
    req: actix_web::HttpRequest,
    param: web::Query<HoldingsParam>,
) -> Result<HttpResponse, actix_web::error::Error> {
    // 从请求中提取用户ID
    let extension = req.extensions();
    let user_id = extension.get::<i32>().unwrap();
    let holdings = SqlScript::select_holdings(&pool, *user_id, param.category.as_deref())
        .await
        .map_err(|e| {
            log::error!("Failed to get holdings: {}", e);
            actix_web::error::ErrorInternalServerError(e)
        })?;
    Ok(HttpResponse::Ok().json(holdings))
}

#[get("/user/orders")]
async fn get_orders(
    pool: web::Data<MySqlPool>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, actix_web::error::Error> {
    // 从请求中提取用户ID
    let extension = req.extensions();
    let user_id = extension.get::<i32>().unwrap();
    let orders = SqlScript::select_orders(&pool, *user_id)
        .await
        .map_err(|e| {
            log::error!("Failed to get orders: {}", e);
            actix_web::error::ErrorInternalServerError(e)
        })?;
    Ok(HttpResponse::Ok().json(orders))
}
#[derive(serde::Deserialize)]
struct AnalyzeOrdersParam {
    start_date: Option<NaiveDateTime>,
}
#[get("/user/analyze")]
async fn analyze_orders(
    pool: web::Data<MySqlPool>,
    req: actix_web::HttpRequest,
    param: web::Query<AnalyzeOrdersParam>,
) -> Result<HttpResponse, actix_web::error::Error> {
    let user_id = req.extensions().get::<i32>().unwrap().clone();
    let start_date = param.start_date;
    let analyzing_results = SqlScript::analyze_orders(&pool, user_id, start_date)
        .await
        .map_err(|e| {
            log::error!("Failed to analyze orders: {}", e);
            actix_web::error::ErrorInternalServerError(e)
        })?;
    Ok(HttpResponse::Ok().json(analyzing_results))
}
