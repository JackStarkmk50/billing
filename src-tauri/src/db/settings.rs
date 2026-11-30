use anyhow::Result;
use chrono::Utc;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::models::{AppSettings, Branch};

async fn get_setting(pool: &SqlitePool, key: &str, default: &str) -> Result<String> {
    let val: Option<String> = sqlx::query_scalar("SELECT value FROM app_settings WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await?;
    Ok(val.unwrap_or_else(|| default.to_string()))
}

async fn set_setting(pool: &SqlitePool, key: &str, value: &str) -> Result<()> {
    sqlx::query("INSERT OR REPLACE INTO app_settings (key, value) VALUES (?, ?)")
        .bind(key)
        .bind(value)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn load_settings(pool: &SqlitePool) -> Result<AppSettings> {
    Ok(AppSettings {
        company_name: get_setting(pool, "company_name", "Salem Wallpapers").await?,
        company_address: get_setting(pool, "company_address", "51/1 Tamilsangam Rd, Salem 636007").await?,
        company_phone: get_setting(pool, "company_phone", "90900 39001").await?,
        company_gstin: get_setting(pool, "company_gstin", "33DEQPR8816F2Z6").await?,
        default_branch_id: get_setting(pool, "default_branch_id", "branch-ho").await?,
        supabase_url: get_setting(pool, "supabase_url", "").await?,
        supabase_key: get_setting(pool, "supabase_key", "").await?,
        sync_enabled: get_setting(pool, "sync_enabled", "false").await? == "true",
    })
}

pub async fn save_settings(pool: &SqlitePool, s: &AppSettings) -> Result<bool> {
    set_setting(pool, "company_name", &s.company_name).await?;
    set_setting(pool, "company_address", &s.company_address).await?;
    set_setting(pool, "company_phone", &s.company_phone).await?;
    set_setting(pool, "company_gstin", &s.company_gstin).await?;
    set_setting(pool, "default_branch_id", &s.default_branch_id).await?;
    set_setting(pool, "supabase_url", &s.supabase_url).await?;
    set_setting(pool, "supabase_key", &s.supabase_key).await?;
    set_setting(
        pool,
        "sync_enabled",
        if s.sync_enabled { "true" } else { "false" },
    )
    .await?;
    Ok(true)
}

pub async fn get_pin(pool: &SqlitePool) -> Result<String> {
    get_setting(pool, "pin", "").await
}

pub async fn set_pin(pool: &SqlitePool, new_pin: &str) -> Result<bool> {
    set_setting(pool, "pin", new_pin).await?;
    Ok(true)
}

pub async fn get_last_sync_time(pool: &SqlitePool) -> Result<Option<String>> {
    let val = get_setting(pool, "last_sync_time", "").await?;
    if val.is_empty() {
        Ok(None)
    } else {
        Ok(Some(val))
    }
}

pub async fn set_last_sync_time(pool: &SqlitePool, ts: &str) -> Result<()> {
    set_setting(pool, "last_sync_time", ts).await
}

// ─── Branches ──────────────────────────────────────────────────────────────

pub async fn get_branches(pool: &SqlitePool) -> Result<Vec<Branch>> {
    let rows = sqlx::query("SELECT id, name, address, phone, created_at FROM branches ORDER BY name")
        .fetch_all(pool)
        .await?;

    Ok(rows
        .into_iter()
        .map(|r| Branch {
            id: r.get("id"),
            name: r.get("name"),
            address: r.get("address"),
            phone: r.get("phone"),
            created_at: r.get("created_at"),
        })
        .collect())
}

pub async fn create_branch(
    pool: &SqlitePool,
    name: String,
    address: Option<String>,
    phone: Option<String>,
) -> Result<Branch> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    sqlx::query("INSERT INTO branches (id, name, address, phone, created_at) VALUES (?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(&name)
        .bind(&address)
        .bind(&phone)
        .bind(&now)
        .execute(pool)
        .await?;

    Ok(Branch {
        id,
        name,
        address,
        phone,
        created_at: now,
    })
}

pub async fn update_branch(
    pool: &SqlitePool,
    id: String,
    name: String,
    address: Option<String>,
    phone: Option<String>,
) -> Result<Branch> {
    sqlx::query("UPDATE branches SET name = ?, address = ?, phone = ? WHERE id = ?")
        .bind(&name)
        .bind(&address)
        .bind(&phone)
        .bind(&id)
        .execute(pool)
        .await?;

    let r = sqlx::query("SELECT id, name, address, phone, created_at FROM branches WHERE id = ?")
        .bind(&id)
        .fetch_one(pool)
        .await?;

    Ok(Branch {
        id: r.get("id"),
        name: r.get("name"),
        address: r.get("address"),
        phone: r.get("phone"),
        created_at: r.get("created_at"),
    })
}

pub async fn delete_branch(pool: &SqlitePool, id: String) -> Result<bool> {
    let res = sqlx::query("DELETE FROM branches WHERE id = ?")
        .bind(&id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}
