#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
pub use wallbill_lib::{db, error, models, pdf, state, sync};

use state::AppState;
use std::sync::Arc;
use tauri::Manager;
use tokio::sync::Mutex;

fn main() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_http::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app_data_dir");
            std::fs::create_dir_all(&app_data_dir)?;

            let db_path = app_data_dir.join("wallbill.db");
            let db_path_str = db_path.to_string_lossy().to_string();
            let seed_dir = app_data_dir.clone();

            let pool = tauri::async_runtime::block_on(async move {
                let pool = db::init_pool(&db_path_str)
                    .await
                    .expect("failed to initialize sqlite pool");
                db::run_migrations(&pool)
                    .await
                    .expect("failed to run database migrations");
                let _ = db::seed_sample_images(&pool, &seed_dir).await;
                pool
            });

            app.manage(AppState {
                pool: Arc::new(Mutex::new(pool)),
                app_data_dir,
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Catalogue
            commands::catalogue::get_catalogue_groups,
            commands::catalogue::create_catalogue_group,
            commands::catalogue::update_catalogue_group,
            commands::catalogue::delete_catalogue_group,
            commands::catalogue::search_designs,
            commands::catalogue::get_design,
            commands::catalogue::create_design,
            commands::catalogue::update_design,
            commands::catalogue::delete_design,
            commands::catalogue::upload_design_image,
            commands::catalogue::delete_design_image,
            // Invoice & Payments
            commands::invoice::get_next_order_no,
            commands::invoice::create_invoice,
            commands::invoice::update_invoice,
            commands::invoice::get_invoice,
            commands::invoice::list_invoices,
            commands::invoice::delete_invoice,
            commands::invoice::add_payment,
            commands::invoice::get_payments,
            commands::invoice::generate_invoice_pdf,
            commands::invoice::open_file,
            commands::invoice::upload_quotation,
            commands::invoice::convert_quotation_to_invoice,
            // Inventory
            commands::inventory::get_inventory,
            commands::inventory::add_stock,
            commands::inventory::transfer_stock,
            commands::inventory::get_stock_history,
            // Customer
            commands::customer::search_customers,
            commands::customer::get_customer,
            commands::customer::create_customer,
            // Dashboard
            commands::dashboard::get_dashboard_stats,
            // Settings & Branches & Backup
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::verify_pin,
            commands::settings::set_pin,
            commands::settings::get_branches,
            commands::settings::create_branch,
            commands::settings::update_branch,
            commands::settings::delete_branch,
            commands::settings::export_backup,
            commands::settings::import_backup,
            commands::settings::clear_all_data,
            // Sync
            commands::sync::sync_now,
            commands::sync::get_sync_status,
            commands::sync::test_cloud_connection,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WallBill application");
}
