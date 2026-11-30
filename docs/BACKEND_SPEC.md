# Backend Developer Spec — WallBill

## Role
Rust developer. Build entire Tauri v2 backend: SQLite schema, SQLx queries, Tauri commands, file storage.

## Stack
- **Rust** (stable)
- **Tauri v2** — desktop app shell
- **SQLx** — async SQLite (compile-time checked queries)
- **Serde / serde_json** — serialization
- **uuid** — unique IDs
- **chrono** — dates
- **tokio** — async runtime
- **anyhow** — error handling
- **image** crate — thumbnail generation from uploaded images
- **base64** — encode thumbnails for frontend display

## Project Init
```bash
cargo install create-tauri-app
cargo create-tauri-app wallbill --template vanilla
cd wallbill
```

## Cargo.toml deps
```toml
[dependencies]
tauri = { version = "2", features = [] }
tauri-plugin-dialog = "2"
tauri-plugin-fs = "2"
tauri-plugin-shell = "2"
sqlx = { version = "0.7", features = ["sqlite", "runtime-tokio-rustls", "chrono", "uuid"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
uuid = { version = "1", features = ["v4"] }
chrono = { version = "0.4", features = ["serde"] }
anyhow = "1"
tokio = { version = "1", features = ["full"] }
image = "0.24"
base64 = "0.21"
printpdf = "0.6"
reqwest = { version = "0.11", features = ["json"] }
```

---

## SQLite Schema

```sql
-- BRANCHES
CREATE TABLE IF NOT EXISTS branches (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,         -- "HO", "BO", etc
  address TEXT,
  phone TEXT,
  created_at TEXT NOT NULL
);

-- CATALOGUE GROUPS
CREATE TABLE IF NOT EXISTS catalogue_groups (
  id TEXT PRIMARY KEY,
  group_no TEXT NOT NULL UNIQUE,   -- e.g. "GRP001"
  name TEXT NOT NULL,              -- "Imported Wallpaper", "Vinyl Flooring"
  category TEXT NOT NULL,          -- "wallpaper" | "flooring" | "curtain" | "blind" | "other"
  created_at TEXT NOT NULL
);

-- DESIGNS
CREATE TABLE IF NOT EXISTS designs (
  id TEXT PRIMARY KEY,
  design_no TEXT NOT NULL UNIQUE,  -- D.No like "63180"
  group_id TEXT NOT NULL REFERENCES catalogue_groups(id),
  name TEXT NOT NULL,              -- "50 Metallic Catalock"
  hsn_code TEXT,                   -- HSN number
  unit TEXT NOT NULL DEFAULT 'sqft', -- "roll" | "sqft" | "meter" | "piece"
  rate REAL NOT NULL DEFAULT 0,
  description TEXT,
  is_active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

-- DESIGN IMAGES
CREATE TABLE IF NOT EXISTS design_images (
  id TEXT PRIMARY KEY,
  design_id TEXT NOT NULL REFERENCES designs(id) ON DELETE CASCADE,
  file_path TEXT NOT NULL,         -- absolute path on disk
  thumbnail_path TEXT,             -- smaller version for fast load
  is_primary INTEGER NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);

-- INVENTORY
CREATE TABLE IF NOT EXISTS inventory (
  id TEXT PRIMARY KEY,
  design_id TEXT NOT NULL REFERENCES designs(id),
  branch_id TEXT NOT NULL REFERENCES branches(id),
  quantity REAL NOT NULL DEFAULT 0,
  unit TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE(design_id, branch_id)
);

-- INVENTORY MOVEMENTS
CREATE TABLE IF NOT EXISTS inventory_movements (
  id TEXT PRIMARY KEY,
  design_id TEXT NOT NULL REFERENCES designs(id),
  from_branch_id TEXT,
  to_branch_id TEXT,
  quantity REAL NOT NULL,
  movement_type TEXT NOT NULL,     -- "purchase" | "sale" | "transfer" | "adjustment"
  reference_id TEXT,               -- invoice_id or transfer_id
  notes TEXT,
  created_at TEXT NOT NULL
);

-- CUSTOMERS
CREATE TABLE IF NOT EXISTS customers (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  address TEXT,
  gstin TEXT,
  cell TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

-- INVOICES
CREATE TABLE IF NOT EXISTS invoices (
  id TEXT PRIMARY KEY,
  order_form_no INTEGER NOT NULL UNIQUE,  -- auto-increment order number
  branch_id TEXT NOT NULL REFERENCES branches(id),
  customer_id TEXT REFERENCES customers(id),
  customer_name TEXT NOT NULL,     -- denormalized for speed
  customer_address TEXT,
  customer_gstin TEXT,
  customer_cell TEXT,
  invoice_date TEXT NOT NULL,      -- ISO date string
  subtotal REAL NOT NULL DEFAULT 0,
  discount REAL NOT NULL DEFAULT 0,
  transport REAL NOT NULL DEFAULT 0,
  gst_type TEXT,                   -- NULL | "cgst_sgst" | "igst"
  gst_rate REAL DEFAULT 0,         -- e.g. 18.0
  gst_amount REAL DEFAULT 0,
  total REAL NOT NULL DEFAULT 0,
  advance REAL NOT NULL DEFAULT 0,
  balance REAL NOT NULL DEFAULT 0,
  status TEXT NOT NULL DEFAULT 'unpaid', -- "unpaid" | "partial" | "paid"
  notes TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

-- INVOICE ITEMS
CREATE TABLE IF NOT EXISTS invoice_items (
  id TEXT PRIMARY KEY,
  invoice_id TEXT NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
  design_id TEXT REFERENCES designs(id),  -- NULL for free-text items
  description TEXT NOT NULL,
  hsn_code TEXT,
  quantity REAL NOT NULL DEFAULT 1,
  unit TEXT,
  rate REAL NOT NULL DEFAULT 0,
  amount REAL NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0
);

-- PAYMENTS
CREATE TABLE IF NOT EXISTS payments (
  id TEXT PRIMARY KEY,
  invoice_id TEXT NOT NULL REFERENCES invoices(id),
  amount REAL NOT NULL,
  payment_date TEXT NOT NULL,
  method TEXT,                     -- "cash" | "upi" | "bank" | "cheque"
  notes TEXT,
  created_at TEXT NOT NULL
);

-- SYNC LOG (for cloud sync tracking)
CREATE TABLE IF NOT EXISTS sync_log (
  id TEXT PRIMARY KEY,
  table_name TEXT NOT NULL,
  record_id TEXT NOT NULL,
  operation TEXT NOT NULL,         -- "insert" | "update" | "delete"
  synced INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);
```

