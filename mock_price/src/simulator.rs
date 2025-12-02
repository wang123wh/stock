use chrono::Utc;
use rand::Rng;
use rand_distr::{Distribution, Normal};
use sqlx::MySqlPool;

use shared_lib::StockQuote;

pub struct Simulator {
    pool: MySqlPool,
    volatility_factor: f32, // 波动率因子
    market_trend: f32,      // 市场趋势，正值表示上涨趋势，负值表示下跌趋势
    max_daily_change: f32,  // 最大日变化率
}

impl Simulator {
    pub fn new(pool: MySqlPool) -> Self {
        Self {
            pool,
            volatility_factor: 0.02, // 默认波动率2%
            market_trend: 0.0,       // 默认中性市场
            max_daily_change: 0.05,  // 默认最大日变化10%
        }
    }

    // 设置模拟参数
    // pub fn set_parameters(&mut self, volatility: f32, trend: f32, max_change: f32) {
    //     self.volatility_factor = volatility;
    //     self.market_trend = trend;
    //     self.max_daily_change = max_change;
    // }

    // 模拟单个股票价格变动
    pub async fn simulate_stock_price(&self, stock_id: i32) -> Result<StockQuote, sqlx::Error> {
        // 获取最新的股票报价
        let latest_quote = self.get_latest_quote(stock_id).await?;

        // 生成新的价格
        let new_price = self.generate_new_price(&latest_quote);

        // 更新其他相关字段
        let new_quote = self.create_new_quote(stock_id, &latest_quote, new_price);

        // 保存到数据库
        self.save_quote(&new_quote).await?;

        Ok(new_quote)
    }

    // 模拟所有股票价格变动
    pub async fn simulate_all_stocks(&self) -> Result<Vec<StockQuote>, sqlx::Error> {
        // 获取所有股票ID
        let stock_ids = self.get_all_stocks().await?;

        let mut results = Vec::new();
        for stock_id in stock_ids {
            match self.simulate_stock_price(stock_id).await {
                Ok(quote) => results.push(quote),
                Err(e) => eprintln!("模拟股票 {} 失败: {}", stock_id, e),
            }
        }

        Ok(results)
    }

    // 获取最新的股票报价
    async fn get_latest_quote(&self, stock_id: i32) -> Result<StockQuote, sqlx::Error> {
        sqlx::query_as!(
            StockQuote,
            r#"
            SELECT * FROM StockQuote
            WHERE stock_id = ?
            ORDER BY created_time DESC
            LIMIT 1
            "#,
            stock_id
        )
        .fetch_one(&self.pool)
        .await
    }

    // 获取所有股票
    async fn get_all_stocks(&self) -> Result<Vec<i32>, sqlx::Error> {
        let records = sqlx::query!(
            r#"
            SELECT stock_id FROM Stock
            "#
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| r.stock_id)
        .collect();
        Ok(records)
    }

    // 生成新的价格
    fn generate_new_price(&self, quote: &StockQuote) -> f32 {
        let mut rng = rand::thread_rng();

        // 使用正态分布生成随机波动
        let normal = Normal::new(self.market_trend, self.volatility_factor).unwrap();
        let random_change = normal.sample(&mut rng);

        // 计算价格变化，并限制在最大变化范围内
        let change_rate = random_change
            .max(-self.max_daily_change)
            .min(self.max_daily_change);
        let price_change = quote.current_price * change_rate;

        // 确保价格不会为负
        (quote.current_price + price_change).max(0.01)
    }

    // 创建新的股票报价记录
    fn create_new_quote(
        &self,
        stock_id: i32,
        old_quote: &StockQuote,
        new_price: f32,
    ) -> StockQuote {
        let now = Utc::now().naive_utc();

        // 模拟成交量变化 (简单随机增减)
        let mut rng = rand::thread_rng();
        let volume_change_rate = rng.gen_range(0.8..1.2);
        let new_volume = (old_quote.volume as f32 * volume_change_rate) as i32;

        // 计算新的市值 (假设总股本不变)
        let market_cap = old_quote.market_cap / old_quote.current_price * new_price;

        // 计算新的换手率 (简单随机变化)
        let turnover_rate = old_quote.turnover_rate * rng.gen_range(0.9..1.1);

        // 计算涨跌幅和涨跌额
        let change = new_price - old_quote.current_price;
        let change_rate = change / old_quote.current_price;

        StockQuote {
            quote_id: 0, // 新记录ID由数据库自动生成
            stock_id,
            current_price: new_price,
            volume: new_volume,
            turnover: old_quote.turnover * volume_change_rate,
            market_cap,
            turnover_rate,
            change,
            change_rate,
            created_time: now,
        }
    }

    // 保存报价到数据库并清理旧记录
    async fn save_quote(&self, quote: &StockQuote) -> Result<(), sqlx::Error> {
        // 开始事务
        let mut tx = self.pool.begin().await?;
        // println!("new quote {:?}", quote);

        // 插入新记录
        sqlx::query!(
            r#"
            INSERT INTO StockQuote (
                stock_id, current_price, volume, turnover, 
                market_cap, turnover_rate, `change`, change_rate, created_time
            )
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?);
            "#,
            quote.stock_id,
            quote.current_price,
            quote.volume,
            quote.turnover,
            quote.market_cap,
            quote.turnover_rate,
            quote.change,
            quote.change_rate,
            quote.created_time
        )
        .execute(&mut *tx)
        .await?;

        // 清理旧记录，只保留最新的30条
        sqlx::query!(
            r#"
            DELETE FROM StockQuote 
            WHERE stock_id = ? 
            AND quote_id NOT IN (
                SELECT quote_id FROM (
                    SELECT quote_id 
                    FROM StockQuote 
                    WHERE stock_id = ? 
                    ORDER BY created_time DESC 
                    LIMIT 30
                ) as temp
            )
            "#,
            quote.stock_id,
            quote.stock_id
        )
        .execute(&mut *tx)
        .await?;

        // 如果最低或最高价有变动，更新它们
        sqlx::query!(
            r#"
            UPDATE Stock
            SET high_price = GREATEST(high_price, ?),
                low_price = LEAST(low_price, ?)
            WHERE stock_id = ?
            "#,
            quote.current_price,
            quote.current_price,
            quote.stock_id
        )
        .execute(&mut *tx)
        .await?;
        // 提交事务
        tx.commit().await?;

        Ok(())
    }
}
