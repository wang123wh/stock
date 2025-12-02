use shared_lib::*;
use sqlx::MySqlPool;

use crate::sql_script::SqlScript;

pub mod guest;
pub mod user;

const MAX_DAILY_CHANGE: f32 = 0.1;
// 验证股票信息
pub async fn validate_stock(
    pool: &MySqlPool,
    stock_id: Option<i32>,
    stock_code: Option<String>,
) -> Result<Stock, actix_web::Error> {
    match (stock_id, stock_code) {
        (Some(stock_id), _) => match SqlScript::select_stock_by_id(pool, stock_id).await {
            Ok(Some(stock)) => Ok(stock),
            Ok(None) => Err(actix_web::error::ErrorBadRequest("Stock not found")),
            Err(e) => {
                log::error!("Failed to select stock by id: {}", e);
                Err(actix_web::error::ErrorInternalServerError(e))
            }
        },
        (None, Some(stock_code)) => {
            match SqlScript::select_stock_by_code(pool, stock_code.as_str()).await {
                Ok(Some(stock)) => Ok(stock),
                Ok(None) => Err(actix_web::error::ErrorBadRequest("Stock not found")),
                Err(e) => {
                    log::error!("Failed to select stock by code: {}", e);
                    Err(actix_web::error::ErrorInternalServerError(e))
                }
            }
        }
        (None, None) => Err(actix_web::error::ErrorBadRequest(
            "Stock id or code is required",
        )),
    }
}

// 验证用户信息
pub async fn validate_user(pool: &MySqlPool, user_id: i32) -> Result<User, actix_web::Error> {
    match SqlScript::select_user_by_id(pool, user_id).await {
        Ok(Some(user)) => Ok(user),
        Ok(None) => Err(actix_web::error::ErrorUnauthorized("User not found")),
        Err(e) => {
            log::error!("Failed to select user by id: {}", e);
            Err(actix_web::error::ErrorInternalServerError(e))
        }
    }
}

// 验证交易参数
pub async fn validate_trade_params(
    pool: &MySqlPool,
    user_id: i32,
    stock: &Stock,
    order_type: &str,
    quantity: i32,
    price: f32,
) -> Result<(bool, i32, &'static str), sqlx::Error> {
    if quantity == 0 {
        return Ok((false, 0, "Quantity must be greater than 0"));
    }
    // 检查委托数量为100的整数倍
    if quantity % 100 != 0 {
        let order_id = SqlScript::create_order(
            pool,
            user_id,
            stock.stock_id,
            order_type,
            price,
            "CANCELLED",
            quantity,
            None,
            None,
        )
        .await?;
        return Ok((false, order_id, "Quantity must be a multiple of 100"));
    }

    // 检查价格是否超出涨跌幅限制
    if (price - stock.current_price).abs() / stock.current_price > MAX_DAILY_CHANGE {
        let order_id = SqlScript::create_order(
            pool,
            user_id,
            stock.stock_id,
            order_type,
            price,
            "PENDING",
            quantity,
            None,
            None,
        )
        .await?;
        return Ok((false, order_id, "Price must be within 10% of current price"));
    }

    Ok((true, 0, ""))
}

// 处理交易逻辑
pub async fn process_trade(
    pool: &MySqlPool,
    user: User,
    stock: Stock,
    order_type: &str,
    quantity: i32,
    price: f32,
) -> Result<TradeResponseData, actix_web::Error> {
    match order_type {
        "BUY" => process_buy(pool, user, stock, quantity, price).await,
        "SELL" => process_sell(pool, user, stock, quantity, price).await,
        _ => Err(actix_web::error::ErrorBadRequest("Invalid order type")),
    }
}

