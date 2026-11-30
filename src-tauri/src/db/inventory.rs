use anyhow::{anyhow, Result};
use chrono::Utc;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::models::{InventoryItem, InventoryMovement};

pub async fn get_inventory(
    pool: &SqlitePool,
    branch_id: Option<String>,
    query: Option<String>,
    group_id: Option<String>,
) -> Result<Vec<InventoryItem>> {
    let q = query.unwrap_or_default();
    let pattern = format!("%{}%", q.trim());

    let mut sql = String::from(
        "SELECT i.id, i.design_id, i.branch_id, i.quantity, i.unit, i.updated_at,
                d.design_no, d.name AS design_name
         FROM inventory i
         JOIN designs d ON d.id = i.design_id
         WHERE d.is_active = 1
           AND (d.design_no LIKE ? OR d.name LIKE ?)",
    );

    if branch_id.as_deref().map(|s| !s.is_empty()).unwrap_or(false) {
        sql.push_str(" AND i.branch_id = ?");
    }
    if group_id.as_deref().map(|s| !s.is_empty()).unwrap_or(false) {
        sql.push_str(" AND d.group_id = ?");
    }
    sql.push_str(" ORDER BY d.design_no ASC, i.branch_id ASC");

    let mut stmt = sqlx::query(&sql).bind(&pattern).bind(&pattern);
    if let Some(ref bid) = branch_id {
        if !bid.is_empty() {
            stmt = stmt.bind(bid);
        }
    }
    if let Some(ref gid) = group_id {
        if !gid.is_empty() {
            stmt = stmt.bind(gid);
        }
    }

    let rows = stmt.fetch_all(pool).await?;
    Ok(rows
        .into_iter()
        .map(|r| InventoryItem {
            id: r.get("id"),
            design_id: r.get("design_id"),
            branch_id: r.get("branch_id"),
            quantity: r.get("quantity"),
            unit: r.get("unit"),
            updated_at: r.get("updated_at"),
            design_no: r.get("design_no"),
            design_name: r.get("design_name"),
        })
        .collect())
}

