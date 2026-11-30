# Integration & Build Spec — WallBill

## Role
Senior Rust/Tauri developer. Wire everything together. Final integration, build config, and app scaffold.

## Your Job
1. Scaffold the Tauri v2 project structure
2. Create `Cargo.toml` with all deps
3. Create `tauri.conf.json` with correct config
4. Create `main.rs` that:
   - Initializes SQLite pool
   - Runs migrations
   - Manages app state
   - Registers ALL Tauri commands from backend/pdf/sync agents
   - Sets up background sync timer
5. Wire frontend pages into router
6. Ensure app builds with `cargo tauri build`

---

## Project Structure (create all these files/dirs)

```
C:\Rajendran\apps\billing\
├── src-tauri/
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json
│   ├── icons/           (copy default Tauri icons)
│   ├── migrations/
│   │   └── 001_init.sql
│   ├── resources/
│   │   └── fonts/
│   │       ├── Inter-Regular.ttf
│   │       └── Inter-Bold.ttf
│   └── src/
│       ├── main.rs
│       ├── state.rs
│       ├── error.rs
│       ├── db/
│       │   ├── mod.rs
│       │   ├── migrations.rs
│       │   ├── catalogue.rs
│       │   ├── invoice.rs
│       │   ├── inventory.rs
│       │   ├── customer.rs
│       │   └── settings.rs
│       ├── commands/
│       │   ├── mod.rs
│       │   ├── catalogue.rs
│       │   ├── invoice.rs
│       │   ├── inventory.rs
│       │   ├── customer.rs
│       │   ├── dashboard.rs
│       │   ├── settings.rs
│       │   └── sync.rs
│       ├── models/
│       │   └── mod.rs      ← all shared structs
│       ├── pdf/
│       │   └── mod.rs
│       └── sync/
│           ├── mod.rs
│           └── supabase.rs
├── src/                    ← frontend
│   ├── index.html
│   ├── css/
│   ├── js/
│   └── pages/
├── docs/                   ← spec files
└── .gitignore
```

---

## Cargo.toml (complete)

```toml
[package]
name = "wallbill"
version = "0.1.0"
description = "Salem Wallpapers Billing Software"
authors = ["Salem Wallpapers"]
license = ""
repository = ""
edition = "2021"

[lib]
name = "wallbill_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["macos-private-api"] }
tauri-plugin-dialog = "2"
tauri-plugin-fs = "2"
tauri-plugin-shell = "2"
tauri-plugin-http = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sqlx = { version = "0.7", features = ["sqlite", "runtime-tokio-rustls", "chrono", "uuid", "macros"] }
uuid = { version = "1", features = ["v4"] }
chrono = { version = "0.4", features = ["serde"] }
anyhow = "1"
tokio = { version = "1", features = ["full"] }
image = { version = "0.24", features = ["jpeg", "png", "webp"] }
base64 = "0.21"
printpdf = "0.6"
reqwest = { version = "0.11", features = ["json", "rustls-tls"], default-features = false }
log = "0.4"
env_logger = "0.10"

[profile.release]
panic = "abort"
codegen-units = 1
lto = true
opt-level = "s"
strip = true
```

---

## tauri.conf.json (key sections)

```json
{
  "productName": "WallBill",
  "version": "0.1.0",
  "identifier": "com.salemwallpapers.wallbill",
  "build": {
    "frontendDist": "../src",
    "devUrl": "../src/index.html"
  },
  "app": {
    "windows": [{
      "title": "WallBill — Salem Wallpapers",
      "width": 1280,
      "height": 800,
      "minWidth": 1024,
      "minHeight": 600,
      "resizable": true,
      "fullscreen": false,
      "center": true
    }],
    "security": {
      "csp": null
    }
  },
  "bundle": {
    "active": true,
    "targets": "nsis",
    "icon": ["icons/32x32.png", "icons/128x128.png", "icons/128x128@2x.png", "icons/icon.ico"]
  }
}
```

---

