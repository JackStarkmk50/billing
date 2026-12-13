use serde::{Deserialize, Serialize};

// ─── Branch ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Branch {
    pub id: String,
    pub name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub created_at: String,
}

// ─── Catalogue ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogueGroup {
    pub id: String,
    pub group_no: String,
    pub name: String,
    pub category: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Design {
    pub id: String,
    pub design_no: String,
    pub group_id: String,
    pub name: String,
    pub hsn_code: Option<String>,
    pub unit: String,
    pub rate: f64,
    pub description: Option<String>,
    pub is_active: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignImage {
    pub id: String,
    pub design_id: String,
    pub file_path: String,
    pub thumbnail_path: Option<String>,
    pub is_primary: i64,
    pub sort_order: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignWithImages {
    pub id: String,
    pub design_no: String,
    pub group_id: String,
    pub name: String,
    pub hsn_code: Option<String>,
    pub unit: String,
    pub rate: f64,
    pub description: Option<String>,
    pub is_active: i64,
    pub created_at: String,
    pub updated_at: String,
    pub images: Vec<DesignImage>,
}

// ─── Invoice ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceItem {
    pub id: String,
    pub invoice_id: String,
    pub design_id: Option<String>,
    pub description: String,
    pub hsn_code: Option<String>,
    pub quantity: f64,
    pub unit: Option<String>,
    pub rate: f64,
    pub amount: f64,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceItemInput {
    pub design_id: Option<String>,
    pub description: String,
    pub hsn_code: Option<String>,
    pub quantity: f64,
    pub unit: Option<String>,
    pub rate: f64,
    pub amount: f64,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invoice {
    pub id: String,
    pub order_form_no: i64,
    pub branch_id: String,
    pub customer_id: Option<String>,
    pub customer_name: String,
    pub customer_address: Option<String>,
    pub customer_gstin: Option<String>,
    pub customer_cell: Option<String>,
    pub invoice_date: String,
    pub subtotal: f64,
    pub discount: f64,
    pub transport: f64,
    pub gst_type: Option<String>,
    pub gst_rate: Option<f64>,
    pub gst_amount: Option<f64>,
    pub total: f64,
    pub advance: f64,
    pub balance: f64,
    pub status: String,
    pub notes: Option<String>,
    pub quotation_path: Option<String>,
    pub doc_type: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceWithItems {
    pub id: String,
    pub order_form_no: i64,
    pub branch_id: String,
    pub customer_id: Option<String>,
    pub customer_name: String,
    pub customer_address: Option<String>,
    pub customer_gstin: Option<String>,
    pub customer_cell: Option<String>,
    pub invoice_date: String,
    pub subtotal: f64,
    pub discount: f64,
    pub transport: f64,
    pub gst_type: Option<String>,
    pub gst_rate: Option<f64>,
    pub gst_amount: Option<f64>,
    pub total: f64,
    pub advance: f64,
    pub balance: f64,
    pub status: String,
    pub notes: Option<String>,
    pub quotation_path: Option<String>,
    pub doc_type: String,
    pub created_at: String,
    pub updated_at: String,
    pub items: Vec<InvoiceItem>,
    pub payments: Vec<Payment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceSummary {
    pub id: String,
    pub order_form_no: i64,
    pub branch_id: String,
    pub customer_name: String,
    pub customer_cell: Option<String>,
    pub invoice_date: String,
    pub total: f64,
    pub balance: f64,
    pub status: String,
    pub quotation_path: Option<String>,
    pub doc_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceInput {
    pub branch_id: String,
    pub customer_id: Option<String>,
    pub customer_name: String,
    pub customer_address: Option<String>,
    pub customer_gstin: Option<String>,
    pub customer_cell: Option<String>,
    pub invoice_date: String,
    pub subtotal: f64,
    pub discount: f64,
    pub transport: f64,
    pub gst_type: Option<String>,
    pub gst_rate: Option<f64>,
    pub gst_amount: Option<f64>,
    pub total: f64,
    pub advance: f64,
    pub balance: f64,
    pub notes: Option<String>,
    #[serde(default)]
    pub doc_type: Option<String>,
    pub items: Vec<InvoiceItemInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceFilter {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub branch_id: Option<String>,
    pub customer_id: Option<String>,
    pub status: Option<String>,
    #[serde(default)]
    pub doc_type: Option<String>,
}

// ─── Customer ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Customer {
    pub id: String,
    pub name: String,
    pub address: Option<String>,
    pub gstin: Option<String>,
    pub cell: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

// ─── Payment ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payment {
    pub id: String,
    pub invoice_id: String,
    pub amount: f64,
    pub payment_date: String,
    pub method: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

// ─── Inventory ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryItem {
    pub id: String,
    pub design_id: String,
    pub branch_id: String,
    pub quantity: f64,
    pub unit: String,
    pub updated_at: String,
    pub design_no: Option<String>,
    pub design_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryMovement {
    pub id: String,
    pub design_id: String,
    pub from_branch_id: Option<String>,
    pub to_branch_id: Option<String>,
    pub quantity: f64,
    pub movement_type: String,
    pub reference_id: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

// ─── Dashboard ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopDesign {
    pub design_no: String,
    pub total_sold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryAlert {
    pub design_id: String,
    pub design_no: String,
    pub design_name: String,
    pub branch_id: String,
    pub quantity: f64,
    pub unit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardStats {
    pub today_sales: f64,
    pub week_sales: f64,
    pub month_sales: f64,
    pub total_outstanding: f64,
    pub invoice_count_today: i64,
    pub top_designs: Vec<TopDesign>,
    pub low_stock: Vec<InventoryAlert>,
}

// ─── Settings ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub company_name: String,
    pub company_address: String,
    pub company_phone: String,
    pub company_gstin: String,
    pub default_branch_id: String,
    pub supabase_url: String,
    pub supabase_key: String,
    pub sync_enabled: bool,
}

// ─── Sync ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncStatus {
    pub enabled: bool,
    pub last_sync: Option<String>,
    pub pending_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    pub success: bool,
    pub synced_count: i64,
    pub error: Option<String>,
}
