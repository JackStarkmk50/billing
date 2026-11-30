use crate::db;
use crate::models::{CatalogueGroup, Design, DesignImage, DesignWithImages};
use crate::state::AppState;
use image::imageops::FilterType;
use tauri::State;
use uuid::Uuid;
use chrono::Utc;

#[derive(serde::Deserialize)]
pub struct CatalogueGroupInput {
    pub name: String,
    pub category: String,
    pub group_no: String,
}

#[derive(serde::Deserialize)]
pub struct UpdateGroupInput {
    pub name: String,
}

#[tauri::command]
pub async fn get_catalogue_groups(state: State<'_, AppState>) -> Result<Vec<CatalogueGroup>, String> {
    let pool = state.pool.lock().await;
    db::catalogue::get_catalogue_groups(&pool)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_catalogue_group(
    state: State<'_, AppState>,
    data: CatalogueGroupInput,
) -> Result<CatalogueGroup, String> {
    let pool = state.pool.lock().await;
    db::catalogue::create_catalogue_group(&pool, data.name, data.category, data.group_no)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_catalogue_group(
    state: State<'_, AppState>,
    group_id: String,
    data: UpdateGroupInput,
) -> Result<CatalogueGroup, String> {
    let pool = state.pool.lock().await;
    db::catalogue::update_catalogue_group(&pool, group_id, data.name)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_catalogue_group(
    state: State<'_, AppState>,
    group_id: String,
) -> Result<bool, String> {
    let pool = state.pool.lock().await;
    db::catalogue::delete_catalogue_group(&pool, group_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn search_designs(
    state: State<'_, AppState>,
    query: String,
    group_id: Option<String>,
) -> Result<Vec<DesignWithImages>, String> {
    let pool = state.pool.lock().await;
    db::catalogue::search_designs(&pool, query, group_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_design(
    state: State<'_, AppState>,
    design_id: String,
) -> Result<DesignWithImages, String> {
    let pool = state.pool.lock().await;
    db::catalogue::get_design(&pool, design_id)
        .await
        .map_err(|e| e.to_string())
}

#[derive(serde::Deserialize)]
pub struct CreateDesignInput {
    pub design_no: String,
    pub group_id: String,
    pub name: String,
    pub hsn_code: Option<String>,
    pub unit: String,
    pub rate: f64,
    pub description: Option<String>,
}

#[tauri::command]
pub async fn create_design(
    state: State<'_, AppState>,
    data: CreateDesignInput,
) -> Result<Design, String> {
    let pool = state.pool.lock().await;
    db::catalogue::create_design(
        &pool,
        data.design_no,
        data.group_id,
        data.name,
        data.hsn_code,
        data.unit,
        data.rate,
        data.description,
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_design(
    state: State<'_, AppState>,
    design_id: String,
    data: CreateDesignInput,
) -> Result<Design, String> {
    let pool = state.pool.lock().await;
    db::catalogue::update_design(
        &pool,
        design_id,
        data.design_no,
        data.group_id,
        data.name,
        data.hsn_code,
        data.unit,
        data.rate,
        data.description,
        1,
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_design(
    state: State<'_, AppState>,
    design_id: String,
) -> Result<bool, String> {
    let pool = state.pool.lock().await;
    db::catalogue::delete_design(&pool, design_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn upload_design_image(
    state: State<'_, AppState>,
    design_id: String,
    file_path: String,
) -> Result<DesignImage, String> {
    let images_dir = state.app_data_dir.join("images").join("designs").join(&design_id);
    std::fs::create_dir_all(&images_dir).map_err(|e| e.to_string())?;

    let image_id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    // Load source image
    let img = image::open(&file_path).map_err(|e| format!("Cannot open image: {}", e))?;

    // Save full size (max 1200px wide, quality compressed)
    let full_path = images_dir.join(format!("{}.jpg", image_id));
    let resized = if img.width() > 1200 {
        img.resize(1200, 1200, FilterType::Lanczos3)
    } else {
        img.clone()
    };
    resized
        .save_with_format(&full_path, image::ImageFormat::Jpeg)
        .map_err(|e| format!("Save full: {}", e))?;

    // Save thumbnail 200x200
    let thumb_path = images_dir.join(format!("{}_thumb.jpg", image_id));
    img.resize_to_fill(200, 200, FilterType::Lanczos3)
        .save_with_format(&thumb_path, image::ImageFormat::Jpeg)
        .map_err(|e| format!("Save thumb: {}", e))?;

    let full_str = full_path.to_string_lossy().to_string();
    let thumb_str = thumb_path.to_string_lossy().to_string();

    // Check if this is first image for this design → make primary
    let pool = state.pool.lock().await;
    let existing_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM design_images WHERE design_id = ?")
            .bind(&design_id)
            .fetch_one(&*pool)
            .await
            .map_err(|e| e.to_string())?;
    let is_primary: i64 = if existing_count == 0 { 1 } else { 0 };

    sqlx::query(
        "INSERT INTO design_images (id, design_id, file_path, thumbnail_path, is_primary, sort_order, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&image_id)
    .bind(&design_id)
    .bind(&full_str)
    .bind(&thumb_str)
    .bind(is_primary)
    .bind(existing_count)
    .bind(&now)
    .execute(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(DesignImage {
        id: image_id,
        design_id,
        file_path: full_str,
        thumbnail_path: Some(thumb_str),
        is_primary,
        sort_order: existing_count,
        created_at: now,
    })
}

#[tauri::command]
pub async fn delete_design_image(
    state: State<'_, AppState>,
    image_id: String,
) -> Result<bool, String> {
    let pool = state.pool.lock().await;
    // Get file paths before delete
    let row: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT file_path, thumbnail_path FROM design_images WHERE id = ?",
    )
    .bind(&image_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    if let Some((fp, tp)) = row {
        let _ = std::fs::remove_file(&fp);
        if let Some(t) = tp {
            let _ = std::fs::remove_file(&t);
        }
    }

    let res = sqlx::query("DELETE FROM design_images WHERE id = ?")
        .bind(&image_id)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(res.rows_affected() > 0)
}