## main.rs skeleton

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod db;
mod error;
mod models;
mod pdf;
mod state;
mod sync;

use state::AppState;
use std::sync::Arc;
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    env_logger::init();
    
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_http::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir().unwrap();
            std::fs::create_dir_all(&app_data_dir).unwrap();
            
            // Create images dir
            std::fs::create_dir_all(app_data_dir.join("images/designs")).unwrap();
            std::fs::create_dir_all(app_data_dir.join("exports")).unwrap();
            
            // Init DB pool
            let db_path = app_data_dir.join("wallbill.db");
            let rt = tokio::runtime::Handle::current();
            let pool = rt.block_on(async {
                db::init_pool(&db_path.to_string_lossy()).await.unwrap()
            });
            rt.block_on(db::run_migrations(&pool)).unwrap();
            
            let state = AppState {
                pool: Arc::new(Mutex::new(pool)),
                app_data_dir: app_data_dir.clone(),
            };
            
            app.manage(state);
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
            commands::catalogue::set_primary_image,
            // Invoice
            commands::invoice::get_next_order_no,
            commands::invoice::create_invoice,
            commands::invoice::update_invoice,
            commands::invoice::get_invoice,
            commands::invoice::list_invoices,
            commands::invoice::delete_invoice,
            commands::invoice::add_payment,
            commands::invoice::generate_invoice_pdf,
            // Inventory
            commands::inventory::get_inventory,
            commands::inventory::update_stock,
            commands::inventory::transfer_stock,
            commands::inventory::get_inventory_movements,
            // Customer
            commands::customer::search_customers,
            commands::customer::upsert_customer,
            // Dashboard
            commands::dashboard::get_dashboard_stats,
            // Settings
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::verify_pin,
            commands::settings::set_pin,
            // Sync
            commands::sync::sync_now,
            commands::sync::get_sync_status,
            commands::sync::test_cloud_connection,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

---

## Frontend Router (src/js/app.js)
Single-page app via hash routing:
```javascript
const routes = {
  '#/dashboard': 'pages/dashboard.html',
  '#/catalogue': 'pages/catalogue.html',
  '#/invoice/new': 'pages/invoice.html',
  '#/invoice/:id': 'pages/invoice.html',
  '#/sales': 'pages/sales.html',
  '#/inventory': 'pages/inventory.html',
  '#/settings': 'pages/settings.html',
};
```

## PIN Lock Screen
Show on app start BEFORE loading any content.
Simple centered form:
```
  WALLBILL
  Enter PIN to continue
  [_ _ _ _ (dots)]
  [Unlock]
```
If no PIN set → prompt to set one.

---

## Build Commands
```bash
# Dev
cargo tauri dev

# Production build (creates installer)
cargo tauri build
```

Output: `src-tauri/target/release/bundle/nsis/WallBill_0.1.0_x64-setup.exe`

---

## Seed Data (insert on first run)
```sql
-- Default branches
INSERT OR IGNORE INTO branches VALUES ('branch-ho', 'HO (Head Office)', '51/1 Tamilsangam Rd, Salem 636007', '90900 39001', datetime('now'));
INSERT OR IGNORE INTO branches VALUES ('branch-bo', 'BO (Branch Office)', 'VSA Complex, Omalur Main Rd, Salem 636004', '90800 88001', datetime('now'));

-- Default catalogue groups
INSERT OR IGNORE INTO catalogue_groups VALUES ('grp-wallpaper', 'GRP001', 'Imported Wallpapers', 'wallpaper', datetime('now'));
INSERT OR IGNORE INTO catalogue_groups VALUES ('grp-flooring', 'GRP002', 'Vinyl Flooring', 'flooring', datetime('now'));
INSERT OR IGNORE INTO catalogue_groups VALUES ('grp-curtains', 'GRP003', 'Curtains & Blinds', 'curtain', datetime('now'));
```

---

## Output Expected
Complete, buildable Tauri v2 project at `C:\Rajendran\apps\billing\`
Running `cargo tauri dev` should launch the app without errors.
All files wired together.
