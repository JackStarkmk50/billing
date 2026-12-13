use crate::db;
use crate::models::{Invoice, InvoiceFilter, InvoiceInput, InvoiceSummary, InvoiceWithItems, Payment};
use crate::pdf::{BranchData, InvoiceData, InvoiceItemData};
use crate::state::AppState;
use serde::Deserialize;
use sqlx::Row;
use std::path::Path;
use tauri::State;

#[derive(Debug, Deserialize)]
pub struct PaymentInput {
    pub amount: f64,
    pub payment_date: String,
    pub method: Option<String>,
    pub notes: Option<String>,
}

#[tauri::command]
pub async fn get_next_order_no(state: State<'_, AppState>) -> Result<i64, String> {
    let pool = state.pool.lock().await;
    db::invoice::get_next_order_no(&pool)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_invoice(
    state: State<'_, AppState>,
    data: InvoiceInput,
) -> Result<Invoice, String> {
    let pool = state.pool.lock().await;
    db::invoice::create_invoice(&pool, data)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_invoice(
    state: State<'_, AppState>,
    invoice_id: String,
    data: InvoiceInput,
) -> Result<Invoice, String> {
    let pool = state.pool.lock().await;
    db::invoice::update_invoice(&pool, invoice_id, data)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_invoice(
    state: State<'_, AppState>,
    invoice_id: String,
) -> Result<InvoiceWithItems, String> {
    let pool = state.pool.lock().await;
    db::invoice::get_invoice(&pool, invoice_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_invoices(
    state: State<'_, AppState>,
    filters: InvoiceFilter,
) -> Result<Vec<InvoiceSummary>, String> {
    let pool = state.pool.lock().await;
    db::invoice::list_invoices(&pool, filters)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_invoice(
    state: State<'_, AppState>,
    invoice_id: String,
) -> Result<bool, String> {
    let pool = state.pool.lock().await;
    db::invoice::delete_invoice(&pool, invoice_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_payment(
    state: State<'_, AppState>,
    invoice_id: String,
    data: PaymentInput,
) -> Result<Payment, String> {
    let pool = state.pool.lock().await;
    db::invoice::add_payment(
        &pool,
        invoice_id,
        data.amount,
        data.payment_date,
        data.method,
        data.notes,
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_payments(
    state: State<'_, AppState>,
    invoice_id: String,
) -> Result<Vec<Payment>, String> {
    let pool = state.pool.lock().await;
    db::invoice::get_payments_for_invoice(&pool, &invoice_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn generate_invoice_pdf(
    state: State<'_, AppState>,
    invoice_id: String,
) -> Result<String, String> {
    let pool = state.pool.lock().await;

    let inv = db::invoice::get_invoice(&pool, invoice_id)
        .await
        .map_err(|e| e.to_string())?;

    // Fetch branch details
    let branch_row = sqlx::query("SELECT name, address, phone FROM branches WHERE id = ?")
        .bind(&inv.branch_id)
        .fetch_optional(&*pool)
        .await
        .map_err(|e| e.to_string())?;

    let branch = match branch_row {
        Some(r) => BranchData {
            name: r.try_get::<String, _>("name").unwrap_or_default(),
            address: r
                .try_get::<Option<String>, _>("address")
                .unwrap_or(None)
                .unwrap_or_default(),
            phone: r.try_get::<Option<String>, _>("phone").unwrap_or(None),
        },
        None => BranchData {
            name: String::new(),
            address: String::new(),
            phone: None,
        },
    };

    // Build item list with design_no and thumbnail_path
    let mut pdf_items = Vec::with_capacity(inv.items.len());
    for item in inv.items {
        let mut design_no: Option<String> = None;
        let mut image_path: Option<String> = None;

        if let Some(ref did) = item.design_id {
            design_no = sqlx::query_scalar("SELECT design_no FROM designs WHERE id = ?")
                .bind(did)
                .fetch_optional(&*pool)
                .await
                .map_err(|e| e.to_string())?;

            let thumb: Option<String> = sqlx::query_scalar(
                "SELECT thumbnail_path FROM design_images
                 WHERE design_id = ?
                 ORDER BY is_primary DESC, sort_order ASC
                 LIMIT 1",
            )
            .bind(did)
            .fetch_optional(&*pool)
            .await
            .map_err(|e| e.to_string())?
            .flatten();

            image_path = thumb.filter(|p| Path::new(p).exists());
        }

        pdf_items.push(InvoiceItemData {
            description: item.description,
            design_no,
            hsn_code: item.hsn_code,
            quantity: item.quantity,
            unit: item.unit,
            rate: item.rate,
            amount: item.amount,
            image_path,
        });
    }

    let is_quotation = inv.doc_type == "quotation";
    let invoice_data = InvoiceData {
        order_form_no: inv.order_form_no,
        invoice_date: inv.invoice_date,
        customer_name: inv.customer_name,
        customer_address: inv.customer_address,
        customer_gstin: inv.customer_gstin,
        customer_cell: inv.customer_cell,
        items: pdf_items,
        subtotal: inv.subtotal,
        discount: inv.discount,
        transport: inv.transport,
        gst_type: inv.gst_type,
        gst_rate: inv.gst_rate,
        gst_amount: inv.gst_amount.unwrap_or(0.0),
        total: inv.total,
        advance: inv.advance,
        balance: inv.balance,
        branch,
        is_quotation,
    };

    let exports_dir = state.app_data_dir.join("exports");
    std::fs::create_dir_all(&exports_dir).map_err(|e| e.to_string())?;
    let prefix = if is_quotation { "quotation" } else { "invoice" };
    let output_path = exports_dir.join(format!("{}_{}.pdf", prefix, inv.order_form_no));
    let output_str = output_path.to_string_lossy().to_string();

    crate::pdf::generate_pdf(&invoice_data, &output_str).map_err(|e| e.to_string())?;

    Ok(output_str)
}

#[tauri::command]
pub fn open_file(path: String) -> Result<(), String> {
    let is_url = path.starts_with("https://") || path.starts_with("http://");
    if !is_url && !Path::new(&path).exists() {
        return Err(format!("File not found: {}", path));
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &path])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn upload_quotation(
    state: State<'_, AppState>,
    invoice_id: String,
    file_path: String,
) -> Result<String, String> {
    let src = Path::new(&file_path);
    if !src.exists() {
        return Err("Selected quotation file not found".to_string());
    }
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("pdf")
        .to_lowercase();
    let dir = state.app_data_dir.join("quotations");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let safe_id: String = invoice_id
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let dest_name = format!("quote_{}.{}", safe_id, ext);
    let dest = dir.join(&dest_name);
    std::fs::copy(src, &dest).map_err(|e| e.to_string())?;
    let dest_str = dest.to_string_lossy().to_string();

    let pool = state.pool.lock().await;
    db::invoice::set_quotation_path(&pool, &invoice_id, &dest_str)
        .await
        .map_err(|e| e.to_string())?;
    Ok(dest_str)
}

#[tauri::command]
pub async fn convert_quotation_to_invoice(
    state: State<'_, AppState>,
    invoice_id: String,
) -> Result<InvoiceWithItems, String> {
    let pool = state.pool.lock().await;
    db::invoice::convert_quotation_to_invoice(&pool, &invoice_id)
        .await
        .map_err(|e| e.to_string())
}
