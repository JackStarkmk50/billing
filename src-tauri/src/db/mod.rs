pub mod catalogue;
pub mod customer;
pub mod dashboard;
pub mod inventory;
pub mod invoice;
pub mod settings;

use anyhow::Result;
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

pub async fn init_pool(db_path: &str) -> Result<SqlitePool> {
    let url = format!("sqlite://{}?mode=rwc", db_path);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;
    Ok(pool)
}

pub async fn run_migrations(pool: &SqlitePool) -> Result<()> {
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

pub async fn seed_sample_images(pool: &SqlitePool, app_data_dir: &std::path::Path) -> Result<()> {
    let images_dir = app_data_dir.join("images");
    std::fs::create_dir_all(&images_dir)?;

    let samples: [(&str, &str, &str, &[u8]); 4] = [
        ("img-demo-wp-101", "des-wp-101", "sample_wp_101.jpg", include_bytes!("../../assets/sample_designs/wp_101.jpg")),
        ("img-demo-wp-102", "des-wp-102", "sample_wp_102.jpg", include_bytes!("../../assets/sample_designs/wp_102.jpg")),
        ("img-demo-fl-201", "des-fl-201", "sample_fl_201.jpg", include_bytes!("../../assets/sample_designs/fl_201.jpg")),
        ("img-demo-cb-301", "des-cb-301", "sample_cb_301.jpg", include_bytes!("../../assets/sample_designs/cb_301.jpg")),
    ];

    for (img_id, design_id, filename, bytes) in samples {
        let design_exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM designs WHERE id = ?")
            .bind(design_id)
            .fetch_one(pool)
            .await?;
        if design_exists == 0 {
            continue;
        }

        let existing_imgs: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM design_images WHERE design_id = ?")
            .bind(design_id)
            .fetch_one(pool)
            .await?;
        if existing_imgs > 0 {
            continue;
        }

        let dest = images_dir.join(filename);
        if !dest.exists() {
            std::fs::write(&dest, bytes)?;
        }
        let path_str = dest.to_string_lossy().to_string();

        sqlx::query(
            "INSERT OR IGNORE INTO design_images (id, design_id, file_path, thumbnail_path, is_primary, sort_order, created_at)
             VALUES (?, ?, ?, ?, 1, 0, datetime('now'))"
        )
        .bind(img_id)
        .bind(design_id)
        .bind(&path_str)
        .bind(&path_str)
        .execute(pool)
        .await?;
    }

    Ok(())
}