pub async fn add_stock(
    pool: &SqlitePool,
    design_id: String,
    branch_id: String,
    quantity: f64,
    movement_type: &str,
    reference_id: Option<String>,
    notes: Option<String>,
) -> Result<InventoryItem> {
    let now = Utc::now().to_rfc3339();

    let unit: String = sqlx::query_scalar("SELECT unit FROM designs WHERE id = ?")
        .bind(&design_id)
        .fetch_optional(pool)
        .await?
        .unwrap_or_else(|| "sqft".to_string());

    let existing: Option<String> = sqlx::query_scalar(
        "SELECT id FROM inventory WHERE design_id = ? AND branch_id = ?",
    )
    .bind(&design_id)
    .bind(&branch_id)
    .fetch_optional(pool)
    .await?;

    let inv_id = if let Some(id) = existing {
        sqlx::query(
            "UPDATE inventory SET quantity = quantity + ?, updated_at = ? WHERE id = ?",
        )
        .bind(quantity)
        .bind(&now)
        .bind(&id)
        .execute(pool)
        .await?;
        id
    } else {
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO inventory (id, design_id, branch_id, quantity, unit, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&design_id)
        .bind(&branch_id)
        .bind(quantity)
        .bind(&unit)
        .bind(&now)
        .execute(pool)
        .await?;
        id
    };

    let mov_id = Uuid::new_v4().to_string();
    let (from_b, to_b) = if quantity >= 0.0 {
        (None, Some(branch_id.as_str()))
    } else {
        (Some(branch_id.as_str()), None)
    };

    sqlx::query(
        "INSERT INTO inventory_movements (id, design_id, from_branch_id, to_branch_id, quantity, movement_type, reference_id, notes, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&mov_id)
    .bind(&design_id)
    .bind(from_b)
    .bind(to_b)
    .bind(quantity.abs())
    .bind(movement_type)
    .bind(&reference_id)
    .bind(&notes)
    .bind(&now)
    .execute(pool)
    .await?;

    // Record in sync_log
    log_sync(pool, "inventory", &inv_id, "update", &now).await?;
    log_sync(pool, "inventory_movements", &mov_id, "insert", &now).await?;

    let r = sqlx::query(
        "SELECT i.id, i.design_id, i.branch_id, i.quantity, i.unit, i.updated_at,
                d.design_no, d.name AS design_name
         FROM inventory i
         JOIN designs d ON d.id = i.design_id
         WHERE i.id = ?",
    )
    .bind(&inv_id)
    .fetch_one(pool)
    .await?;

    Ok(InventoryItem {
        id: r.get("id"),
        design_id: r.get("design_id"),
        branch_id: r.get("branch_id"),
        quantity: r.get("quantity"),
        unit: r.get("unit"),
        updated_at: r.get("updated_at"),
        design_no: r.get("design_no"),
        design_name: r.get("design_name"),
    })
}

pub async fn transfer_stock(
    pool: &SqlitePool,
    design_id: String,
    from_branch_id: String,
    to_branch_id: String,
    quantity: f64,
) -> Result<bool> {
    if from_branch_id == to_branch_id {
        return Err(anyhow!("Source and destination branches must be different"));
    }
    if quantity <= 0.0 {
        return Err(anyhow!("Transfer quantity must be positive"));
    }

    let current: f64 = sqlx::query_scalar(
        "SELECT quantity FROM inventory WHERE design_id = ? AND branch_id = ?",
    )
    .bind(&design_id)
    .bind(&from_branch_id)
    .fetch_optional(pool)
    .await?
    .unwrap_or(0.0);

    if current < quantity {
        return Err(anyhow!(
            "Insufficient stock in source branch (available: {})",
            current
        ));
    }

    let now = Utc::now().to_rfc3339();
    let unit: String = sqlx::query_scalar("SELECT unit FROM designs WHERE id = ?")
        .bind(&design_id)
        .fetch_optional(pool)
        .await?
        .unwrap_or_else(|| "sqft".to_string());

    // Deduct from source
    sqlx::query(
        "UPDATE inventory SET quantity = quantity - ?, updated_at = ? WHERE design_id = ? AND branch_id = ?",
    )
    .bind(quantity)
    .bind(&now)
    .bind(&design_id)
    .bind(&from_branch_id)
    .execute(pool)
    .await?;

    // Add to destination
    let dest_id: Option<String> = sqlx::query_scalar(
        "SELECT id FROM inventory WHERE design_id = ? AND branch_id = ?",
    )
    .bind(&design_id)
    .bind(&to_branch_id)
    .fetch_optional(pool)
    .await?;

    if let Some(id) = dest_id {
        sqlx::query("UPDATE inventory SET quantity = quantity + ?, updated_at = ? WHERE id = ?")
            .bind(quantity)
            .bind(&now)
            .bind(&id)
            .execute(pool)
            .await?;
    } else {
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO inventory (id, design_id, branch_id, quantity, unit, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&design_id)
        .bind(&to_branch_id)
        .bind(quantity)
        .bind(&unit)
        .bind(&now)
        .execute(pool)
        .await?;
    }

    // Log movement
    let mov_id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO inventory_movements (id, design_id, from_branch_id, to_branch_id, quantity, movement_type, reference_id, notes, created_at)
         VALUES (?, ?, ?, ?, ?, 'transfer', NULL, 'Inter-branch transfer', ?)",
    )
    .bind(&mov_id)
    .bind(&design_id)
    .bind(&from_branch_id)
    .bind(&to_branch_id)
    .bind(quantity)
    .bind(&now)
    .execute(pool)
    .await?;

    log_sync(pool, "inventory_movements", &mov_id, "insert", &now).await?;
    Ok(true)
}

pub async fn get_inventory_movements(
    pool: &SqlitePool,
    design_id: String,
    limit: i64,
) -> Result<Vec<InventoryMovement>> {
    let rows = sqlx::query(
        "SELECT id, design_id, from_branch_id, to_branch_id, quantity, movement_type, reference_id, notes, created_at
         FROM inventory_movements
         WHERE design_id = ?
         ORDER BY created_at DESC
         LIMIT ?",
    )
    .bind(&design_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| InventoryMovement {
            id: r.get("id"),
            design_id: r.get("design_id"),
            from_branch_id: r.get("from_branch_id"),
            to_branch_id: r.get("to_branch_id"),
            quantity: r.get("quantity"),
            movement_type: r.get("movement_type"),
            reference_id: r.get("reference_id"),
            notes: r.get("notes"),
            created_at: r.get("created_at"),
        })
        .collect())
}

async fn log_sync(
    pool: &SqlitePool,
    table_name: &str,
    record_id: &str,
    operation: &str,
    now: &str,
) -> Result<()> {
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO sync_log (id, table_name, record_id, operation, synced, created_at)
         VALUES (?, ?, ?, ?, 0, ?)",
    )
    .bind(&id)
    .bind(table_name)
    .bind(record_id)
    .bind(operation)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}
