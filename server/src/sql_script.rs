use chrono::NaiveDateTime;
use shared_lib::*;
use sqlx::MySqlPool;

pub struct SqlScript;

impl SqlScript {
    /// ## 创建用户
    /// 用于用户注册
    pub async fn create_user(
        pool: &MySqlPool,
        username: &str,
        hashed_password: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
        INSERT INTO User (username, password, balance, created_time)
        VALUES (?, ?, ?, CURRENT_TIMESTAMP)
        "#,
            username,
            hashed_password,
            10000.0_f32, // initial balance
        )
        .execute(pool)
        .await?;
        Ok(())
    }

    /// ## 按用户名和密码查询用户
    /// 用于用户登录验证
    pub async fn select_user_by_name_passwd(
        pool: &MySqlPool,
        username: &str,
        hashed_password: &str,
    ) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as!(
            User,
            r#"
        SELECT user_id, username, balance
        FROM User
        WHERE username = ? AND password = ?
        "#,
            username,
            hashed_password
        )
        .fetch_optional(pool)
        .await?;
        Ok(user)
    }
    pub async fn select_user_by_id(
        pool: &MySqlPool,
        user_id: i32,
    ) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as!(
            User,
            r#"
        SELECT user_id, username, balance
        FROM User
        WHERE user_id = ?
        "#,
            user_id
        )
        .fetch_optional(pool)
        .await?;
        Ok(user)
    }
    pub async fn select_holding_by_id(
        pool: &MySqlPool,
        user_id: i32,
        stock_id: i32,
    ) -> Result<Option<Holding>, sqlx::Error> {
        let holdings = sqlx::query_as!(
            Holding,
            r#"
        SELECT quantity, avg_cost
        FROM Holding
        WHERE user_id = ? AND stock_id = ?
        "#,
            user_id,
            stock_id
        )
        .fetch_optional(pool)
        .await?;
        Ok(holdings)
    }

    /// ## 按股票ID查询事件
    pub async fn select_events_by_stock_id(
        pool: &MySqlPool,
        stock_id: i32,
    ) -> Result<Info<Event>, sqlx::Error> {
        let events = sqlx::query_as!(
            Event,
            r#"
        SELECT event_id, Stock_stock_id as stock_id, event_type, event_date, event_content
        FROM Event
        WHERE Stock_stock_id = ?
        "#,
            stock_id
        )
        .fetch_all(pool)
        .await?;
        Ok(Info {
            total: events.len() as i64,
            data: events,
        })
    }

    pub async fn create_order(
        pool: &MySqlPool,
        user_id: i32,
        stock_id: i32,
        order_type: &str,
        price: f32,
        status: &str,
        quantity: i32,
        profit: Option<f32>,
        updated_balance: Option<f32>,
    ) -> Result<i32, sqlx::Error> {
        let result = sqlx::query!(
            r#"
            INSERT INTO `Order` (User_user_id, Stock_stock_id, order_type, price, quantity, status, created_time, profit, updated_balance)
            VALUES (?, ?, ?, ?, ?, ?, CURRENT_TIMESTAMP, ?, ?)
            "#,
            user_id,
            stock_id,
            order_type,
            price,
            quantity,
            status,
            profit,
            updated_balance,
        )
        .execute(pool)
        .await?;
        Ok(result.last_insert_id() as i32)
    }

    /// ## 按股票ID查询事件分页
    /// 用于查询指定股票ID的事件分页信息，包括事件ID、股票ID、事件类型、事件日期、事件内容
    pub async fn select_event_page_by_stock_id(
        pool: &MySqlPool,
        stock_id: i32,
        page: Option<u32>,
        size: Option<u32>,
    ) -> Result<Info<Event>, sqlx::Error> {
        if page.is_none() || size.is_none() {
            return Self::select_events_by_stock_id(pool, stock_id).await;
        }
        let (page, size) = (page.unwrap(), size.unwrap());
        let start = (page - 1) * size;
        let events = sqlx::query_as!(
            Event,
            r#"
        SELECT event_id, Stock_stock_id as stock_id, event_type, event_date, event_content
        FROM Event
        WHERE Stock_stock_id = ?
        ORDER BY event_date DESC
        LIMIT ? OFFSET ?
        "#,
            stock_id,
            size,
            start
        )
        .fetch_all(pool)
        .await?;
        let total = sqlx::query_scalar!(
            r#"
        SELECT COUNT(*) as total
        FROM Event
        WHERE Stock_stock_id = ?
        "#,
            stock_id
        )
        .fetch_one(pool)
        .await?;
        Ok(Info {
            total,
            data: events,
        })
    }

    /// ## 按股票ID查询高管
    /// 用于查询指定股票ID的高管信息，包括高管ID、股票ID、高管名称、职务、薪资、持股数量
    pub async fn select_executives_by_stock_id(
        pool: &MySqlPool,
        stock_id: i32,
    ) -> Result<Info<Executive>, sqlx::Error> {
        let executives = sqlx::query_as!(
            Executive,
            r#"
            SELECT `executive`.`executive_id`,
            `executive`.`executive_name`,
            `executive`.`position`,
            `executive`.`salary`,
            `executive`.`share_quantity`,
            `executive`.`Stock_stock_id` as stock_id
            FROM `db_design`.`executive`
            WHERE `executive`.`Stock_stock_id` = ?
        "#,
            stock_id
        )
        .fetch_all(pool)
        .await?;
        Ok(Info {
            total: executives.len() as i64,
            data: executives,
        })
    }

    /// ## 按股票ID查询高管分页
    /// 用于查询指定股票ID的高管分页信息，包括高管ID、股票ID、高管名称、职务、薪资、持股数量
    pub async fn select_executives_page_by_stock_id(
        pool: &MySqlPool,
        stock_id: i32,
        page: Option<u32>,
        size: Option<u32>,
    ) -> Result<Info<Executive>, sqlx::Error> {
        if page.is_none() || size.is_none() {
            return Self::select_executives_by_stock_id(pool, stock_id).await;
        }
        let (page, size) = (page.unwrap(), size.unwrap());
        let start = (page - 1) * size;
        let executives = sqlx::query_as!(
            Executive,
            r#"
            SELECT `executive`.`executive_id`,
            `executive`.`executive_name`,
            `executive`.`position`,
            `executive`.`salary`,
            `executive`.`share_quantity`,
            `executive`.`Stock_stock_id` as stock_id
            FROM `db_design`.`executive`
            WHERE `executive`.`Stock_stock_id` = ?
            LIMIT ? OFFSET ?
            "#,
            stock_id,
            size,
            start
        )
        .fetch_all(pool)
        .await?;
        let total: i64 = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as total
            FROM `db_design`.`executive`
            WHERE `executive`.`Stock_stock_id` = ?
            "#,
            stock_id
        )
        .fetch_one(pool)
        .await?;

        Ok(Info {
            data: executives,
            total: total,
        })
    }

    /// ## 按股票ID查询股东
    /// 用于查询指定股票ID的股东信息，包括股东ID、股票ID、股东名称、股东数量、股东比例、更新时间
    pub async fn select_shareholders_by_stock_id(
        pool: &MySqlPool,
        stock_id: i32,
    ) -> Result<Info<Shareholder>, sqlx::Error> {
        let shareholders = sqlx::query_as!(
            Shareholder,
            r#"
            SELECT `shareholder`.`shareholder_id`,
            `shareholder`.`Stock_stock_id` AS stock_id,
            `shareholder`.`shareholder_name`,
            `shareholder`.`share_quantity`,
            `shareholder`.`proportion`,
            `shareholder`.`update_time`
            FROM `db_design`.`shareholder`
            WHERE `shareholder`.`Stock_stock_id` = ?
        "#,
            stock_id
        )
        .fetch_all(pool)
        .await?;
        Ok(Info {
            total: shareholders.len() as i64,
            data: shareholders,
        })
    }

    /// ## 按股票ID查询股东分页
    /// 用于查询指定股票ID的股东分页信息，包括股东ID、股票ID、股东名称、股东数量、股东比例、更新时间
    pub async fn select_shareholders_page_by_stock_id(
        pool: &MySqlPool,
        stock_id: i32,
        page: Option<u32>,
        size: Option<u32>,
    ) -> Result<Info<Shareholder>, sqlx::Error> {
        if page.is_none() || size.is_none() {
            return Self::select_shareholders_by_stock_id(pool, stock_id).await;
        }
        let (page, size) = (page.unwrap(), size.unwrap());
        let start = (page - 1) * size;
        let shareholders = sqlx::query_as!(
            Shareholder,
            r#"
            SELECT `shareholder`.`shareholder_id`,
            `shareholder`.`Stock_stock_id` AS stock_id,
            `shareholder`.`shareholder_name`,
            `shareholder`.`share_quantity`,
            `shareholder`.`proportion`,
            `shareholder`.`update_time`
            FROM `db_design`.`shareholder`
            WHERE `shareholder`.`Stock_stock_id` = ?
            ORDER BY share_quantity DESC
            LIMIT ? OFFSET ?
            "#,
            stock_id,
            size,
            start
        )
        .fetch_all(pool)
        .await?;
        let total: i64 = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as total
            FROM `db_design`.`shareholder`
            WHERE `shareholder`.`Stock_stock_id` = ?
            "#,
            stock_id
        )
        .fetch_one(pool)
        .await?;
        Ok(Info {
            data: shareholders,
            total: total,
        })
    }

    /// ## 按市场类型查询股票概览
    /// 用于查询指定市场类型的股票概览信息，包括股票ID、股票代码、股票名称、开盘价、最高价、最低价、涨跌、涨跌率、成交量、成交额、换手率、市值、当前价
    pub async fn select_stock_overview_by_market_type(
        pool: &MySqlPool,
        market_type: &str,
    ) -> Result<Vec<StockOverview>, sqlx::Error> {
        let stocks = sqlx::query_as!(
            StockOverview,
            r#"
            SELECT `s`.`stock_id`,
    `s`.`stock_code`,
    `s`.`stock_name`,
    `s`.`open_price`,
    `s`.`high_price`,
    `s`.`low_price`,
    `lq`.`change`,
    `lq`.`change_rate`,
    `lq`.`volume`,
    `lq`.`turnover`,
    `lq`.`turnover_rate`,
    `lq`.`market_cap`,
    `lq`.`current_price`
    FROM `db_design`.`stock` AS s
    JOIN `db_design`.`latest_quote` AS lq
    ON `s`.`stock_id` = `lq`.`stock_id`
    WHERE `s`.`market_type` = ?
    "#,
            market_type
        )
        .fetch_all(pool)
        .await?;
        Ok(stocks)
    }

    /// ## 按股票ID查询股票基本信息
    /// 用于查询股票的基本信息，包括股票代码、股票名称、总股本、每股收益、市盈率、每股净资产、市净率、股东人数
    pub async fn select_stock_basic_info_by_id(
        pool: &MySqlPool,
        stock_id: i32,
    ) -> Result<Option<StockInfo>, sqlx::Error> {
        let stock_info = sqlx::query_as!(
            StockInfo,
            r#"
            SELECT 
                s.stock_id,
                s.stock_code,
                s.stock_name,
                si.total_shares,
                si.eps,
                si.pe_ratio,
                si.navps,
                si.pb_ratio,
                sc.shareholder_count
            FROM `db_design`.`stock` AS s
            JOIN `db_design`.`stockinfo` AS si ON s.stock_id = si.Stock_stock_id
            JOIN `db_design`.`shareholder_count` AS sc ON s.stock_id = sc.stock_id
            WHERE s.stock_id = ?
            "#,
            stock_id
        )
        .fetch_optional(pool)
        .await?;
        Ok(stock_info)
    }

    /// ## 按股票ID查询股票分类
    /// 用于查询股票所属的概念和行业
    pub async fn select_stock_categories_by_id(
        pool: &MySqlPool,
        stock_id: i32,
    ) -> Result<Category, sqlx::Error> {
        let stock_concepts = sqlx::query_as!(
            Concept,
            r#"
            SELECT 
                cs.Concept_concept_id AS concept_id,
                c.concept_name
            FROM `db_design`.`concept_has_stock` AS cs
            JOIN concept AS c ON cs.Concept_concept_id = c.concept_id 
            WHERE cs.Stock_stock_id = ?
            "#,
            stock_id
        )
        .fetch_all(pool)
        .await?;
        let stock_related_industries = sqlx::query_as!(
            Industry,
            r#"
            SELECT
                si.Industry_industry_id AS industry_id,
                i.industry_name
            FROM db_design.stock_has_industry AS si
            JOIN db_design.industry AS i ON i.industry_id = si.Industry_industry_id
            WHERE si.Stock_stock_id = ?"#,
            stock_id
        )
        .fetch_all(pool)
        .await?;
        Ok(Category {
            concepts: stock_concepts,
            industries: stock_related_industries,
        })
    }
    pub async fn select_executive_transactions_by_stock_id(
        pool: &MySqlPool,
        stock_id: i32,
        start_date: Option<NaiveDateTime>,
        end_date: Option<NaiveDateTime>,
    ) -> Result<Vec<ExecutiveShareChange>, sqlx::Error> {
        let mut query = r#"
            SELECT 
                e.executive_name,
                esc.change_date,
                esc.change_quantity,
                esc.after_change_quantity,
                esc.change_type
            FROM `db_design`.`executivesharechange` AS esc
            JOIN `db_design`.`executive` AS e ON esc.Executive_executive_id = e.executive_id
            WHERE e.Stock_stock_id = ?
        "#
        .to_string();

        if start_date.is_some() {
            query.push_str(" AND esc.change_date >= ?");
        }
        if end_date.is_some() {
            query.push_str(" AND esc.change_date <= ?");
        }

        query.push_str(" ORDER BY esc.change_date DESC");

        let mut sql_query = sqlx::query_as::<_, ExecutiveShareChange>(&query);
        sql_query = sql_query.bind(stock_id);

        if let Some(start) = start_date {
            sql_query = sql_query.bind(start);
        }
        if let Some(end) = end_date {
            sql_query = sql_query.bind(end);
        }

        let transactions = sql_query.fetch_all(pool).await?;
        Ok(transactions)
    }

    pub async fn select_dividends_by_stock_id(
        pool: &MySqlPool,
        stock_id: i32,
        year: Option<i32>,
    ) -> Result<Vec<Dividend>, sqlx::Error> {
        let mut query = r#"
            SELECT 
                dividend_id,
                Stock_stock_id AS stock_id,
                plan,
                ex_dividend_date,
                payment_date,
                announcement_date
            FROM `db_design`.`dividend`
            WHERE Stock_stock_id = ?
        "#
        .to_string();

        if year.is_some() {
            query.push_str(" AND YEAR(ex_dividend_date) >= ?");
        }

        query.push_str(" ORDER BY ex_dividend_date DESC");

        let mut sql_query = sqlx::query_as::<_, Dividend>(&query);
        sql_query = sql_query.bind(stock_id);

        if let Some(y) = year {
            sql_query = sql_query.bind(y);
        }

        let dividends = sql_query.fetch_all(pool).await?;
        Ok(dividends)
    }
    pub async fn select_stock_by_id(
        pool: &MySqlPool,
        stock_id: i32,
    ) -> Result<Option<Stock>, sqlx::Error> {
        let stock = sqlx::query_as!(
            Stock,
            r#"
            SELECT 
                s.stock_id,
                lq.current_price
            FROM `db_design`.`stock` AS s
            JOIN latest_quote AS lq ON s.stock_id = lq.stock_id
            WHERE s.stock_id = ?
            "#,
            stock_id
        )
        .fetch_optional(pool)
        .await?;
        Ok(stock)
    }
    pub async fn select_stock_by_code(
        pool: &MySqlPool,
        stock_code: &str,
    ) -> Result<Option<Stock>, sqlx::Error> {
        let stock = sqlx::query_as!(
            Stock,
            r#"
            SELECT 
                s.stock_id,
                lq.current_price
            FROM `db_design`.`stock` AS s
            JOIN latest_quote AS lq ON s.stock_id = lq.stock_id
            WHERE s.stock_code = ?
            "#,
            stock_code
        )
        .fetch_optional(pool)
        .await?;
        Ok(stock)
    }

    /// ## 更新用户余额
    pub async fn update_user_balance(
        pool: &MySqlPool,
        user_id: i32,
        new_balance: f32,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            UPDATE User
            SET balance = ?
            WHERE user_id = ?
            "#,
            new_balance,
            user_id
        )
        .execute(pool)
        .await?;
        Ok(())
    }

    /// ## 更新持仓
    pub async fn update_holding(
        pool: &MySqlPool,
        user_id: i32,
        stock_id: i32,
        new_quantity: i32,
        new_avg_cost: f32,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO Holding (user_id, stock_id, quantity, avg_cost, last_update_time)
            VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP)
            ON DUPLICATE KEY UPDATE
                quantity = ?,
                avg_cost = ?,
                last_update_time = CURRENT_TIMESTAMP
            "#,
            user_id,
            stock_id,
            new_quantity,
            new_avg_cost,
            new_quantity,
            new_avg_cost,
        )
        .execute(pool)
        .await?;
        Ok(())
    }
    pub async fn select_holdings(
        pool: &MySqlPool,
        user_id: i32,
        category: Option<&str>,
    ) -> Result<Vec<HoldingDetail>, sqlx::Error> {
        match category {
            Some("holding") => Self::select_current_holdings(pool, user_id).await,
            Some("cleared") => Self::select_cleared_holdings(pool, user_id).await,
            _ => {
                // 默认返回所有持仓（包括当前持仓和清仓持仓）
                let mut holdings = Self::select_current_holdings(pool, user_id).await?;
                let cleared_holdings = Self::select_cleared_holdings(pool, user_id).await?;
                holdings.extend(cleared_holdings);
                Ok(holdings)
            }
        }
    }

    /// 查询当前持仓（quantity > 0）
    pub async fn select_current_holdings(
        pool: &MySqlPool,
        user_id: i32,
    ) -> Result<Vec<HoldingDetail>, sqlx::Error> {
        sqlx::query_as!(
            HoldingDetail,
            r#"
            SELECT 
                s.stock_code,
                s.stock_name,
                h.quantity,
                h.avg_cost,
                lq.current_price,
                (lq.current_price - h.avg_cost) / h.avg_cost AS profit_rate,
                (lq.current_price - h.avg_cost) * h.quantity AS profit
            FROM `db_design`.`holding` AS h
            JOIN latest_quote AS lq ON h.stock_id = lq.stock_id
            JOIN stock AS s ON h.stock_id = s.stock_id
            WHERE h.user_id = ? AND h.quantity > 0
            "#,
            user_id
        )
        .fetch_all(pool)
        .await
    }

    /// 查询清仓持仓（quantity = 0）
    pub async fn select_cleared_holdings(
        pool: &MySqlPool,
        user_id: i32,
    ) -> Result<Vec<HoldingDetail>, sqlx::Error> {
        sqlx::query_as!(
            HoldingDetail,
            r#"
            SELECT 
                h.quantity,
                h.avg_cost,
                SUM(o.price * o.quantity) - h.avg_cost * SUM(o.quantity) AS profit,
                ((SUM(o.price * o.quantity) / SUM(o.quantity)) - h.avg_cost) / h.avg_cost AS profit_rate,
                s.stock_code,
                s.stock_name,
                lq.current_price
            FROM db_design.order o
            JOIN db_design.holding h ON o.User_user_id = h.user_id AND o.Stock_stock_id = h.stock_id
            JOIN db_design.stock s ON o.Stock_stock_id = s.stock_id
            JOIN latest_quote lq ON o.Stock_stock_id = lq.stock_id
            WHERE o.status = 'EXECUTED' 
                AND o.order_type = 'SELL'
                AND h.quantity = 0 
                AND h.user_id = ?
            GROUP BY o.Stock_stock_id;
            "#,
            user_id
        )
        .fetch_all(pool)
        .await
    }
    /// ## 查询订单
    pub async fn select_orders(pool: &MySqlPool, user_id: i32) -> Result<Vec<Order>, sqlx::Error> {
        let orders = sqlx::query_as!(
            Order,
            r#"
            SELECT 
                s.stock_name,
                s.stock_code,
                o.order_type,
                o.quantity,
                o.price,
                o.created_time,
                o.status
            FROM `db_design`.`order` AS o
            JOIN stock AS s ON o.Stock_stock_id = s.stock_id
            WHERE o.User_user_id = ?
            "#,
            user_id
        )
        .fetch_all(pool)
        .await?;
        Ok(orders)
    }
    /// 根据订单统计收益情况
    pub async fn analyze_orders(
        pool: &MySqlPool,
        user_id: i32,
        start_date: Option<NaiveDateTime>,
    ) -> Result<Vec<AnalyzingResult>, sqlx::Error> {
        // 获取账户当前余额
        let current_balance: f32 =
            sqlx::query_scalar!(r#"SELECT balance FROM User WHERE user_id = ?"#, user_id)
                .fetch_one(pool)
                .await?;
        // 选出 start_date 之后用户所有成交的卖出订单
        let mut sql = r#"SELECT
            o.created_time,
            o.profit,
            o.updated_balance AS updated_balance
        FROM `db_design`.`order` AS o
        WHERE o.User_user_id = ? AND o.order_type = 'SELL' AND o.status = 'EXECUTED'"#
            .to_string();
        if let Some(start_date) = start_date {
            sql.push_str(&format!(" AND o.created_time >= '{}'", start_date));
        }
        let orders = sqlx::query_as::<_, OrderRecord>(&sql)
            .bind(user_id)
            .fetch_all(pool)
            .await?;
        // 计算收益情况
        let mut analyzing_results = Vec::with_capacity(orders.len());
        let mut current_balance = current_balance;
        let mut current_profit: f32 = 0.0;
        for order in orders {
            current_balance = order.updated_balance.unwrap_or(current_balance);
            current_profit += order.profit.unwrap_or(0.0);
            analyzing_results.push(AnalyzingResult {
                profit: current_profit,
                profit_rate: current_profit / current_balance * 100.0,
                timestamp: order.created_time,
            });
        }
        Ok(analyzing_results)
    }
    pub async fn select_stock_history_by_stock_id(
        pool: &MySqlPool,
        stock_id: i32,
        start_date: Option<NaiveDateTime>,
        end_date: Option<NaiveDateTime>,
    ) -> Result<Vec<StockQuote>, sqlx::Error> {
        let mut sql = r#"SELECT * FROM stockquote WHERE stock_id = ?"#.to_string();
        if let Some(start_date) = start_date {
            sql.push_str(&format!(" AND created_time >= '{}'", start_date));
        }
        if let Some(end_date) = end_date {
            sql.push_str(&format!(" AND created_time <= '{}'", end_date));
        }
        let stock_history = sqlx::query_as::<_, StockQuote>(&sql)
            .bind(stock_id)
            .fetch_all(pool)
            .await?;
        Ok(stock_history)
    }
    pub async fn select_stock_status_by_code(
        pool: &MySqlPool,
        stock_code: &str,
    ) -> Result<Option<StockStatus>, sqlx::Error> {
        let stock_status = sqlx::query_as!(
            StockStatus,
            r#"SELECT s.stock_id, s.stock_code, s.stock_name, lq.current_price, lq.change FROM latest_quote lq JOIN stock s ON lq.stock_id = s.stock_id WHERE stock_code = ?"#,
            stock_code
        )
        .fetch_optional(pool)
        .await?;
        Ok(stock_status)
    }
}
