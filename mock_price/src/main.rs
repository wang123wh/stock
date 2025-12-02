use std::time::Duration;
mod simulator;

use simulator::Simulator;
use tokio::signal;
use tokio::time::interval;

#[tokio::main]
async fn main() {
    // 初始化环境
    dotenvy::from_filename(".env.dev").ok();

    println!("股价模拟器启动中...");

    // 连接数据库
    let database_url = std::env::var("DATABASE_URL").expect("missing DATABASE_URL in env");
    let db_pool = sqlx::MySqlPool::connect(&database_url)
        .await
        .expect("failed to connect database");

    // 创建模拟器
    let simulator = Simulator::new(db_pool);

    // 创建定时器，每5秒触发一次
    let mut interval = interval(Duration::from_secs(5));

    // 首次调用interval.tick()会立即返回
    interval.tick().await;

    println!("股价模拟器已启动，每5秒更新一次所有股票价格");
    println!("按Ctrl+C退出程序");

    // 使用tokio::select!同时处理定时更新和Ctrl+C信号
    loop {
        tokio::select! {
            _ = interval.tick() => {
                if let Err(e) = simulator.simulate_all_stocks().await {
                    eprintln!("更新股票价格失败: {:?}", e);
                    break;
                }
            }
            _ = signal::ctrl_c() => {
                println!("接收到Ctrl+C信号，程序即将退出");
                break;
            }
        }
    }

    println!("股价模拟器已停止");
}
