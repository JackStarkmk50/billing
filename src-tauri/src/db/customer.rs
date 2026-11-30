use anyhow::Result;
use chrono::Utc;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::models::Customer;

pub async fn search_customers(pool: &SqlitePool, query: String) -> Result<Vec<Customer>> {
    let pattern = format!("%{}%", query.trim());
    let rows = sqlx::query(
        "SELECT id, name, address, gstin, cell, created_at, updated_at
         FROM customers
         WHERE name LIKE ? OR cell LIKE ? OR gstin LIKE ?
         ORDER BY name ASC
         LIMIT 50",
    )
    .bind(&pattern)
    .bind(&pattern)
    .bind(&pattern)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| Customer {
            id: r.get("id"),
            name: r.get("name"),
            address: r.get("address"),
            gstin: r.get("gstin"),
            cell: r.get("cell"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        })
        .collect())
}

pub async fn get_customer(pool: &SqlitePool, id: &str) -> Result<Customer> {
    let r = sqlx::query(
        "SELECT id, name, address, gstin, cell, created_at, updated_at FROM customers WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(Customer {
        id: r.get("id"),
        name: r.get("name"),
        address: r.get("address"),
        gstin: r.get("gstin"),
        cell: r.get("cell"),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
    })
}

pub async fn upsert_customer(
    pool: &SqlitePool,
    name: String,
    address: Option<String>,
    gstin: Option<String>,
    cell: Option<String>,
) -> Result<Customer> {
    let now = Utc::now().to_rfc3339();

    // Check if customer with same cell (if non-empty) or exact name exists
    let existing_id: Option<String> = if let Some(ref c) = cell {
        if !c.trim().is_empty() {
            sqlx::query_scalar("SELECT id FROM customers WHERE cell = ? LIMIT 1")
                .bind(c.trim())
                .fetch_optional(pool)
                .await?
        } else {
            None
        }
    } else {
        None
    };

    if let Some(id) = existing_id {
        sqlx::query(
            "UPDATE customers SET name = ?, address = ?, gstin = ?, cell = ?, updated_at = ? WHERE id = ?",
        )
        .bind(&name)
        .bind(&address)
        .bind(&gstin)
        .bind(&cell)
        .bind(&now)
        .bind(&id)
        .execute(pool)
        .await?;
        get_customer(pool, &id).await
    } else {
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO customers (id, name, address, gstin, cell, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&name)
        .bind(&address)
        .bind(&gstin)
        .bind(&cell)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await?;

        Ok(Customer {
            id,
            name,
            address,
            gstin,
            cell,
            created_at: now.clone(),
            updated_at: now,
        })
    }
}
