
# 服务器 API 文档

[文档链接](https://db-design.apifox.cn)

---

## 其他接口（待实现）

### 持股变动接口
GET /api/stock/executive-transactions?stock_id=1&start_date=2024-01-01&end_date=2024-12-31
响应：高管持股变动情况（支持时间筛选）

### 分红派息接口
GET /api/stock/dividends?stock_id=1&year=2024
响应：分红派息情况（支持年份筛选）
