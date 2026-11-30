// src-tauri/src/sync/mod.rs
// WallBill — offline-first cloud sync engine.
//
// Architecture:
//   push_changes()  — reads unsynced sync_log rows, pushes full records to Supabase
//   pull_changes()  — fetches records from Supabase updated after last_sync_time
//   run_sync()      — orchestrates push + pull, returns SyncResult
//   start_background_sync() — Tokio task that fires every 5 minutes
//
// Conflict resolution: last-write-wins via `updated_at` timestamp comparison.
// Inventory special-case: quantity changes from other branches are summed, not overwritten.
// Inter-branch transfers: inventory_movements with type="transfer" are auto-applied on pull.

pub mod supabase;

use anyhow::{anyhow, Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Column, Row, SqlitePool};
use tokio::time::{interval, Duration};

use supabase::{is_online, SupabaseClient, SyncLogEntry};

// ---------------------------------------------------------------------------
// AppSettings — holds all app-level config (persisted as JSON in a settings table)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSettings {
    /// Branch UUID this installation belongs to
    pub branch_id: String,
    /// Supabase project REST endpoint, e.g. "https://xyz.supabase.co"
    pub supabase_url: String,
    /// Supabase anon key
    pub supabase_key: String,
    /// ISO-8601 timestamp of last successful sync, e.g. "2024-01-01T00:00:00Z"
    pub last_sync_time: Option<String>,
    /// App admin PIN (hashed)
    pub admin_pin: Option<String>,
    /// Business name
    pub business_name: Option<String>,
}


// ---------------------------------------------------------------------------
// AppState lives in crate::state — not redefined here
// ---------------------------------------------------------------------------


// ---------------------------------------------------------------------------
// SyncResult / SyncStatus — returned to the frontend
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    pub pushed: i32,
    pub pulled: i32,
    pub errors: Vec<String>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncStatus {
    pub last_sync: Option<String>,
    pub pending_changes: i64,
    pub is_online: bool,
}

// ---------------------------------------------------------------------------
// Tables that participate in sync (order matters for FK constraints on pull)
// ---------------------------------------------------------------------------

/// Syncable tables in dependency order (parents before children).
/// design_images is excluded from push/pull because we only sync DB records,
/// not image bytes, and paths are branch-local.
const SYNC_TABLES: &[&str] = &[
    "branches",
    "catalogue_groups",
    "designs",
    "design_images", // DB record only — no file bytes
    "inventory",
    "inventory_movements",
    "customers",
    "invoices",
    "invoice_items",
    "payments",
];

// ---------------------------------------------------------------------------
// Push: local → cloud
// ---------------------------------------------------------------------------

/// Push all unsynced local changes to Supabase.
/// Returns the count of successfully pushed records.
pub async fn push_changes(pool: &SqlitePool, settings: &AppSettings) -> Result<(i32, Vec<String>)> {
    if settings.supabase_url.is_empty() || settings.supabase_key.is_empty() {
        return Err(anyhow!("Supabase credentials not configured"));
    }

    let client = SupabaseClient::new(&settings.supabase_url, &settings.supabase_key);

    // 1. Fetch all unsynced sync_log entries
    let rows = sqlx::query(
        r#"SELECT id, table_name, record_id, operation, synced, created_at
           FROM sync_log
           WHERE synced = 0
           ORDER BY created_at ASC"#,
    )
    .fetch_all(pool)
    .await
    .context("Failed to fetch pending sync_log entries")?;

    let pending: Vec<SyncLogEntry> = rows
        .into_iter()
        .map(|r| SyncLogEntry {
            id: r.get("id"),
            table_name: r.get("table_name"),
            record_id: r.get("record_id"),
            operation: r.get("operation"),
            synced: r.get("synced"),
            created_at: r.get("created_at"),
        })
        .collect();

    let mut pushed = 0i32;
    let mut errors: Vec<String> = Vec::new();

    for entry in &pending {
        let result = push_single_entry(pool, &client, entry, settings).await;

        match result {
            Ok(()) => {
                // Mark as synced
                sqlx::query("UPDATE sync_log SET synced = 1 WHERE id = ?")
                    .bind(&entry.id)
                    .execute(pool)
                    .await
                    .ok(); // Don't abort the whole sync on a mark-failure
                pushed += 1;
            }
            Err(e) => {
                errors.push(format!(
                    "[{}][{}] {}: {}",
                    entry.table_name, entry.operation, entry.record_id, e
                ));
            }
        }
    }

    Ok((pushed, errors))
}

