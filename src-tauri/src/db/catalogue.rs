use anyhow::Result;
use chrono::Utc;
use sqlx::{sqlite::SqliteRow, Row, SqlitePool};
use uuid::Uuid;

use crate::models::{CatalogueGroup, Design, DesignImage, DesignWithImages};

fn row_to_design(r: &SqliteRow) -> Design {
    Design {
        id: r.get("id"),
        design_no: r.get("design_no"),
        group_id: r.get("group_id"),
        name: r.get("name"),
        hsn_code: r.get("hsn_code"),
        unit: r.get("unit"),
        rate: r.get("rate"),
        description: r.get("description"),
        is_active: r.get("is_active"),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
    }
}

// ─── Catalogue Groups ──────────────────────────────────────────────────────

pub async fn get_catalogue_groups(pool: &SqlitePool) -> Result<Vec<CatalogueGroup>> {
    let rows = sqlx::query(
        "SELECT id, group_no, name, category, created_at FROM catalogue_groups ORDER BY group_no",
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| CatalogueGroup {
            id: r.get("id"),
            group_no: r.get("group_no"),
            name: r.get("name"),
            category: r.get("category"),
            created_at: r.get("created_at"),
        })
        .collect())
}

pub async fn create_catalogue_group(
    pool: &SqlitePool,
    name: String,
    category: String,
    group_no: String,
) -> Result<CatalogueGroup> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO catalogue_groups (id, group_no, name, category, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&group_no)
    .bind(&name)
    .bind(&category)
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(CatalogueGroup {
        id,
        group_no,
        name,
        category,
        created_at: now,
    })
}

