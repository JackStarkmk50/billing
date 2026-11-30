// src-tauri/src/sync/supabase.rs
// Supabase REST API HTTP client for WallBill cloud sync.
// Uses reqwest with anon-key auth. No Supabase Auth SDK needed.

use anyhow::{anyhow, Result};
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;

// ---------------------------------------------------------------------------
// Client wrapper
// ---------------------------------------------------------------------------

/// Thin wrapper around reqwest::Client that holds Supabase credentials and
/// constructs the correct headers for every request.
#[derive(Clone, Debug)]
pub struct SupabaseClient {
    http: Client,
    pub base_url: String, // e.g. "https://xxxx.supabase.co"
    pub anon_key: String,
}

impl SupabaseClient {
    /// Create a new client. Panics only if TLS init fails (virtually never).
    pub fn new(base_url: impl Into<String>, anon_key: impl Into<String>) -> Self {
        let http = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to build reqwest client");

        Self {
            http,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            anon_key: anon_key.into(),
        }
    }

    // -----------------------------------------------------------------------
    // Core REST helpers
    // -----------------------------------------------------------------------

    /// `POST /rest/v1/{table}` with `Prefer: resolution=merge-duplicates` —
    /// creates or updates (upsert) a single JSON record.
    pub async fn upsert(&self, table: &str, record: &Value) -> Result<()> {
        let url = format!("{}/rest/v1/{}", self.base_url, table);

        let resp = self
            .http
            .post(&url)
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", self.anon_key))
            .header("Content-Type", "application/json")
            .header("Prefer", "resolution=merge-duplicates")
            .json(record)
            .send()
            .await
            .map_err(|e| anyhow!("upsert network error on {}: {}", table, e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(anyhow!(
                "upsert failed on {} — HTTP {}: {}",
                table,
                status,
                body
            ));
        }

        Ok(())
    }

    /// `POST /rest/v1/{table}` with an array body — batch upsert.
    pub async fn upsert_batch(&self, table: &str, records: &[Value]) -> Result<()> {
        if records.is_empty() {
            return Ok(());
        }

        let url = format!("{}/rest/v1/{}", self.base_url, table);

        let resp = self
            .http
            .post(&url)
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", self.anon_key))
            .header("Content-Type", "application/json")
            .header("Prefer", "resolution=merge-duplicates")
            .json(records)
            .send()
            .await
            .map_err(|e| anyhow!("batch upsert network error on {}: {}", table, e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(anyhow!(
                "batch upsert failed on {} — HTTP {}: {}",
                table,
                status,
                body
            ));
        }

        Ok(())
    }

    /// `GET /rest/v1/{table}?updated_at=gt.{since}&branch_id=neq.{my_branch}`
    /// Returns all records from other branches updated after `since`.
    pub async fn pull_since(
        &self,
        table: &str,
        since: &str,
        my_branch_id: &str,
    ) -> Result<Vec<Value>> {
        let url = format!("{}/rest/v1/{}", self.base_url, table);

        let resp = self
            .http
            .get(&url)
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", self.anon_key))
            .header("Accept", "application/json")
            // PostgREST filter syntax
            .query(&[
                ("updated_at", format!("gt.{}", since)),
                ("branch_id", format!("neq.{}", my_branch_id)),
            ])
            .send()
            .await
            .map_err(|e| anyhow!("pull network error on {}: {}", table, e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(anyhow!(
                "pull failed on {} — HTTP {}: {}",
                table,
                status,
                body
            ));
        }

        let records: Vec<Value> = resp
            .json()
            .await
            .map_err(|e| anyhow!("pull JSON decode error on {}: {}", table, e))?;

        Ok(records)
    }

    /// `GET /rest/v1/{table}?id=eq.{id}` — fetch a single record by PK.
    pub async fn fetch_by_id(&self, table: &str, id: &str) -> Result<Option<Value>> {
        let url = format!("{}/rest/v1/{}", self.base_url, table);

        let resp = self
            .http
            .get(&url)
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", self.anon_key))
            .header("Accept", "application/json")
            .query(&[("id", format!("eq.{}", id))])
            .send()
            .await
            .map_err(|e| anyhow!("fetch_by_id network error: {}", e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(anyhow!("fetch_by_id failed — HTTP {}: {}", status, body));
        }

        let mut records: Vec<Value> = resp.json().await?;
        Ok(records.pop())
    }

    /// `DELETE /rest/v1/{table}?id=eq.{id}` — soft-deletes via REST.
    /// WallBill uses logical deletes tracked in sync_log; this sends the
    /// instruction to Supabase.
    pub async fn delete_by_id(&self, table: &str, id: &str) -> Result<()> {
        let url = format!("{}/rest/v1/{}", self.base_url, table);

        let resp = self
            .http
            .delete(&url)
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", self.anon_key))
            .query(&[("id", format!("eq.{}", id))])
            .send()
            .await
            .map_err(|e| anyhow!("delete network error: {}", e))?;

        // 404 is fine — record may never have been pushed
        if resp.status() != StatusCode::NOT_FOUND && !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(anyhow!(
                "delete failed on {} id={} — HTTP {}: {}",
                table,
                id,
                status,
                body
            ));
        }

        Ok(())
    }

    // -----------------------------------------------------------------------
    // Connectivity probe
    // -----------------------------------------------------------------------

    /// Quick health-check: `GET /rest/v1/` — Supabase always returns 200 there.
    pub async fn ping(&self) -> Result<bool> {
        let url = format!("{}/rest/v1/", self.base_url);
        let resp = self
            .http
            .get(&url)
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", self.anon_key))
            .send()
            .await
            .map_err(|_| anyhow!("ping failed"))?;

        Ok(resp.status().is_success())
    }
}

// ---------------------------------------------------------------------------
// Internet connectivity check (spec requirement)
// ---------------------------------------------------------------------------

/// Returns true when a public internet endpoint is reachable.
/// Uses a HEAD request to minimise data transfer.
pub async fn is_online() -> bool {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .unwrap_or_default();

    client
        .head("https://www.google.com")
        .send()
        .await
        .map(|r| r.status().is_success() || r.status().as_u16() < 500)
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Sync-log entry (mirrors local SQLite row)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct SyncLogEntry {
    pub id: String,
    pub table_name: String,
    pub record_id: String,
    pub operation: String, // "insert" | "update" | "delete"
    pub synced: i64,
    pub created_at: String,
}
