use crate::db;
use crate::models::{InventoryItem, InventoryMovement};
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_inventory(
    state: State<'_, AppState>,
    branch_id: Option<String>,
    query: Option<String>,
    group_id: Option<String>,
) -> Result<Vec<InventoryItem>, String> {
    let pool = state.pool.lock().await;
    db::inventory::get_inventory(&pool, branch_id, query, group_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_stock(
    state: State<'_, AppState>,
    design_id: String,
    branch_id: String,
    quantity: f64,
    note: String,
) -> Result<InventoryItem, String> {
    let pool = state.pool.lock().await;
    let movement_type = if quantity >= 0.0 { "in" } else { "adjustment" };
    let notes = if note.trim().is_empty() {
        None
    } else {
        Some(note)
    };
    db::inventory::add_stock(&pool, design_id, branch_id, quantity, movement_type, None, notes)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn transfer_stock(
    state: State<'_, AppState>,
    design_id: String,
    from_branch_id: String,
    to_branch_id: String,
    quantity: f64,
) -> Result<bool, String> {
    let pool = state.pool.lock().await;
    db::inventory::transfer_stock(&pool, design_id, from_branch_id, to_branch_id, quantity)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_stock_history(
    state: State<'_, AppState>,
    design_id: String,
) -> Result<Vec<InventoryMovement>, String> {
    let pool = state.pool.lock().await;
    db::inventory::get_inventory_movements(&pool, design_id, 100)
        .await
        .map_err(|e| e.to_string())
}