---

## Tauri Commands to Implement

### Catalogue Commands
```rust
// Groups
get_catalogue_groups() -> Vec<CatalogueGroup>
create_catalogue_group(name, category, group_no) -> CatalogueGroup
update_catalogue_group(id, name) -> CatalogueGroup
delete_catalogue_group(id) -> bool

// Designs
search_designs(query: String, group_id: Option<String>) -> Vec<DesignWithImages>
  // searches design_no LIKE query OR name LIKE query
get_design(id) -> DesignWithImages
create_design(design_no, group_id, name, hsn, unit, rate, description) -> Design
update_design(id, ...) -> Design
delete_design(id) -> bool

// Images
upload_design_image(design_id, source_path) -> DesignImage
  // copies file to app data dir, generates thumbnail, saves paths
delete_design_image(image_id) -> bool
set_primary_image(image_id) -> bool
get_design_image_base64(image_id) -> String  // for PDF embedding
```

### Invoice Commands
```rust
get_next_order_no() -> i64
create_invoice(InvoiceInput) -> Invoice
update_invoice(id, InvoiceInput) -> Invoice
get_invoice(id) -> InvoiceWithItems
list_invoices(filter: InvoiceFilter) -> Vec<InvoiceSummary>
  // filter: date_from, date_to, branch_id, customer_id, status
delete_invoice(id) -> bool
add_payment(invoice_id, amount, date, method) -> Payment
generate_invoice_pdf(invoice_id) -> String  // returns PDF file path
```

### Inventory Commands
```rust
get_inventory(branch_id: Option<String>) -> Vec<InventoryItem>
update_stock(design_id, branch_id, quantity, reason) -> InventoryItem
transfer_stock(design_id, from_branch, to_branch, quantity) -> bool
get_inventory_movements(design_id, limit) -> Vec<Movement>
```

### Dashboard Commands
```rust
get_dashboard_stats(branch_id: Option<String>) -> DashboardStats {
  today_sales: f64,
  week_sales: f64,
  month_sales: f64,
  total_outstanding: f64,
  invoice_count_today: i32,
  top_designs: Vec<(String, f64)>,  // design_no, total_sold
  low_stock: Vec<InventoryAlert>,
}
```

### Customer Commands
```rust
search_customers(query) -> Vec<Customer>
upsert_customer(name, address, gstin, cell) -> Customer
```

### Settings Commands
```rust
get_settings() -> AppSettings
save_settings(AppSettings) -> bool
verify_pin(pin: String) -> bool
set_pin(pin: String) -> bool
test_cloud_connection(url, key) -> bool
```

---

## File Storage
```
AppData/com.salemwallpapers.wallbill/
├── wallbill.db          ← SQLite database
├── images/
│   ├── designs/
│   │   ├── {design_id}/
│   │   │   ├── {image_id}.jpg       ← full size (max 2MB, compress if larger)
│   │   │   └── {image_id}_thumb.jpg ← 200x200 thumbnail
└── exports/             ← generated PDFs
```

## Image Processing on Upload
1. Copy source file to designs/{design_id}/ directory
2. If image > 2MB, compress with `image` crate (quality 80)
3. Generate 200x200 thumbnail (crop center)
4. Save both paths to DB
5. Return DesignImage struct

---

## Error Handling
- All commands return `Result<T, String>` (Tauri requires String errors)
- Use `anyhow` internally, convert with `.map_err(|e| e.to_string())`
- DB errors: log + return user-friendly message

## State Management
- `AppState` struct with `SqlitePool` and `AppSettings`
- Wrapped in `Mutex<AppState>` via Tauri `manage()`
- DB pool created once at startup, used everywhere

## DB Init
- Run migrations on startup via `sqlx::migrate!()`
- Store migrations in `src-tauri/migrations/`

---

## Output Expected
Complete working Rust code for:
- `src-tauri/src/main.rs`
- `src-tauri/src/db/` (all models + queries)
- `src-tauri/src/commands/` (all Tauri commands)
- `src-tauri/src/models/` (data structs)
- `src-tauri/migrations/001_init.sql`
- `src-tauri/Cargo.toml`
- `tauri.conf.json`

All code must compile. Use `cargo check` to verify.
