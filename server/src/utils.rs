use actix_web::HttpMessage;
use actix_web::{dev::ServiceRequest, web};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

/// JWT Claims 结构体
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: i32,         // 用户ID
    pub exp: usize,       // 过期时间
    pub username: String, // 用户名
}

/// JWT 认证错误类型
#[derive(Debug)]
pub enum AuthError {
    InvalidToken,
    ExpiredToken,
}

/// JWT 工具结构体
/// 用于生成和验证 JWT Token
pub struct JwtUtil;

impl<'a> JwtUtil {
    /// 生成 JWT Token
    pub fn generate_token(
        user_id: i32,
        username: String,
        secret: &str,
    ) -> Result<String, jsonwebtoken::errors::Error> {
        let expiration = Utc::now()
            .checked_add_signed(Duration::hours(24)) // 24小时过期
            .expect("valid timestamp")
            .timestamp() as usize;

        let claims = Claims {
            sub: user_id,
            username,
            exp: expiration,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_ref()),
        )
    }

    /// 验证 JWT Token
    pub fn validate_token(token: &str, secret: &str) -> Result<i32, AuthError> {
        let validation = Validation::new(Algorithm::HS256);

        match decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_ref()),
            &validation,
        ) {
            Ok(claim) => Ok(claim.claims.sub),
            Err(err) => match err.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => Err(AuthError::ExpiredToken),
                _ => Err(AuthError::InvalidToken),
            },
        }
    }
}

/// 认证中间件
pub async fn validator(
    req: ServiceRequest,
    credentials: BearerAuth,
) -> Result<ServiceRequest, (actix_web::Error, ServiceRequest)> {
    let token = credentials.token();
    let jwt_secret = req.app_data::<web::Data<String>>().unwrap().as_ref();
    match JwtUtil::validate_token(token, jwt_secret) {
        Ok(user_id) => {
            req.extensions_mut().insert(user_id);
        }
        Err(AuthError::ExpiredToken) => {
            return Err((actix_web::error::ErrorUnauthorized("token expired"), req));
        }
        Err(AuthError::InvalidToken) => {
            return Err((actix_web::error::ErrorUnauthorized("invalid token"), req));
        }
    }

    Ok(req)
}