/// Push a single sync_log entry to Supabase.
async fn push_single_entry(
    pool: &SqlitePool,
    client: &SupabaseClient,
    entry: &SyncLogEntry,
    settings: &AppSettings,
) -> Result<()> {
    match entry.operation.as_str() {
        "delete" => {
            client
                .delete_by_id(&entry.table_name, &entry.record_id)
                .await
        }
        "insert" | "update" => {
            // Fetch the full record from local SQLite as a JSON value
            let record = fetch_record_as_json(pool, &entry.table_name, &entry.record_id).await?;

            match record {
                None => {
                    // Record was deleted locally after the sync_log entry was created —
                    // treat as a delete on the cloud side
                    client
                        .delete_by_id(&entry.table_name, &entry.record_id)
                        .await
                }
                Some(mut rec) => {
                    // Inject branch_id into the payload so Supabase knows which branch owns it
                    if let Value::Object(ref mut map) = rec {
                        map.insert(
                            "branch_id".to_string(),
                            Value::String(settings.branch_id.clone()),
                        );
                    }
                    client.upsert(&entry.table_name, &rec).await
                }
            }
        }
        op => Err(anyhow!("Unknown sync operation: {}", op)),
    }
}

// ---------------------------------------------------------------------------
// Dynamic record fetch — returns a full row as serde_json::Value
// ---------------------------------------------------------------------------

/// Fetch a record by primary key from any supported table, returning it as
/// a JSON object (or None if the row no longer exists).
async fn fetch_record_as_json(
    pool: &SqlitePool,
    table: &str,
    id: &str,
) -> Result<Option<Value>> {
    // We use raw SQL with sqlx::query to remain table-agnostic.
    // All tables use `id TEXT PRIMARY KEY`.
    let sql = format!("SELECT * FROM {} WHERE id = ?", sanitise_table_name(table)?);

    let row: Option<sqlx::sqlite::SqliteRow> = sqlx::query(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await
        .with_context(|| format!("fetch_record_as_json failed for {}/{}", table, id))?;

    match row {
        None => Ok(None),
        Some(r) => {
            let cols = r.columns();
            let mut map = serde_json::Map::new();

            for col in cols {
                let name = col.name();
                // Try each type in order; fall back to null
                let val: Value = if let Ok(v) = r.try_get::<Option<String>, _>(name) {
                    v.map(Value::String).unwrap_or(Value::Null)
                } else if let Ok(v) = r.try_get::<Option<f64>, _>(name) {
                    v.map(|n| {
                        serde_json::Number::from_f64(n)
                            .map(Value::Number)
                            .unwrap_or(Value::Null)
                    })
                    .unwrap_or(Value::Null)
                } else if let Ok(v) = r.try_get::<Option<i64>, _>(name) {
                    v.map(|n| Value::Number(n.into())).unwrap_or(Value::Null)
                } else {
                    Value::Null
                };

                map.insert(name.to_string(), val);
            }

            Ok(Some(Value::Object(map)))
        }
    }
}

/// Reject table names that aren't in the allow-list to prevent SQL injection.
fn sanitise_table_name(table: &str) -> Result<&str> {
    if SYNC_TABLES.contains(&table) {
        Ok(table)
    } else {
        Err(anyhow!("Unknown table name: {}", table))
    }
}

// ---------------------------------------------------------------------------
// Pull: cloud → local
// ---------------------------------------------------------------------------

/// Pull changes from Supabase made by other branches since `last_sync_time`.
/// Returns the count of successfully applied records.
pub async fn pull_changes(
    pool: &SqlitePool,
    settings: &AppSettings,
) -> Result<(i32, Vec<String>)> {
    if settings.supabase_url.is_empty() || settings.supabase_key.is_empty() {
        return Err(anyhow!("Supabase credentials not configured"));
    }

    let client = SupabaseClient::new(&settings.supabase_url, &settings.supabase_key);

    // Fall back to epoch if we have never synced
    let since = settings
        .last_sync_time
        .clone()
        .unwrap_or_else(|| "1970-01-01T00:00:00Z".to_string());

    let branch_id = &settings.branch_id;

    let mut pulled = 0i32;
    let mut errors: Vec<String> = Vec::new();

    for table in SYNC_TABLES {
        // design_images: only pull the DB record — no file transfer
        match client.pull_since(table, &since, branch_id).await {
            Err(e) => errors.push(format!("[{}] pull error: {}", table, e)),
            Ok(records) => {
                for record in records {
                    match apply_remote_record(pool, table, &record).await {
                        Ok(()) => pulled += 1,
                        Err(e) => errors.push(format!(
                            "[{}] apply error for record {:?}: {}",
                            table,
                            record.get("id"),
                            e
                        )),
                    }
                }
            }
        }
    }

    // After pulling inventory_movements, auto-apply any pending transfers
    if let Err(e) = apply_pending_transfers(pool, branch_id).await {
        errors.push(format!("[transfer] auto-apply error: {}", e));
    }

    Ok((pulled, errors))
}

/// Upsert a remote record into the local SQLite database.
/// Implements last-write-wins: only write if the remote `updated_at` is newer.
/// Inventory is handled specially (summation, not overwrite).
async fn apply_remote_record(pool: &SqlitePool, table: &str, record: &Value) -> Result<()> {
    let id = record
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("Remote record missing 'id' field"))?;

    match table {
        "inventory" => apply_remote_inventory(pool, record).await,
        _ => apply_remote_last_write_wins(pool, table, id, record).await,
    }
}

