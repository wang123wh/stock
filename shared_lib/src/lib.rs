use chrono::NaiveDateTime;
use serde::Serialize;

#[derive(Serialize, sqlx::FromRow, Debug)]
pub struct StockQuote {
    pub quote_id: i32,
    pub stock_id: i32,
    pub current_price: f32,
    pub volume: i32,
    pub turnover: f32,
    pub market_cap: f32,
    pub turnover_rate: f32,
    pub change: f32,
    pub change_rate: f32,
    pub created_time: NaiveDateTime,
}
#[derive(Serialize)]
pub struct StockStatus {
    pub stock_id: i32,
    pub stock_code: String,
    pub stock_name: String,
    pub current_price: f32,
    pub change: f32,
}

#[derive(Serialize)]
pub struct User {
    pub user_id: i32,
    pub username: String,
    // pub password: String,
    pub balance: f32,
    // pub created_time: NaiveDateTime,
}

pub struct Stock {
    pub stock_id: i32,
    // pub stock_code: String,
    // pub stock_name: String,
    // pub market_type: String,
    pub current_price: f32,
    // pub listing_date: NaiveDateTime,
}

/// ## 股票概览
#[derive(Serialize)]
pub struct StockOverview {
    pub stock_id: i32,
    /// 股票代码
    pub stock_code: String,
    /// 股票名称
    pub stock_name: String,
    /// 开盘价
    pub open_price: f32,
    /// 当前价
    pub current_price: f32,
    /// 最高价
    pub high_price: f32,
    /// 最低价
    pub low_price: f32,
    /// 涨跌幅
    pub change: f32,
    /// 涨跌率
    pub change_rate: f32,
    /// 成交量
    pub volume: i32,
    /// 成交额
    pub turnover: f32,
    /// 市值
    pub market_cap: f32,
    /// 换手率
    pub turnover_rate: f32,
}

/// ## 个股信息
#[derive(Serialize)]
pub struct StockInfo {
    pub stock_id: i32,
    /// 股票代码
    pub stock_code: String,
    /// 股票名称
    pub stock_name: String,
    /// 总股本
    pub total_shares: f32,
    /// 每股收益
    pub eps: f32,
    /// 市盈率
    pub pe_ratio: f32,
    /// 每股净资产
    pub navps: i32,
    /// 市净率
    pub pb_ratio: f32,
    /// 股东人数
    pub shareholder_count: Option<i64>,
}

#[derive(Serialize)]
pub struct Industry {
    pub industry_id: i32,
    pub industry_name: String,
}

#[derive(Serialize)]
pub struct Concept {
    pub concept_id: i32,
    pub concept_name: String,
}

#[derive(serde::Serialize)]
pub struct Category {
    pub concepts: Vec<Concept>,
    pub industries: Vec<Industry>,
}

#[derive(Serialize)]
pub struct Shareholder {
    pub shareholder_id: i32,
    pub stock_id: i32,
    pub shareholder_name: String,
    pub share_quantity: f32,
    pub proportion: f32,
    pub update_time: NaiveDateTime,
}

#[derive(Serialize)]
pub struct Info<T: Serialize> {
    pub total: i64,
    pub data: Vec<T>,
}

#[derive(Serialize)]
pub struct Executive {
    pub executive_id: i32,
    pub stock_id: i32,
    pub executive_name: String,
    pub position: String,
    pub salary: f32,
    pub share_quantity: f32,
}

#[derive(sqlx::FromRow, Serialize)]
pub struct ExecutiveShareChange {
    pub executive_name: String,
    pub change_date: NaiveDateTime,
    pub change_quantity: f32,
    pub after_change_quantity: f32,
    pub change_type: String,
}

#[derive(sqlx::FromRow, Serialize)]
pub struct Dividend {
    pub dividend_id: i32,
    pub stock_id: i32,
    pub plan: String,
    pub ex_dividend_date: NaiveDateTime,
    pub payment_date: NaiveDateTime,
    pub announcement_date: NaiveDateTime,
}

#[derive(Serialize)]
pub struct Event {
    pub event_id: i32,
    pub stock_id: i32,
    pub event_date: NaiveDateTime,
    pub event_content: String,
    pub event_type: String,
}

#[derive(serde::Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub message: &'static str,
    pub data: Option<T>,
}
pub struct Holding {
    pub quantity: i32,
    pub avg_cost: f32,
}
#[derive(Serialize, Debug)]
pub struct HoldingDetail {
    /// 股票代码
    pub stock_code: String,
    /// 股票名称
    pub stock_name: String,
    /// 持仓数量
    pub quantity: i32,
    /// 持仓成本
    pub avg_cost: f32,
    /// 持仓盈亏率
    pub profit_rate: Option<f64>,
    /// 持仓盈亏
    pub profit: Option<f64>,
    /// 当前价
    pub current_price: f32,
}

#[derive(serde::Serialize)]
pub struct Order {
    pub stock_name: String,
    pub stock_code: String,
    pub order_type: String,
    pub quantity: i32,
    pub price: f32,
    pub created_time: NaiveDateTime,
    pub status: String,
}

#[derive(serde::Serialize)]
pub struct AnalyzingResult {
    pub profit: f32,
    pub profit_rate: f32,
    pub timestamp: NaiveDateTime,
}

#[derive(sqlx::FromRow)]
pub struct OrderRecord {
    pub profit: Option<f32>,
    pub updated_balance: Option<f32>,
    pub created_time: NaiveDateTime,
}

#[derive(serde::Serialize)]
pub struct TradeResponseData {
    pub order_id: i32,
    pub updated_balance: f32,
}
