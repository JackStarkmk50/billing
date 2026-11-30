use crate::db;
use crate::models::{SyncResult, SyncStatus};
use crate::state::AppState;
use crate::sync;
use tauri::State;

#[tauri::command]
pub async fn sync_now(state: State<'_, AppState>) -> Result<SyncResult, String> {
    let pool = state.pool.lock().await;
    let settings = db::settings::load_settings(&pool)
        .await
        .map_err(|e| e.to_string())?;
    let last_sync_time = db::settings::get_last_sync_time(&pool)
        .await
        .map_err(|e| e.to_string())?;

    let mut sync_settings = sync::AppSettings {
        branch_id: settings.default_branch_id,
        supabase_url: settings.supabase_url,
        supabase_key: settings.supabase_key,
        last_sync_time,
        admin_pin: None,
        business_name: Some(settings.company_name),
    };

    let result = sync::run_sync(&pool, &mut sync_settings).await;
    let success = result.errors.is_empty();
    if success {
        let _ = db::settings::set_last_sync_time(&pool, &result.timestamp).await;
    }

    Ok(SyncResult {
        success,
        synced_count: (result.pushed + result.pulled) as i64,
        error: if result.errors.is_empty() {
            None
        } else {
            Some(result.errors.join("; "))
        },
    })
}

#[tauri::command]
pub async fn get_sync_status(state: State<'_, AppState>) -> Result<SyncStatus, String> {
    let pool = state.pool.lock().await;
    let settings = db::settings::load_settings(&pool)
        .await
        .map_err(|e| e.to_string())?;
    let last_sync = db::settings::get_last_sync_time(&pool)
        .await
        .map_err(|e| e.to_string())?;
    let pending_count = sync::count_pending_changes(&pool).await;

    Ok(SyncStatus {
        enabled: settings.sync_enabled,
        last_sync,
        pending_count,
    })
}

#[tauri::command]
pub async fn test_cloud_connection(url: String, key: String) -> Result<bool, String> {
    let client = sync::supabase::SupabaseClient::new(url, key);
    client.ping().await.map_err(|e| e.to_string())
}
