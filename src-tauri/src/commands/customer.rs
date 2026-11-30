use crate::db;
use crate::models::Customer;
use crate::state::AppState;
use serde::Deserialize;
use tauri::State;

#[derive(Debug, Deserialize)]
pub struct CustomerInput {
    pub name: String,
    pub address: Option<String>,
    pub gstin: Option<String>,
    pub cell: Option<String>,
}

#[tauri::command]
pub async fn search_customers(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<Customer>, String> {
    let pool = state.pool.lock().await;
    db::customer::search_customers(&pool, query)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_customer(
    state: State<'_, AppState>,
    customer_id: String,
) -> Result<Customer, String> {
    let pool = state.pool.lock().await;
    db::customer::get_customer(&pool, &customer_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_customer(
    state: State<'_, AppState>,
    data: CustomerInput,
) -> Result<Customer, String> {
    let pool = state.pool.lock().await;
    db::customer::upsert_customer(&pool, data.name, data.address, data.gstin, data.cell)
        .await
        .map_err(|e| e.to_string())
}