pub async fn update_catalogue_group(
    pool: &SqlitePool,
    id: String,
    name: String,
) -> Result<CatalogueGroup> {
    sqlx::query("UPDATE catalogue_groups SET name = ? WHERE id = ?")
        .bind(&name)
        .bind(&id)
        .execute(pool)
        .await?;

    let row = sqlx::query(
        "SELECT id, group_no, name, category, created_at FROM catalogue_groups WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(pool)
    .await?;

    Ok(CatalogueGroup {
        id: row.get("id"),
        group_no: row.get("group_no"),
        name: row.get("name"),
        category: row.get("category"),
        created_at: row.get("created_at"),
    })
}

pub async fn delete_catalogue_group(pool: &SqlitePool, id: String) -> Result<bool> {
    let result = sqlx::query("DELETE FROM catalogue_groups WHERE id = ?")
        .bind(&id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

// ─── Designs ───────────────────────────────────────────────────────────────

pub async fn search_designs(
    pool: &SqlitePool,
    query: String,
    group_id: Option<String>,
) -> Result<Vec<DesignWithImages>> {
    let pattern = format!("%{}%", query);

    let mut sql = String::from(
        "SELECT id, design_no, group_id, name, hsn_code, unit, rate, description, is_active, created_at, updated_at
         FROM designs
         WHERE (design_no LIKE ? OR name LIKE ?) AND is_active = 1",
    );
    if group_id.is_some() {
        sql.push_str(" AND group_id = ?");
    }
    sql.push_str(" ORDER BY design_no");

    let mut stmt = sqlx::query(&sql).bind(&pattern).bind(&pattern);
    if let Some(ref gid) = group_id {
        stmt = stmt.bind(gid);
    }

    let rows = stmt.fetch_all(pool).await?;

    let mut result = Vec::with_capacity(rows.len());
    for r in &rows {
        let design = row_to_design(r);
        let images = get_design_images(pool, &design.id).await?;
        result.push(DesignWithImages {
            id: design.id,
            design_no: design.design_no,
            group_id: design.group_id,
            name: design.name,
            hsn_code: design.hsn_code,
            unit: design.unit,
            rate: design.rate,
            description: design.description,
            is_active: design.is_active,
            created_at: design.created_at,
            updated_at: design.updated_at,
            images,
        });
    }
    Ok(result)
}

pub async fn get_design(pool: &SqlitePool, id: String) -> Result<DesignWithImages> {
    let r = sqlx::query(
        "SELECT id, design_no, group_id, name, hsn_code, unit, rate, description, is_active, created_at, updated_at
         FROM designs WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(pool)
    .await?;

    let design = row_to_design(&r);
    let images = get_design_images(pool, &design.id).await?;

    Ok(DesignWithImages {
        id: design.id,
        design_no: design.design_no,
        group_id: design.group_id,
        name: design.name,
        hsn_code: design.hsn_code,
        unit: design.unit,
        rate: design.rate,
        description: design.description,
        is_active: design.is_active,
        created_at: design.created_at,
        updated_at: design.updated_at,
        images,
    })
}

pub async fn create_design(
    pool: &SqlitePool,
    design_no: String,
    group_id: String,
    name: String,
    hsn_code: Option<String>,
    unit: String,
    rate: f64,
    description: Option<String>,
) -> Result<Design> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO designs (id, design_no, group_id, name, hsn_code, unit, rate, description, is_active, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 1, ?, ?)",
    )
    .bind(&id)
    .bind(&design_no)
    .bind(&group_id)
    .bind(&name)
    .bind(&hsn_code)
    .bind(&unit)
    .bind(rate)
    .bind(&description)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(Design {
        id,
        design_no,
        group_id,
        name,
        hsn_code,
        unit,
        rate,
        description,
        is_active: 1,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[allow(clippy::too_many_arguments)]
pub async fn update_design(
    pool: &SqlitePool,
    id: String,
    design_no: String,
    group_id: String,
    name: String,
    hsn_code: Option<String>,
    unit: String,
    rate: f64,
    description: Option<String>,
    is_active: i64,
) -> Result<Design> {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "UPDATE designs SET design_no = ?, group_id = ?, name = ?, hsn_code = ?, unit = ?, rate = ?, description = ?, is_active = ?, updated_at = ?
         WHERE id = ?",
    )
    .bind(&design_no)
    .bind(&group_id)
    .bind(&name)
    .bind(&hsn_code)
    .bind(&unit)
    .bind(rate)
    .bind(&description)
    .bind(is_active)
    .bind(&now)
    .bind(&id)
    .execute(pool)
    .await?;

    let r = sqlx::query(
        "SELECT id, design_no, group_id, name, hsn_code, unit, rate, description, is_active, created_at, updated_at
         FROM designs WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(pool)
    .await?;

    Ok(row_to_design(&r))
}

pub async fn delete_design(pool: &SqlitePool, id: String) -> Result<bool> {
    let now = Utc::now().to_rfc3339();
    let result = sqlx::query("UPDATE designs SET is_active = 0, updated_at = ? WHERE id = ?")
        .bind(&now)
        .bind(&id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

// ─── Design Images ─────────────────────────────────────────────────────────

pub async fn get_design_images(pool: &SqlitePool, design_id: &str) -> Result<Vec<DesignImage>> {
    let rows = sqlx::query(
        "SELECT id, design_id, file_path, thumbnail_path, is_primary, sort_order, created_at
         FROM design_images WHERE design_id = ? ORDER BY sort_order",
    )
    .bind(design_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| DesignImage {
            id: r.get("id"),
            design_id: r.get("design_id"),
            file_path: r.get("file_path"),
            thumbnail_path: r.get("thumbnail_path"),
            is_primary: r.get("is_primary"),
            sort_order: r.get("sort_order"),
            created_at: r.get("created_at"),
        })
        .collect())
}

pub async fn insert_design_image(
    pool: &SqlitePool,
    design_id: String,
    file_path: String,
    thumbnail_path: Option<String>,
    is_primary: i64,
    sort_order: i64,
) -> Result<DesignImage> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO design_images (id, design_id, file_path, thumbnail_path, is_primary, sort_order, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&design_id)
    .bind(&file_path)
    .bind(&thumbnail_path)
    .bind(is_primary)
    .bind(sort_order)
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(DesignImage {
        id,
        design_id,
        file_path,
        thumbnail_path,
        is_primary,
        sort_order,
        created_at: now,
    })
}

pub async fn delete_design_image(pool: &SqlitePool, image_id: String) -> Result<bool> {
    let result = sqlx::query("DELETE FROM design_images WHERE id = ?")
        .bind(&image_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn set_primary_image(pool: &SqlitePool, image_id: String) -> Result<bool> {
    let design_id: String =
        sqlx::query_scalar("SELECT design_id FROM design_images WHERE id = ?")
            .bind(&image_id)
            .fetch_one(pool)
            .await?;

    sqlx::query("UPDATE design_images SET is_primary = 0 WHERE design_id = ?")
        .bind(&design_id)
        .execute(pool)
        .await?;

    let result = sqlx::query("UPDATE design_images SET is_primary = 1 WHERE id = ?")
        .bind(&image_id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn get_design_image_path(pool: &SqlitePool, image_id: &str) -> Result<String> {
    let file_path: String =
        sqlx::query_scalar("SELECT file_path FROM design_images WHERE id = ?")
            .bind(image_id)
            .fetch_one(pool)
            .await?;
    Ok(file_path)
}
