# Cloud Sync Spec — WallBill

## Role
Rust developer. Build offline-first cloud sync using Supabase as backend.

## Strategy: Offline-First with Eventual Consistency
- App works 100% offline with SQLite
- When internet available → sync to Supabase
- Multi-branch: HO + BO share same Supabase project
- Conflict resolution: **last-write-wins** (simple, good enough for small business)

---

## Supabase Setup

### Tables (mirror SQLite schema exactly)
All tables from BACKEND_SPEC.md `CREATE TABLE` statements must be created in Supabase Postgres.

Additional column on every table:
```sql
branch_id TEXT NOT NULL,          -- which branch owns this record
updated_at TIMESTAMPTZ NOT NULL,  -- for conflict resolution
```

### Supabase Auth
- NOT using Supabase Auth (overkill for this app)
- Use **anon key** with Row Level Security (RLS) disabled (internal business app)
- API key stored in app settings

---

## Sync Algorithm

### Sync Log Table (local SQLite)
Already defined in BACKEND_SPEC.md:
```sql
CREATE TABLE sync_log (
  id TEXT PRIMARY KEY,
  table_name TEXT NOT NULL,
  record_id TEXT NOT NULL,
  operation TEXT NOT NULL,   -- "insert" | "update" | "delete"
  synced INTEGER DEFAULT 0,
  created_at TEXT NOT NULL
);
```

Every time a record is inserted/updated/deleted locally, add entry to `sync_log`.

### Push (Local → Cloud)
```rust
async fn push_changes(pool: &SqlitePool, settings: &AppSettings) -> Result<(), anyhow::Error> {
    // 1. Get all unsynced entries from sync_log
    // 2. For each entry:
    //    a. Fetch full record from local SQLite
    //    b. POST to Supabase REST API (upsert)
    //    c. Mark sync_log entry as synced=1
    // 3. Done
}
```

### Pull (Cloud → Local)
```rust
async fn pull_changes(pool: &SqlitePool, settings: &AppSettings, branch_id: &str) -> Result<(), anyhow::Error> {
    // 1. Get last_sync_time from app settings
    // 2. Query Supabase: GET all records updated_at > last_sync_time AND branch_id != this_branch
    // 3. For each record: upsert into local SQLite
    // 4. Update last_sync_time = now()
}
```

### Sync Trigger
- On app startup: auto-sync if internet available
- Background: sync every 5 minutes (Tauri timer)
- Manual: [Sync Now] button in Settings

---

## Supabase REST API calls

Base URL: `{SUPABASE_URL}/rest/v1/{table}`
Headers:
```
apikey: {SUPABASE_ANON_KEY}
Authorization: Bearer {SUPABASE_ANON_KEY}
Content-Type: application/json
Prefer: resolution=merge-duplicates  // for upserts
```

### Upsert record:
```
POST /rest/v1/{table}
Body: JSON of full record
Prefer: resolution=merge-duplicates
```

### Pull changes:
```
GET /rest/v1/{table}?updated_at=gt.{last_sync_time}&branch_id=neq.{my_branch_id}
```

---

## Image Sync
Images are LOCAL FILES — do NOT sync images to cloud (too large).
Only sync DB records (paths will differ per branch — that's OK, design images are managed per-branch).

Exception: If inter-branch transfer happens, new branch must add images manually or admin exports/imports design catalogue.

---

## Internet Check
```rust
async fn is_online() -> bool {
    reqwest::get("https://www.google.com")
        .await
        .map(|_| true)
        .unwrap_or(false)
}
```

---

## Tauri Commands for Sync

```rust
#[tauri::command]
async fn sync_now(state: tauri::State<'_, AppState>) -> Result<SyncResult, String>

#[tauri::command]
async fn get_sync_status(state: tauri::State<'_, AppState>) -> Result<SyncStatus, String>
// Returns: { last_sync: Option<String>, pending_changes: i64, is_online: bool }

#[tauri::command]
async fn test_cloud_connection(url: String, key: String) -> Result<bool, String>
```

---

## Conflict Resolution Rules
1. `updated_at` timestamp decides winner — later timestamp wins
2. For inventory: use **summation** not last-write (stock from HO + BO = total, don't overwrite)
3. For invoices/customers: last-write-wins (branch that last edited keeps it)

---

## Inter-Branch Transfer Flow
1. Admin at HO: Inventory → Transfer → Design, Qty, HO→BO
2. App creates `inventory_movement` record (type="transfer")
3. Deducts from HO stock, marks pending for BO
4. On next sync: BO branch downloads movement record
5. BO app sees pending transfer → auto-applies to BO stock
6. Marks transfer as completed, syncs back

Transfer states: `pending` | `in_transit` | `completed`

---

## Output Expected
- `src-tauri/src/sync/mod.rs` — full sync implementation
- `src-tauri/src/sync/supabase.rs` — HTTP client for Supabase REST
- Background sync task setup in `main.rs`
- All Tauri commands registered
