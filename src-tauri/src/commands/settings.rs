use crate::db;
use crate::models::{AppSettings, Branch};
use crate::state::AppState;
use chrono::Utc;
use serde::Deserialize;
use std::path::Path;
use tauri::State;

#[derive(Debug, Deserialize)]
pub struct BranchInput {
    pub name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let pool = state.pool.lock().await;
    db::settings::load_settings(&pool)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn save_settings(
    state: State<'_, AppState>,
    data: AppSettings,
) -> Result<bool, String> {
    let pool = state.pool.lock().await;
    db::settings::save_settings(&pool, &data)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn verify_pin(state: State<'_, AppState>, pin: String) -> Result<bool, String> {
    let pool = state.pool.lock().await;
    let stored_pin = db::settings::get_pin(&pool)
        .await
        .map_err(|e| e.to_string())?;
    if stored_pin.is_empty() {
        return Ok(true);
    }
    Ok(stored_pin == pin)
}

#[tauri::command]
pub async fn set_pin(
    state: State<'_, AppState>,
    current_pin: String,
    new_pin: String,
) -> Result<bool, String> {
    let pool = state.pool.lock().await;
    let stored_pin = db::settings::get_pin(&pool)
        .await
        .map_err(|e| e.to_string())?;
    if !stored_pin.is_empty() && stored_pin != current_pin {
        return Err("Current PIN is incorrect".to_string());
    }
    db::settings::set_pin(&pool, &new_pin)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_branches(state: State<'_, AppState>) -> Result<Vec<Branch>, String> {
    let pool = state.pool.lock().await;
    db::settings::get_branches(&pool)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_branch(
    state: State<'_, AppState>,
    data: BranchInput,
) -> Result<Branch, String> {
    let pool = state.pool.lock().await;
    db::settings::create_branch(&pool, data.name, data.address, data.phone)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_branch(
    state: State<'_, AppState>,
    branch_id: String,
    data: BranchInput,
) -> Result<Branch, String> {
    let pool = state.pool.lock().await;
    db::settings::update_branch(&pool, branch_id, data.name, data.address, data.phone)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_branch(
    state: State<'_, AppState>,
    branch_id: String,
) -> Result<bool, String> {
    let pool = state.pool.lock().await;
    db::settings::delete_branch(&pool, branch_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn export_backup(state: State<'_, AppState>) -> Result<String, String> {
    let pool = state.pool.lock().await;
    let _ = sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(&*pool)
        .await;

    let db_path = state.app_data_dir.join("wallbill.db");
    if !db_path.exists() {
        return Err("Database file not found".to_string());
    }

    let exports_dir = state.app_data_dir.join("exports");
    std::fs::create_dir_all(&exports_dir).map_err(|e| e.to_string())?;

    let ts = Utc::now().format("%Y%m%d_%H%M%S");
    let backup_path = exports_dir.join(format!("wallbill_backup_{}.db", ts));
    std::fs::copy(&db_path, &backup_path).map_err(|e| e.to_string())?;

    Ok(backup_path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn import_backup(
    state: State<'_, AppState>,
    file_path: String,
) -> Result<bool, String> {
    let src = Path::new(&file_path);
    if !src.exists() {
        return Err("Backup file does not exist".to_string());
    }

    let _pool = state.pool.lock().await;
    let db_path = state.app_data_dir.join("wallbill.db");
    std::fs::copy(src, &db_path).map_err(|e| e.to_string())?;

    let wal_path = state.app_data_dir.join("wallbill.db-wal");
    let shm_path = state.app_data_dir.join("wallbill.db-shm");
    let _ = std::fs::remove_file(wal_path);
    let _ = std::fs::remove_file(shm_path);

    Ok(true)
}

#[tauri::command]
pub async fn clear_all_data(state: State<'_, AppState>, pin: String) -> Result<bool, String> {
    let pool = state.pool.lock().await;
    let stored_pin = db::settings::get_pin(&pool)
        .await
        .map_err(|e| e.to_string())?;
    if !stored_pin.is_empty() && stored_pin != pin {
        return Err("Invalid PIN".to_string());
    }

    let tables = [
        "sync_log",
        "payments",
        "invoice_items",
        "invoices",
        "inventory_movements",
        "inventory",
        "design_images",
        "designs",
        "catalogue_groups",
        "customers",
        "branches",
        "app_settings",
    ];

    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    for table in tables {
        let sql = format!("DELETE FROM {}", table);
        sqlx::query(&sql)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
    }
    tx.commit().await.map_err(|e| e.to_string())?;

    Ok(true)
}
