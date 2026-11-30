use anyhow::Result;
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::models::AppSettings;

pub struct AppState {
    pub pool: Arc<Mutex<SqlitePool>>,
    pub app_data_dir: PathBuf,
}

impl AppState {
    pub async fn get_settings(&self) -> Result<AppSettings> {
        let pool = self.pool.lock().await;
        crate::db::settings::load_settings(&pool).await
    }
}
