use axum::{
    extract::{Path as AxumPath, State},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::Arc,
};
use tower_http::{cors::CorsLayer, services::ServeDir};
use wallbill_lib::{
    db,
    models::{AppSettings, InvoiceFilter, InvoiceInput},
    pdf::{BranchData, InvoiceData, InvoiceItemData},
    state::AppState,
};

#[derive(Deserialize)]
struct PinVerifyReq {
    pin: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetPinReq {
    current_pin: String,
    new_pin: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BranchReq {
    branch_id: String,
}

#[derive(Deserialize)]
struct GroupInput {
    name: String,
    category: String,
    group_no: String,
}

#[derive(Deserialize)]
struct UpdateGroupInput {
    name: String,
}

#[derive(Deserialize)]
struct DesignInput {
    design_no: String,
    group_id: String,
    name: String,
    hsn_code: Option<String>,
    unit: String,
    rate: f64,
    description: Option<String>,
}

#[derive(Deserialize)]
struct CustomerInput {
    name: String,
    address: Option<String>,
    gstin: Option<String>,
    cell: Option<String>,
}

#[derive(Deserialize)]
struct PaymentInput {
    amount: f64,
    payment_date: String,
    method: Option<String>,
    notes: Option<String>,
}

#[derive(Deserialize)]
struct BranchInput {
    name: String,
    address: Option<String>,
    phone: Option<String>,
}

fn err_resp(e: impl std::fmt::Display) -> (StatusCode, String) {
    (StatusCode::BAD_REQUEST, e.to_string())
}

fn ok_json<T: serde::Serialize>(v: T) -> Result<Json<Value>, (StatusCode, String)> {
    serde_json::to_value(v).map(Json).map_err(err_resp)
}

async fn handle_api(
    State(state): State<Arc<AppState>>,
    AxumPath(cmd): AxumPath<String>,
    body: Option<Json<Value>>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let args = body.map(|b| b.0).unwrap_or_else(|| json!({}));
    let pool = state.pool.lock().await;

    match cmd.as_str() {
        // ── Settings & Auth ───────────────────────────────────────────
        "get_settings" => ok_json(db::settings::load_settings(&pool).await.map_err(err_resp)?),
        "save_settings" => {
            let data: AppSettings =
                serde_json::from_value(args["data"].clone()).map_err(err_resp)?;
            ok_json(
                db::settings::save_settings(&pool, &data)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "verify_pin" => {
            let req: PinVerifyReq = serde_json::from_value(args).map_err(err_resp)?;
            let stored = db::settings::get_pin(&pool).await.map_err(err_resp)?;
            ok_json(stored.is_empty() || stored == req.pin)
        }
        "set_pin" => {
            let req: SetPinReq = serde_json::from_value(args).map_err(err_resp)?;
            let stored = db::settings::get_pin(&pool).await.map_err(err_resp)?;
            if !stored.is_empty() && stored != req.current_pin {
                return Err(err_resp("Current PIN is incorrect"));
            }
            ok_json(
                db::settings::set_pin(&pool, &req.new_pin)
                    .await
                    .map_err(err_resp)?,
            )
        }

        // ── Dashboard ─────────────────────────────────────────────────
        "get_dashboard_stats" => {
            let branch_id = args["branchId"].as_str().map(|s| s.to_string());
            ok_json(
                db::dashboard::get_dashboard_stats(&pool, branch_id)
                    .await
                    .map_err(err_resp)?,
            )
        }

        // ── Catalogue ─────────────────────────────────────────────────
        "get_catalogue_groups" => ok_json(
            db::catalogue::get_catalogue_groups(&pool)
                .await
                .map_err(err_resp)?,
        ),
        "create_catalogue_group" => {
            let data: GroupInput =
                serde_json::from_value(args["data"].clone()).map_err(err_resp)?;
            ok_json(
                db::catalogue::create_catalogue_group(&pool, data.group_no, data.name, data.category)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "update_catalogue_group" => {
            let group_id = args["groupId"].as_str().unwrap_or_default().to_string();
            let data: UpdateGroupInput =
                serde_json::from_value(args["data"].clone()).map_err(err_resp)?;
            ok_json(
                db::catalogue::update_catalogue_group(&pool, group_id, data.name)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "delete_catalogue_group" => {
            let group_id = args["groupId"].as_str().unwrap_or_default().to_string();
            ok_json(
                db::catalogue::delete_catalogue_group(&pool, group_id)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "search_designs" => {
            let query = args["query"].as_str().unwrap_or_default().to_string();
            let group_id = args["groupId"].as_str().map(|s| s.to_string());
            ok_json(
                db::catalogue::search_designs(&pool, query, group_id)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "get_design" => {
            let design_id = args["designId"].as_str().unwrap_or_default().to_string();
            ok_json(
                db::catalogue::get_design(&pool, design_id)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "create_design" => {
            let data: DesignInput =
                serde_json::from_value(args["data"].clone()).map_err(err_resp)?;
            ok_json(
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
                .map_err(err_resp)?,
            )
        }
        "update_design" => {
            let design_id = args["designId"].as_str().unwrap_or_default().to_string();
            let data: DesignInput =
                serde_json::from_value(args["data"].clone()).map_err(err_resp)?;
            ok_json(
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
                .map_err(err_resp)?,
            )
        }
        "delete_design" => {
            let design_id = args["designId"].as_str().unwrap_or_default().to_string();
            ok_json(
                db::catalogue::delete_design(&pool, design_id)
                    .await
                    .map_err(err_resp)?,
            )
        }

        // ── Invoices & Payments & PDF ─────────────────────────────────
        "get_next_order_no" => ok_json(
            db::invoice::get_next_order_no(&pool)
                .await
                .map_err(err_resp)?,
        ),
        "create_invoice" => {
            let data: InvoiceInput =
                serde_json::from_value(args["data"].clone()).map_err(err_resp)?;
            let inv = db::invoice::create_invoice(&pool, data)
                .await
                .map_err(err_resp)?;
            ok_json(
                db::invoice::get_invoice(&pool, inv.id)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "update_invoice" => {
            let invoice_id = args["invoiceId"].as_str().unwrap_or_default().to_string();
            let data: InvoiceInput =
                serde_json::from_value(args["data"].clone()).map_err(err_resp)?;
            db::invoice::update_invoice(&pool, invoice_id.clone(), data)
                .await
                .map_err(err_resp)?;
            ok_json(
                db::invoice::get_invoice(&pool, invoice_id)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "get_invoice" => {
            let invoice_id = args["invoiceId"].as_str().unwrap_or_default().to_string();
            ok_json(
                db::invoice::get_invoice(&pool, invoice_id)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "list_invoices" => {
            let filters: InvoiceFilter =
                serde_json::from_value(args["filters"].clone()).unwrap_or_else(|_| InvoiceFilter {
                    branch_id: None,
                    status: None,
                    date_from: None,
                    date_to: None,
                    customer_id: None,
                    doc_type: None,
                });
            ok_json(
                db::invoice::list_invoices(&pool, filters)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "delete_invoice" => {
            let invoice_id = args["invoiceId"].as_str().unwrap_or_default().to_string();
            ok_json(
                db::invoice::delete_invoice(&pool, invoice_id)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "add_payment" => {
            let invoice_id = args["invoiceId"].as_str().unwrap_or_default().to_string();
            let data: PaymentInput =
                serde_json::from_value(args["data"].clone()).map_err(err_resp)?;
            ok_json(
                db::invoice::add_payment(
                    &pool,
                    invoice_id,
                    data.amount,
                    data.payment_date,
                    data.method,
                    data.notes,
                )
                .await
                .map_err(err_resp)?,
            )
        }
        "get_payments" => {
            let invoice_id = args["invoiceId"].as_str().unwrap_or_default().to_string();
            ok_json(
                db::invoice::get_payments_for_invoice(&pool, &invoice_id)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "generate_invoice_pdf" => {
            let invoice_id = args["invoiceId"].as_str().unwrap_or_default().to_string();
            let inv = db::invoice::get_invoice(&pool, invoice_id)
                .await
                .map_err(err_resp)?;
            let branch_row = sqlx::query("SELECT name, address, phone FROM branches WHERE id = ?")
                .bind(&inv.branch_id)
                .fetch_optional(&*pool)
                .await
                .map_err(err_resp)?;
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

            let mut pdf_items = Vec::with_capacity(inv.items.len());
            for item in inv.items {
                let mut design_no: Option<String> = None;
                let mut image_path: Option<String> = None;
                if let Some(ref did) = item.design_id {
                    design_no = sqlx::query_scalar("SELECT design_no FROM designs WHERE id = ?")
                        .bind(did)
                        .fetch_optional(&*pool)
                        .await
                        .map_err(err_resp)?;
                    let thumb: Option<String> = sqlx::query_scalar(
                        "SELECT thumbnail_path FROM design_images WHERE design_id = ? ORDER BY is_primary DESC, sort_order ASC LIMIT 1",
                    )
                    .bind(did)
                    .fetch_optional(&*pool)
                    .await
                    .map_err(err_resp)?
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
            std::fs::create_dir_all(&exports_dir).map_err(err_resp)?;
            let prefix = if is_quotation { "quotation" } else { "invoice" };
            let file_name = format!("{}_{}.pdf", prefix, inv.order_form_no);
            let output_path = exports_dir.join(&file_name);
            let output_str = output_path.to_string_lossy().to_string();

            wallbill_lib::pdf::generate_pdf(&invoice_data, &output_str).map_err(err_resp)?;
            ok_json(format!("/api/pdf/{}", file_name))
        }

        // ── Customers ─────────────────────────────────────────────────
        "search_customers" => {
            let query = args["query"].as_str().unwrap_or_default().to_string();
            ok_json(
                db::customer::search_customers(&pool, query)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "get_customer" => {
            let id = args["customerId"].as_str().unwrap_or_default();
            ok_json(
                db::customer::get_customer(&pool, id)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "create_customer" => {
            let data: CustomerInput =
                serde_json::from_value(args["data"].clone()).map_err(err_resp)?;
            ok_json(
                db::customer::upsert_customer(
                    &pool,
                    data.name,
                    data.address,
                    data.gstin,
                    data.cell,
                )
                .await
                .map_err(err_resp)?,
            )
        }

        // ── Inventory ─────────────────────────────────────────────────
        "get_inventory" => {
            let branch_id = args["branchId"].as_str().map(|s| s.to_string());
            let query = args["query"].as_str().map(|s| s.to_string());
            let group_id = args["groupId"].as_str().map(|s| s.to_string());
            ok_json(
                db::inventory::get_inventory(&pool, branch_id, query, group_id)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "add_stock" => {
            let design_id = args["designId"].as_str().unwrap_or_default().to_string();
            let branch_id = args["branchId"].as_str().unwrap_or_default().to_string();
            let quantity = args["quantity"].as_f64().unwrap_or(0.0);
            let note = args["note"]
                .as_str()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let movement_type = if quantity >= 0.0 { "in" } else { "adjustment" };
            ok_json(
                db::inventory::add_stock(
                    &pool,
                    design_id,
                    branch_id,
                    quantity,
                    movement_type,
                    None,
                    note,
                )
                .await
                .map_err(err_resp)?,
            )
        }
        "transfer_stock" => {
            let design_id = args["designId"].as_str().unwrap_or_default().to_string();
            let from_branch = args["fromBranchId"].as_str().unwrap_or_default().to_string();
            let to_branch = args["toBranchId"].as_str().unwrap_or_default().to_string();
            let quantity = args["quantity"].as_f64().unwrap_or(0.0);
            ok_json(
                db::inventory::transfer_stock(&pool, design_id, from_branch, to_branch, quantity)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "get_stock_history" => {
            let design_id = args["designId"].as_str().unwrap_or_default().to_string();
            ok_json(
                db::inventory::get_inventory_movements(&pool, design_id, 100)
                    .await
                    .map_err(err_resp)?,
            )
        }

        // ── Branches ──────────────────────────────────────────────────
        "get_branches" => ok_json(db::settings::get_branches(&pool).await.map_err(err_resp)?),
        "create_branch" => {
            let data: BranchInput =
                serde_json::from_value(args["data"].clone()).map_err(err_resp)?;
            ok_json(
                db::settings::create_branch(&pool, data.name, data.address, data.phone)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "update_branch" => {
            let id = args["branchId"].as_str().unwrap_or_default().to_string();
            let data: BranchInput =
                serde_json::from_value(args["data"].clone()).map_err(err_resp)?;
            ok_json(
                db::settings::update_branch(&pool, id, data.name, data.address, data.phone)
                    .await
                    .map_err(err_resp)?,
            )
        }
        "delete_branch" => {
            let id = args["branchId"].as_str().unwrap_or_default().to_string();
            ok_json(
                db::settings::delete_branch(&pool, id)
                    .await
                    .map_err(err_resp)?,
            )
        }

        "upload_quotation_base64" => {
            use base64::Engine;
            let invoice_id = args["invoiceId"].as_str().unwrap_or_default().to_string();
            let file_name = args["fileName"].as_str().unwrap_or("quote.pdf");
            let data_b64 = args["dataBase64"].as_str().unwrap_or_default();
            let ext = Path::new(file_name)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("pdf")
                .to_lowercase();
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(data_b64)
                .map_err(err_resp)?;
            let dir = state.app_data_dir.join("quotations");
            std::fs::create_dir_all(&dir).map_err(err_resp)?;
            let safe_id: String = invoice_id
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            let dest_name = format!("quote_{}.{}", safe_id, ext);
            let dest = dir.join(&dest_name);
            std::fs::write(&dest, &bytes).map_err(err_resp)?;
            let dest_str = dest.to_string_lossy().to_string();
            db::invoice::set_quotation_path(&pool, &invoice_id, &dest_str)
                .await
                .map_err(err_resp)?;
            ok_json(format!("/quotations/{}", dest_name))
        }

        "convert_quotation_to_invoice" => {
            let invoice_id = args["invoiceId"].as_str().unwrap_or_default().to_string();
            ok_json(
                db::invoice::convert_quotation_to_invoice(&pool, &invoice_id)
                    .await
                    .map_err(err_resp)?,
            )
        }

        // ── Sync status stub ──────────────────────────────────────────
        "get_sync_status" => ok_json(json!({
            "sync_enabled": false,
            "pending_count": 0,
            "last_synced_at": null
        })),

        _ => Err((StatusCode::NOT_FOUND, format!("Unknown API command: {}", cmd))),
    }
}

async fn serve_pdf(
    State(state): State<Arc<AppState>>,
    AxumPath(filename): AxumPath<String>,
) -> impl IntoResponse {
    let safe_name = Path::new(&filename)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    let file_path = state.app_data_dir.join("exports").join(safe_name);
    match tokio::fs::read(&file_path).await {
        Ok(bytes) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "application/pdf"),
                (header::CONTENT_DISPOSITION, "inline"),
            ],
            bytes,
        )
            .into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "PDF not found").into_response(),
    }
}

fn resolve_app_data_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("com.salemwallpapers.wallbill")
    } else {
        PathBuf::from("./data")
    }
}

fn resolve_frontend_dir() -> PathBuf {
    for candidate in ["./src", "../src", "../../src", "../../../src"] {
        let p = Path::new(candidate);
        if p.join("index.html").exists() {
            return p.to_path_buf();
        }
    }
    if let Ok(mut exe_dir) = std::env::current_exe() {
        for _ in 0..5 {
            if !exe_dir.pop() {
                break;
            }
            let candidate = exe_dir.join("src");
            if candidate.join("index.html").exists() {
                return candidate;
            }
        }
    }
    PathBuf::from("./src")
}

#[tokio::main]
async fn main() {
    let app_data_dir = resolve_app_data_dir();
    std::fs::create_dir_all(&app_data_dir).expect("failed to create app_data_dir");
    let db_path = app_data_dir.join("wallbill.db");
    let pool = db::init_pool(&db_path.to_string_lossy())
        .await
        .expect("failed to initialize sqlite pool");
    db::run_migrations(&pool)
        .await
        .expect("failed to run migrations");
    let _ = db::seed_sample_images(&pool, &app_data_dir).await;

    let images_dir = app_data_dir.join("images");
    std::fs::create_dir_all(&images_dir).ok();
    let quotations_dir = app_data_dir.join("quotations");
    std::fs::create_dir_all(&quotations_dir).ok();

    let state = Arc::new(AppState {
        pool: Arc::new(tokio::sync::Mutex::new(pool)),
        app_data_dir,
    });

    let frontend_dir = resolve_frontend_dir();
    println!("Serving frontend from: {}", frontend_dir.display());
    println!("Serving images from:   {}", images_dir.display());

    let app = Router::new()
        .route("/api/:cmd", post(handle_api))
        .route("/api/pdf/:filename", get(serve_pdf))
        .nest_service("/images", ServeDir::new(images_dir))
        .nest_service("/quotations", ServeDir::new(quotations_dir))
        .fallback_service(ServeDir::new(frontend_dir))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("\n  Salem Wallpapers Web Server running at:");
    println!("  -> http://localhost:8080");
    println!("  -> Run `ngrok http 8080` to share demo link\n");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
