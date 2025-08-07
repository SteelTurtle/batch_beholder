mod tui;

use anyhow::Result;
use beholder_lib::SpringBatchReader;
use dotenv::dotenv;
use std::env;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set in a '.env' file");

    let db = SpringBatchReader::new(&database_url).await?;

    // Test connection before starting TUI
    match db.health_check().await {
        Ok(()) => println!("✅ Database connection established. Starting TUI..."),
        Err(e) => {
            eprintln!("❌ Database connection failed: {e}");
            return Err(e);
        }
    }

    tui::run_tui(db).await
}