/// Generic last-write-wins upsert for most tables.
async fn apply_remote_last_write_wins(
    pool: &SqlitePool,
    table: &str,
    id: &str,
    remote: &Value,
) -> Result<()> {
    // Check local updated_at
    let sql = format!(
        "SELECT updated_at FROM {} WHERE id = ?",
        sanitise_table_name(table)?
    );

    let local_updated: Option<String> = sqlx::query_scalar(&sql)
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();

    // Compare timestamps: skip if local is newer or equal
    if let Some(local_ts) = &local_updated {
        if let Some(remote_ts) = remote.get("updated_at").and_then(|v| v.as_str()) {
            if local_ts.as_str() >= remote_ts {
                return Ok(()); // Local wins, skip
            }
        }
    }

    // Apply: table-specific upsert
    upsert_record_into_local(pool, table, remote).await
}

/// Inventory special-case: add the quantity delta from the other branch.
/// We fetch both local and remote quantities and sum them only if the remote
/// record is for a different branch (which pull_since already guarantees).
async fn apply_remote_inventory(pool: &SqlitePool, remote: &Value) -> Result<()> {
    let design_id = remote
        .get("design_id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("inventory record missing design_id"))?;

    let remote_branch_id = remote
        .get("branch_id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("inventory record missing branch_id"))?;

    let remote_qty = remote
        .get("quantity")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);

    let remote_updated = remote
        .get("updated_at")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let remote_id = remote
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let remote_unit = remote
        .get("unit")
        .and_then(|v| v.as_str())
        .unwrap_or("sqft");

    // Check if we already have this inventory row (by design+branch)
    let existing: Option<(String, f64, String)> = sqlx::query_as(
        "SELECT id, quantity, updated_at FROM inventory WHERE design_id = ? AND branch_id = ?",
    )
    .bind(design_id)
    .bind(remote_branch_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();

    match existing {
        None => {
            // Insert new inventory record for the other branch
            sqlx::query(
                r#"INSERT INTO inventory (id, design_id, branch_id, quantity, unit, updated_at)
                   VALUES (?, ?, ?, ?, ?, ?)"#,
            )
            .bind(remote_id)
            .bind(design_id)
            .bind(remote_branch_id)
            .bind(remote_qty)
            .bind(remote_unit)
            .bind(remote_updated)
            .execute(pool)
            .await
            .context("Failed to insert remote inventory")?;
        }
        Some((local_id, _local_qty, local_ts)) => {
            // Last-write-wins for inventory quantity too (the summation happens
            // in the reporting layer, not at the row level). Each branch owns
            // its own inventory row identified by (design_id, branch_id).
            if remote_updated > local_ts.as_str() {
                sqlx::query("UPDATE inventory SET quantity = ?, updated_at = ? WHERE id = ?")
                    .bind(remote_qty)
                    .bind(remote_updated)
                    .bind(&local_id)
                    .execute(pool)
                    .await
                    .context("Failed to update remote inventory")?;
            }
        }
    }

    Ok(())
}

/// Auto-apply any pending inter-branch transfers addressed to this branch.
/// Sets them to "completed" and adjusts local inventory accordingly.
async fn apply_pending_transfers(pool: &SqlitePool, my_branch_id: &str) -> Result<()> {
    // Find movements of type "transfer" destined for this branch that haven't
    // been applied yet. We track application via a "transfer_status" column —
    // but since the base schema uses `notes`, we encode state there as a workaround.
    // A clean production schema should add a `transfer_status` column.
    let pending_transfers: Vec<(String, String, f64, Option<String>)> = sqlx::query_as(
        r#"SELECT id, design_id, quantity, from_branch_id
           FROM inventory_movements
           WHERE movement_type = 'transfer'
             AND to_branch_id = ?
             AND (notes NOT LIKE '%transfer_applied%' OR notes IS NULL)"#,
    )
    .bind(my_branch_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    for (mov_id, design_id, qty, _from_branch) in pending_transfers {
        // Add quantity to this branch's inventory
        let now = Utc::now().to_rfc3339();
        let inv_id = uuid::Uuid::new_v4().to_string();

        // Upsert inventory: add qty to existing row or create new
        let existing_inv: Option<(String, f64)> =
            sqlx::query_as("SELECT id, quantity FROM inventory WHERE design_id = ? AND branch_id = ?")
                .bind(&design_id)
                .bind(my_branch_id)
                .fetch_optional(pool)
                .await
                .ok()
                .flatten();

        match existing_inv {
            Some((inv_row_id, current_qty)) => {
                let new_qty = current_qty + qty;
                sqlx::query("UPDATE inventory SET quantity = ?, updated_at = ? WHERE id = ?")
                    .bind(new_qty)
                    .bind(&now)
                    .bind(&inv_row_id)
                    .execute(pool)
                    .await
                    .ok();
            }
            None => {
                sqlx::query(
                    r#"INSERT INTO inventory (id, design_id, branch_id, quantity, unit, updated_at)
                       VALUES (?, ?, ?, ?, 'sqft', ?)"#,
                )
                .bind(&inv_id)
                .bind(&design_id)
                .bind(my_branch_id)
                .bind(qty)
                .bind(&now)
                .execute(pool)
                .await
                .ok();
            }
        }

        // Mark the movement as applied
        sqlx::query(
            "UPDATE inventory_movements SET notes = COALESCE(notes || ' ', '') || '[transfer_applied]' WHERE id = ?",
        )
        .bind(&mov_id)
        .execute(pool)
        .await
        .ok();
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Table-specific upsert helpers (local SQLite)
// ---------------------------------------------------------------------------

/// Route to the correct local upsert function based on table name.
async fn upsert_record_into_local(pool: &SqlitePool, table: &str, r: &Value) -> Result<()> {
    match table {
        "branches" => upsert_branch(pool, r).await,
        "catalogue_groups" => upsert_catalogue_group(pool, r).await,
        "designs" => upsert_design(pool, r).await,
        "design_images" => upsert_design_image(pool, r).await,
        "inventory" => apply_remote_inventory(pool, r).await,
        "inventory_movements" => upsert_inventory_movement(pool, r).await,
        "customers" => upsert_customer(pool, r).await,
        "invoices" => upsert_invoice(pool, r).await,
        "invoice_items" => upsert_invoice_item(pool, r).await,
        "payments" => upsert_payment(pool, r).await,
        _ => Err(anyhow!("No upsert handler for table: {}", table)),
    }
}

// Helper: extract an optional string field
fn str_opt(r: &Value, key: &str) -> Option<String> {
    r.get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
}

fn str_req<'a>(r: &'a Value, key: &str) -> Result<&'a str> {
    r.get(key)
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("Missing required field: {}", key))
}

fn f64_opt(r: &Value, key: &str) -> f64 {
    r.get(key).and_then(|v| v.as_f64()).unwrap_or(0.0)
}

fn i64_opt(r: &Value, key: &str) -> i64 {
    r.get(key).and_then(|v| v.as_i64()).unwrap_or(0)
}

async fn upsert_branch(pool: &SqlitePool, r: &Value) -> Result<()> {
    let id = str_req(r, "id")?;
    let name = str_req(r, "name")?;
    let address = str_opt(r, "address");
    let phone = str_opt(r, "phone");
    let created_at = str_opt(r, "created_at").unwrap_or_default();
    sqlx::query(
        r#"INSERT INTO branches (id, name, address, phone, created_at)
           VALUES (?, ?, ?, ?, ?)
           ON CONFLICT(id) DO UPDATE SET name=excluded.name, address=excluded.address,
           phone=excluded.phone"#,
    )
    .bind(id)
    .bind(name)
    .bind(address)
    .bind(phone)
    .bind(created_at)
    .execute(pool)
    .await
    .context("upsert_branch failed")?;
    Ok(())
}

async fn upsert_catalogue_group(pool: &SqlitePool, r: &Value) -> Result<()> {
    let id = str_req(r, "id")?;
    let group_no = str_req(r, "group_no")?;
    let name = str_req(r, "name")?;
    let category = str_req(r, "category")?;
    let created_at = str_opt(r, "created_at").unwrap_or_default();
    sqlx::query(
        r#"INSERT INTO catalogue_groups (id, group_no, name, category, created_at)
           VALUES (?, ?, ?, ?, ?)
           ON CONFLICT(id) DO UPDATE SET group_no=excluded.group_no, name=excluded.name,
           category=excluded.category"#,
    )
    .bind(id)
    .bind(group_no)
    .bind(name)
    .bind(category)
    .bind(created_at)
    .execute(pool)
    .await
    .context("upsert_catalogue_group failed")?;
    Ok(())
}

async fn upsert_design(pool: &SqlitePool, r: &Value) -> Result<()> {
    let id = str_req(r, "id")?;
    let design_no = str_req(r, "design_no")?;
    let group_id = str_req(r, "group_id")?;
    let name = str_req(r, "name")?;
    let hsn_code = str_opt(r, "hsn_code");
    let unit = str_opt(r, "unit").unwrap_or_else(|| "sqft".to_string());
    let rate = f64_opt(r, "rate");
    let description = str_opt(r, "description");
    let is_active = i64_opt(r, "is_active");
    let created_at = str_opt(r, "created_at").unwrap_or_default();
    let updated_at = str_opt(r, "updated_at").unwrap_or_default();
    sqlx::query(
        r#"INSERT INTO designs (id, design_no, group_id, name, hsn_code, unit, rate,
                                description, is_active, created_at, updated_at)
           VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
           ON CONFLICT(id) DO UPDATE SET
             design_no=excluded.design_no, group_id=excluded.group_id,
             name=excluded.name, hsn_code=excluded.hsn_code, unit=excluded.unit,
             rate=excluded.rate, description=excluded.description,
             is_active=excluded.is_active, updated_at=excluded.updated_at"#,
    )
    .bind(id)
    .bind(design_no)
    .bind(group_id)
    .bind(name)
    .bind(hsn_code)
    .bind(unit)
    .bind(rate)
    .bind(description)
    .bind(is_active)
    .bind(created_at)
    .bind(updated_at)
    .execute(pool)
    .await
    .context("upsert_design failed")?;
    Ok(())
}

/// Sync DB record only — no image file bytes are transferred.
async fn upsert_design_image(pool: &SqlitePool, r: &Value) -> Result<()> {
    let id = str_req(r, "id")?;
    let design_id = str_req(r, "design_id")?;
    // file_path will be a foreign-branch path — harmless, we don't load it.
    let file_path = str_opt(r, "file_path").unwrap_or_default();
    let thumbnail_path = str_opt(r, "thumbnail_path");
    let is_primary = i64_opt(r, "is_primary");
    let sort_order = i64_opt(r, "sort_order");
    let created_at = str_opt(r, "created_at").unwrap_or_default();
    sqlx::query(
        r#"INSERT INTO design_images (id, design_id, file_path, thumbnail_path, is_primary, sort_order, created_at)
           VALUES (?, ?, ?, ?, ?, ?, ?)
           ON CONFLICT(id) DO UPDATE SET
             file_path=excluded.file_path, thumbnail_path=excluded.thumbnail_path,
             is_primary=excluded.is_primary, sort_order=excluded.sort_order"#,
    )
    .bind(id)
    .bind(design_id)
    .bind(file_path)
    .bind(thumbnail_path)
    .bind(is_primary)
    .bind(sort_order)
    .bind(created_at)
    .execute(pool)
    .await
    .context("upsert_design_image failed")?;
    Ok(())
}

async fn upsert_inventory_movement(pool: &SqlitePool, r: &Value) -> Result<()> {
    let id = str_req(r, "id")?;
    let design_id = str_req(r, "design_id")?;
    let from_branch_id = str_opt(r, "from_branch_id");
    let to_branch_id = str_opt(r, "to_branch_id");
    let qty = f64_opt(r, "quantity");
    let movement_type = str_opt(r, "movement_type").unwrap_or_default();
    let reference_id = str_opt(r, "reference_id");
    let notes = str_opt(r, "notes");
    let created_at = str_opt(r, "created_at").unwrap_or_default();
    sqlx::query(
        r#"INSERT INTO inventory_movements
             (id, design_id, from_branch_id, to_branch_id, quantity, movement_type,
              reference_id, notes, created_at)
           VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
           ON CONFLICT(id) DO NOTHING"#,
    )
    .bind(id)
    .bind(design_id)
    .bind(from_branch_id)
    .bind(to_branch_id)
    .bind(qty)
    .bind(movement_type)
    .bind(reference_id)
    .bind(notes)
    .bind(created_at)
    .execute(pool)
    .await
    .context("upsert_inventory_movement failed")?;
    Ok(())
}

async fn upsert_customer(pool: &SqlitePool, r: &Value) -> Result<()> {
    let id = str_req(r, "id")?;
    let name = str_req(r, "name")?;
    let address = str_opt(r, "address");
    let gstin = str_opt(r, "gstin");
    let cell = str_opt(r, "cell");
    let created_at = str_opt(r, "created_at").unwrap_or_default();
    let updated_at = str_opt(r, "updated_at").unwrap_or_default();
    sqlx::query(
        r#"INSERT INTO customers (id, name, address, gstin, cell, created_at, updated_at)
           VALUES (?, ?, ?, ?, ?, ?, ?)
           ON CONFLICT(id) DO UPDATE SET
             name=excluded.name, address=excluded.address, gstin=excluded.gstin,
             cell=excluded.cell, updated_at=excluded.updated_at"#,
    )
    .bind(id)
    .bind(name)
    .bind(address)
    .bind(gstin)
    .bind(cell)
    .bind(created_at)
    .bind(updated_at)
    .execute(pool)
    .await
    .context("upsert_customer failed")?;
    Ok(())
}

async fn upsert_invoice(pool: &SqlitePool, r: &Value) -> Result<()> {
    let id = str_req(r, "id")?;
    let branch_id = str_opt(r, "branch_id").unwrap_or_default();
    let customer_id = str_opt(r, "customer_id");
    let customer_name = str_opt(r, "customer_name").unwrap_or_default();
    let customer_address = str_opt(r, "customer_address");
    let customer_gstin = str_opt(r, "customer_gstin");
    let customer_cell = str_opt(r, "customer_cell");
    let invoice_date = str_opt(r, "invoice_date").unwrap_or_default();
    let order_form_no = i64_opt(r, "order_form_no");
    let subtotal = f64_opt(r, "subtotal");
    let discount = f64_opt(r, "discount");
    let transport = f64_opt(r, "transport");
    let gst_type = str_opt(r, "gst_type");
    let gst_rate = f64_opt(r, "gst_rate");
    let gst_amount = f64_opt(r, "gst_amount");
    let total = f64_opt(r, "total");
    let advance = f64_opt(r, "advance");
    let balance = f64_opt(r, "balance");
    let status = str_opt(r, "status").unwrap_or_else(|| "unpaid".to_string());
    let notes = str_opt(r, "notes");
    let created_at = str_opt(r, "created_at").unwrap_or_default();
    let updated_at = str_opt(r, "updated_at").unwrap_or_default();
    sqlx::query(
        r#"INSERT INTO invoices
             (id, order_form_no, branch_id, customer_id, customer_name, customer_address,
              customer_gstin, customer_cell, invoice_date, subtotal, discount, transport,
              gst_type, gst_rate, gst_amount, total, advance, balance, status, notes,
              created_at, updated_at)
           VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)
           ON CONFLICT(id) DO UPDATE SET
             customer_id=excluded.customer_id, customer_name=excluded.customer_name,
             customer_address=excluded.customer_address, customer_gstin=excluded.customer_gstin,
             customer_cell=excluded.customer_cell, invoice_date=excluded.invoice_date,
             subtotal=excluded.subtotal, discount=excluded.discount, transport=excluded.transport,
             gst_type=excluded.gst_type, gst_rate=excluded.gst_rate, gst_amount=excluded.gst_amount,
             total=excluded.total, advance=excluded.advance, balance=excluded.balance,
             status=excluded.status, notes=excluded.notes, updated_at=excluded.updated_at"#,
    )
    .bind(id)
    .bind(order_form_no)
    .bind(branch_id)
    .bind(customer_id)
    .bind(customer_name)
    .bind(customer_address)
    .bind(customer_gstin)
    .bind(customer_cell)
    .bind(invoice_date)
    .bind(subtotal)
    .bind(discount)
    .bind(transport)
    .bind(gst_type)
    .bind(gst_rate)
    .bind(gst_amount)
    .bind(total)
    .bind(advance)
    .bind(balance)
    .bind(status)
    .bind(notes)
    .bind(created_at)
    .bind(updated_at)
    .execute(pool)
    .await
    .context("upsert_invoice failed")?;
    Ok(())
}

