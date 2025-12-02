use actix_cors::Cors;
use actix_web::{App, HttpServer, web};
use actix_web_httpauth::middleware::HttpAuthentication;
use sqlx::MySqlPool;
use std::{env, io};

use crate::api::{guest, user};

mod api;
mod sql_script;
mod utils;

#[actix_web::main]
async fn main() -> io::Result<()> {
    // 根据环境变量加载不同的.env文件
    let env_file = match env::var("APP_ENV").unwrap_or("dev".to_string()).as_str() {
        "rel" => ".env.release",
        _ => ".env.dev",
    };

    dotenvy::from_filename(env_file).ok();
    let debug_mode = env::var("DEBUG").unwrap_or("false".to_string()) == "true";
    // initialize logger
    env_logger::init_from_env(env_logger::Env::new().default_filter_or(if debug_mode {
        "debug"
    } else {
        "info"
    }));

    log::info!("setting up app from environment");
    let server_host = env::var("SERVER_HOST").expect("SERVER_HOST is not set in .env file");
    let server_port = env::var("SERVER_PORT").expect("SERVER_PORT is not set in .env file");
    let server_port: u16 = server_port.parse().unwrap();
    let database_url =
        env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env or environment");

    let pool = MySqlPool::connect(&database_url)
        .await
        .expect("failed to create database connection pool");

    log::info!("initializing database connection");

    let shared_db_pool = web::Data::new(pool);
    let shared_jwt_secret = web::Data::new(
        env::var("JWT_SECRET").expect("JWT_SECRET must be set in .env or environment"),
    );

    log::info!("starting HTTP server at http://{server_host}:{server_port}");

    HttpServer::new(move || {
        App::new()
            .app_data(shared_db_pool.clone())
            .app_data(shared_jwt_secret.clone())
            .service(guest::index)
            .service(
                // without authentication
                web::scope("/api")
                    .service(user::register)
                    .service(guest::market_overview)
                    .service(guest::get_stock_events)
                    .service(guest::get_stock_executives)
                    .service(guest::get_stock_shareholders)
                    .service(guest::get_stock_executive_transactions)
                    .service(guest::get_stock_dividends)
                    .service(guest::get_stock_basic_info)
                    .service(guest::get_stock_categories)
                    .service(guest::get_stock_history)
                    .service(guest::get_stock_status)
                    .service(user::login),
            )
            .service(
                // with authentication
                web::scope("/auth")
                    .wrap(HttpAuthentication::bearer(utils::validator))
                    .service(user::logout)
                    .service(user::trade)
                    .service(user::get_holdings)
                    .service(user::get_orders)
                    .service(user::analyze_orders),
            )
            .wrap(
                Cors::default()
                    .allow_any_origin()
                    .allow_any_method()
                    .allow_any_header()
                    .supports_credentials()
                    .max_age(3600),
            )
    })
    .bind((server_host, server_port))?
    .workers(2)
    .run()
    .await
}
