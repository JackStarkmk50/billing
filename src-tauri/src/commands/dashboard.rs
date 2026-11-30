use crate::db;
use crate::models::DashboardStats;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_dashboard_stats(
    state: State<'_, AppState>,
    branch_id: Option<String>,
) -> Result<DashboardStats, String> {
    let pool = state.pool.lock().await;
    db::dashboard::get_dashboard_stats(&pool, branch_id)
        .await
        .map_err(|e| e.to_string())
}