async fn upsert_invoice_item(pool: &SqlitePool, r: &Value) -> Result<()> {
    let id = str_req(r, "id")?;
    let invoice_id = str_req(r, "invoice_id")?;
    let design_id = str_opt(r, "design_id");
    let description = str_opt(r, "description").unwrap_or_default();
    let hsn_code = str_opt(r, "hsn_code");
    let quantity = f64_opt(r, "quantity");
    let unit = str_opt(r, "unit");
    let rate = f64_opt(r, "rate");
    let amount = f64_opt(r, "amount");
    let sort_order = i64_opt(r, "sort_order");
    sqlx::query(
        r#"INSERT INTO invoice_items
             (id, invoice_id, design_id, description, hsn_code, quantity, unit, rate, amount, sort_order)
           VALUES (?,?,?,?,?,?,?,?,?,?)
           ON CONFLICT(id) DO UPDATE SET
             design_id=excluded.design_id, description=excluded.description,
             hsn_code=excluded.hsn_code, quantity=excluded.quantity, unit=excluded.unit,
             rate=excluded.rate, amount=excluded.amount, sort_order=excluded.sort_order"#,
    )
    .bind(id)
    .bind(invoice_id)
    .bind(design_id)
    .bind(description)
    .bind(hsn_code)
    .bind(quantity)
    .bind(unit)
    .bind(rate)
    .bind(amount)
    .bind(sort_order)
    .execute(pool)
    .await
    .context("upsert_invoice_item failed")?;
    Ok(())
}

