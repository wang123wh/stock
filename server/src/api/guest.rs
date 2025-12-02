use actix_web::{HttpResponse, Responder, get, web};
use chrono::NaiveDateTime;
use serde::Deserialize;
use sqlx::{MySqlPool, Row, mysql::MySqlRow};

use crate::sql_script::SqlScript;

#[get("/index")]
async fn index(db: web::Data<MySqlPool>) -> std::io::Result<impl Responder> {
    let rows: Vec<MySqlRow> = sqlx::query("SHOW TABLES;")
        .fetch_all(db.get_ref())
        .await
        .map_err(|e| {
            log::error!("Database query failed: {}", e);
            std::io::Error::new(std::io::ErrorKind::Other, "Database query failed")
        })?;
    Ok(format!(
        "Database connection successful: {}",
        rows.iter()
            .map(|r| r.get::<String, _>(0))
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

#[derive(serde::Deserialize)]
struct MarketQueryParam {
    r#type: String,
}
#[get("/market")]
async fn market_overview(
    market_type: web::Query<MarketQueryParam>,
    db: web::Data<MySqlPool>,
) -> impl Responder {
    let market_type = market_type.into_inner().r#type;
    let query_result = SqlScript::select_stock_overview_by_market_type(&db, &market_type).await;
    match query_result {
        Ok(stocks) => HttpResponse::Ok().json(stocks),
        Err(e) => {
            log::error!("Failed to fetch market data: {}", e);
            HttpResponse::InternalServerError().body("Failed to fetch market data")
        }
    }
}
#[derive(serde::Deserialize)]
struct IdQueryParam {
    id: i32,
}

#[derive(serde::Deserialize)]
struct PageQueryParam {
    id: i32,
    page: Option<u32>,
    size: Option<u32>,
}

#[get("/stock/events")]
async fn get_stock_events(
    query_param: web::Query<PageQueryParam>,
    db: web::Data<MySqlPool>,
) -> impl Responder {
    match SqlScript::select_event_page_by_stock_id(
        &db,
        query_param.id,
        query_param.page,
        query_param.size,
    )
    .await
    {
        Ok(events) => HttpResponse::Ok().json(events),
        Err(e) => {
            log::error!("Failed to fetch stock events: {}", e);
            HttpResponse::InternalServerError().body("Failed to fetch stock events")
        }
    }
}

#[get("/stock/executives")]
async fn get_stock_executives(
    query_param: web::Query<PageQueryParam>,
    db: web::Data<MySqlPool>,
) -> impl Responder {
    let (id, page, size) = (query_param.id, query_param.page, query_param.size);
    match SqlScript::select_executives_page_by_stock_id(&db, id, page, size).await {
        Ok(executives) => HttpResponse::Ok().json(executives),
        Err(e) => {
            log::error!("Failed to fetch stock executives: {}", e);
            HttpResponse::InternalServerError().body("Failed to fetch stock executives")
        }
    }
}

#[get("/stock/shareholders")]
async fn get_stock_shareholders(
    query_param: web::Query<PageQueryParam>,
    db: web::Data<MySqlPool>,
) -> impl Responder {
    let (id, page, size) = (query_param.id, query_param.page, query_param.size);
    match SqlScript::select_shareholders_page_by_stock_id(&db, id, page, size).await {
        Ok(shareholders) => HttpResponse::Ok().json(shareholders),
        Err(e) => {
            log::error!("Failed to fetch stock shareholders: {}", e);
            HttpResponse::InternalServerError().body("Failed to fetch stock shareholders")
        }
    }
}

#[get("/stock/basic")]
async fn get_stock_basic_info(
    query_param: web::Query<IdQueryParam>,
    db: web::Data<MySqlPool>,
) -> impl Responder {
    let query_result = SqlScript::select_stock_basic_info_by_id(&db, query_param.id).await;
    match query_result {
        Ok(Some(stock_info)) => HttpResponse::Ok().json(stock_info),
        Ok(None) => HttpResponse::NotFound().body("Stock not found"),
        Err(e) => {
            log::error!("Failed to fetch stock basic info: {}", e);
            HttpResponse::InternalServerError().body("Failed to fetch stock basic info")
        }
    }
}

#[get("/stock/categories")]
async fn get_stock_categories(
    stock_id: web::Query<IdQueryParam>,
    db: web::Data<MySqlPool>,
) -> impl Responder {
    let stock_id = stock_id.id;
    let query_result = SqlScript::select_stock_categories_by_id(&db, stock_id).await;
    match query_result {
        Ok(categories) => HttpResponse::Ok().json(categories),
        Err(e) => {
            log::error!("Failed to fetch stock categories: {}", e);
            HttpResponse::InternalServerError().body("Failed to fetch stock categories")
        }
    }
}

#[derive(Deserialize)]
pub struct DateQueryParam {
    pub stock_id: i32,
    pub start_date: Option<NaiveDateTime>,
    pub end_date: Option<NaiveDateTime>,
}

#[derive(Deserialize)]
pub struct YearQueryParam {
    pub stock_id: i32,
    pub start_year: Option<i32>,
}

#[get("/stock/executive-transactions")]
async fn get_stock_executive_transactions(
    query: web::Query<DateQueryParam>,
    pool: web::Data<MySqlPool>,
) -> impl Responder {
    match SqlScript::select_executive_transactions_by_stock_id(
        &pool,
        query.stock_id,
        query.start_date,
        query.end_date,
    )
    .await
    {
        Ok(transactions) => HttpResponse::Ok().json(transactions),
        Err(e) => {
            log::error!("Failed to fetch executive transactions: {}", e);
            HttpResponse::InternalServerError().body("Failed to fetch executive transactions")
        }
    }
}

#[get("/stock/dividends")]
async fn get_stock_dividends(
    query: web::Query<YearQueryParam>,
    pool: web::Data<MySqlPool>,
) -> impl Responder {
    match SqlScript::select_dividends_by_stock_id(&pool, query.stock_id, query.start_year).await {
        Ok(dividends) => HttpResponse::Ok().json(dividends),
        Err(e) => {
            log::error!("Failed to fetch dividends: {}", e);
            HttpResponse::InternalServerError().body("Failed to fetch dividends")
        }
    }
}

#[get("/stock/history")]
async fn get_stock_history(
    query: web::Query<DateQueryParam>,
    pool: web::Data<MySqlPool>,
) -> impl Responder {
    match SqlScript::select_stock_history_by_stock_id(
        &pool,
        query.stock_id,
        query.start_date,
        query.end_date,
    )
    .await
    {
        Ok(history) => HttpResponse::Ok().json(history),
        Err(e) => {
            log::error!("Failed to fetch stock history: {}", e);
            HttpResponse::InternalServerError().body("Failed to fetch stock history")
        }
    }
}
#[derive(Deserialize)]
pub struct CodeQueryParam {
    pub stock_code: String,
}
#[get("/stock/status")]
async fn get_stock_status(
    query: web::Query<CodeQueryParam>,
    pool: web::Data<MySqlPool>,
) -> impl Responder {
    match SqlScript::select_stock_status_by_code(&pool, query.stock_code.as_str()).await {
        Ok(Some(stock_status)) => HttpResponse::Ok().json(stock_status),
        Ok(None) => HttpResponse::NotFound().body("Stock not found"),
        Err(e) => {
            log::error!("Failed to fetch stock status: {}", e);
            HttpResponse::InternalServerError().body("Failed to fetch stock status")
        }
    }
}