pub async fn process_buy(
    pool: &MySqlPool,
    user: User,
    stock: Stock,
    quantity: i32,
    price: f32,
) -> Result<TradeResponseData, actix_web::error::Error> {
    let transaction = pool.begin().await.map_err(|e| {
        log::error!("Failed to begin transaction: {}", e);
        actix_web::error::ErrorInternalServerError(e)
    })?;

    // 计算总金额
    let total_cost = price * quantity as f32;

    // 检查用户余额是否足够
    if user.balance < total_cost {
        return Err(actix_web::error::ErrorBadRequest("余额不足"));
    }

    // 更新用户余额
    let new_balance = user.balance - total_cost;
    SqlScript::update_user_balance(pool, user.user_id, new_balance)
        .await
        .map_err(|e| {
            log::error!("Failed to update user balance: {}", e);
            actix_web::error::ErrorInternalServerError(e)
        })?;

    // 获取当前持仓
    let current_holding = SqlScript::select_holding_by_id(pool, user.user_id, stock.stock_id)
        .await
        .map_err(|e| {
            log::error!("Failed to get current holdings: {}", e);
            actix_web::error::ErrorInternalServerError(e)
        })?;

    let old_avg_cost = current_holding.as_ref().map(|h| h.avg_cost).unwrap_or(0.0);
    let old_quantity = current_holding.map(|h| h.quantity).unwrap_or(0);
    // 计算新持仓数量
    let new_quantity = old_quantity + quantity;
    // 计算新持仓均价
    let new_avg_cost = if new_quantity > 0 {
        (old_quantity as f32 * old_avg_cost + total_cost) / new_quantity as f32
    } else {
        old_avg_cost
    };

    // 更新持仓
    SqlScript::update_holding(
        pool,
        user.user_id,
        stock.stock_id,
        new_quantity,
        new_avg_cost,
    )
    .await
    .map_err(|e| {
        log::error!("Failed to update holding: {}", e);
        actix_web::error::ErrorInternalServerError(e)
    })?;
    // 创建订单
    let order_id = SqlScript::create_order(
        pool,
        user.user_id,
        stock.stock_id,
        "BUY",
        price,
        "EXECUTED",
        quantity,
        None,
        Some(new_balance),
    )
    .await
    .map_err(|e| {
        log::error!("Failed to create order: {} {} ", e, line!());
        actix_web::error::ErrorInternalServerError(e)
    })?;

    // 提交事务
    transaction.commit().await.map_err(|e| {
        log::error!("Failed to commit transaction: {} {}", e, line!());
        actix_web::error::ErrorInternalServerError(e)
    })?;

    Ok(TradeResponseData {
        order_id,
        updated_balance: new_balance,
    })
}

pub async fn process_sell(
    pool: &MySqlPool,
    user: User,
    stock: Stock,
    quantity: i32,
    price: f32,
) -> Result<TradeResponseData, actix_web::error::Error> {
    let transaction = pool.begin().await.map_err(|e| {
        log::error!("Failed to begin transaction: {}", e);
        actix_web::error::ErrorInternalServerError(e)
    })?;

    // 获取当前持仓
    let current_holding = SqlScript::select_holding_by_id(pool, user.user_id, stock.stock_id)
        .await
        .map_err(|e| {
            log::error!("Failed to get current holdings: {}", e);
            actix_web::error::ErrorInternalServerError(e)
        })?;

    // 检查持仓是否足够
    let current_quantity = current_holding.as_ref().map(|h| h.quantity).unwrap_or(0);
    let current_avg_cost = current_holding.map(|h| h.avg_cost).unwrap_or(0.0);
    if current_quantity < quantity {
        return Err(actix_web::error::ErrorBadRequest("insufficient holdings"));
    }

    // 计算总金额
    let total_income = price * quantity as f32;

    // 更新用户余额
    let new_balance = user.balance + total_income;
    SqlScript::update_user_balance(pool, user.user_id, new_balance)
        .await
        .map_err(|e| {
            log::error!("Failed to update user balance: {}", e);
            actix_web::error::ErrorInternalServerError(e)
        })?;

    // 计算新持仓数量
    let new_quantity = current_quantity - quantity;
    // 计算新持仓均价
    let new_avg_cost = if new_quantity > 0 {
        (current_quantity as f32 * current_avg_cost - total_income) / new_quantity as f32
    } else {
        current_avg_cost
    };

    // 更新持仓
    SqlScript::update_holding(
        pool,
        user.user_id,
        stock.stock_id,
        new_quantity,
        new_avg_cost,
    )
    .await
    .map_err(|e| {
        log::error!("Failed to update holding: {}", e);
        actix_web::error::ErrorInternalServerError(e)
    })?;

    // 创建订单
    let order_id = SqlScript::create_order(
        pool,
        user.user_id,
        stock.stock_id,
        "sell",
        price,
        "EXECUTED",
        quantity,
        Some(total_income),
        Some(new_balance),
    )
    .await
    .map_err(|e| {
        log::error!("Failed to create order: {} {} ", e, line!());
        actix_web::error::ErrorInternalServerError(e)
    })?;

    // 提交事务
    transaction.commit().await.map_err(|e| {
        log::error!("Failed to commit transaction: {}", e);
        actix_web::error::ErrorInternalServerError(e)
    })?;

    Ok(TradeResponseData {
        order_id,
        updated_balance: new_balance,
    })
}