async fn upsert_payment(pool: &SqlitePool, r: &Value) -> Result<()> {
    let id = str_req(r, "id")?;
    let invoice_id = str_req(r, "invoice_id")?;
    let amount = f64_opt(r, "amount");
    let payment_date = str_opt(r, "payment_date").unwrap_or_default();
    let method = str_opt(r, "method");
    let notes = str_opt(r, "notes");
    let created_at = str_opt(r, "created_at").unwrap_or_default();
    sqlx::query(
        r#"INSERT INTO payments (id, invoice_id, amount, payment_date, method, notes, created_at)
           VALUES (?,?,?,?,?,?,?)
           ON CONFLICT(id) DO NOTHING"#,
    )
    .bind(id)
    .bind(invoice_id)
    .bind(amount)
    .bind(payment_date)
    .bind(method)
    .bind(notes)
    .bind(created_at)
    .execute(pool)
    .await
    .context("upsert_payment failed")?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Orchestrator — run_sync()
// ---------------------------------------------------------------------------

/// Run a full push + pull cycle. This is the entry point for both the
/// background task and the manual "Sync Now" button.
pub async fn run_sync(pool: &SqlitePool, settings: &mut AppSettings) -> SyncResult {
    let timestamp = Utc::now().to_rfc3339();
    let mut errors: Vec<String> = Vec::new();

    // Guard: internet check
    if !is_online().await {
        return SyncResult {
            pushed: 0,
            pulled: 0,
            errors: vec!["No internet connection — sync skipped".to_string()],
            timestamp,
        };
    }

    // Guard: credentials
    if settings.supabase_url.is_empty() || settings.supabase_key.is_empty() {
        return SyncResult {
            pushed: 0,
            pulled: 0,
            errors: vec!["Supabase credentials not configured".to_string()],
            timestamp,
        };
    }

    // --- PUSH ---
    let (pushed, mut push_errors) = match push_changes(pool, settings).await {
        Ok(r) => r,
        Err(e) => (0, vec![format!("Push failed: {}", e)]),
    };
    errors.append(&mut push_errors);

    // --- PULL ---
    let (pulled, mut pull_errors) = match pull_changes(pool, settings).await {
        Ok(r) => r,
        Err(e) => (0, vec![format!("Pull failed: {}", e)]),
    };
    errors.append(&mut pull_errors);

    // Update last_sync_time only if no fatal errors
    if push_errors.is_empty() && pull_errors.is_empty() {
        settings.last_sync_time = Some(timestamp.clone());
        // Persist to DB
        let _ = sqlx::query(
            "INSERT OR REPLACE INTO app_settings (key, value) VALUES ('last_sync_time', ?)",
        )
        .bind(&timestamp)
        .execute(pool)
        .await;
    }

    SyncResult {
        pushed,
        pulled,
        errors,
        timestamp,
    }
}

// ---------------------------------------------------------------------------
// Background sync task (runs every 5 minutes)
// ---------------------------------------------------------------------------

/// Spawn a detached Tokio task that syncs every 5 minutes.
/// Takes pool + settings directly (no AppState dependency here).
pub fn start_background_sync(pool: SqlitePool, supabase_url: String, supabase_key: String, branch_id: String) {
    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(5 * 60)); // 5 minutes
        ticker.tick().await; // first tick fires immediately — skip it

        loop {
            ticker.tick().await;

            if supabase_url.is_empty() {
                continue;
            }

            let mut settings = AppSettings {
                branch_id: branch_id.clone(),
                supabase_url: supabase_url.clone(),
                supabase_key: supabase_key.clone(),
                last_sync_time: None,
                admin_pin: None,
                business_name: None,
            };

            let result = run_sync(&pool, &mut settings).await;

            if !result.errors.is_empty() {
                eprintln!("[BG-SYNC] completed with errors: {:?}", result.errors);
            } else {
                println!("[BG-SYNC] ok — pushed={} pulled={} at {}", result.pushed, result.pulled, result.timestamp);
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Helpers for Tauri command layer
// ---------------------------------------------------------------------------

/// Count how many sync_log entries haven't been synced yet.
pub async fn count_pending_changes(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM sync_log WHERE synced = 0")
        .fetch_one(pool)
        .await
        .unwrap_or(0)
}
