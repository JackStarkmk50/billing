use anyhow::Result;
use chrono::Utc;
use sqlx::{Row, SqlitePool};

use crate::models::{DashboardStats, InventoryAlert, TopDesign};

pub async fn get_dashboard_stats(
    pool: &SqlitePool,
    branch_id: Option<String>,
) -> Result<DashboardStats> {
    let now = Utc::now();
    let today = now.format("%Y-%m-%d").to_string();
    let week_start = (now - chrono::Duration::days(6)).format("%Y-%m-%d").to_string();
    let month_start = now.format("%Y-%m-01").to_string();

    let branch_filter = branch_id.as_deref().unwrap_or("");

    // Today sales
    let today_sales: f64 = if branch_filter.is_empty() {
        sqlx::query_scalar(
            "SELECT COALESCE(SUM(total), 0.0) FROM invoices WHERE invoice_date = ? AND doc_type = 'invoice'",
        )
        .bind(&today)
        .fetch_one(pool)
        .await?
    } else {
        sqlx::query_scalar(
            "SELECT COALESCE(SUM(total), 0.0) FROM invoices WHERE invoice_date = ? AND branch_id = ? AND doc_type = 'invoice'",
        )
        .bind(&today)
        .bind(branch_filter)
        .fetch_one(pool)
        .await?
    };

    // Week sales
    let week_sales: f64 = if branch_filter.is_empty() {
        sqlx::query_scalar(
            "SELECT COALESCE(SUM(total), 0.0) FROM invoices WHERE invoice_date >= ? AND doc_type = 'invoice'",
        )
        .bind(&week_start)
        .fetch_one(pool)
        .await?
    } else {
        sqlx::query_scalar(
            "SELECT COALESCE(SUM(total), 0.0) FROM invoices WHERE invoice_date >= ? AND branch_id = ? AND doc_type = 'invoice'",
        )
        .bind(&week_start)
        .bind(branch_filter)
        .fetch_one(pool)
        .await?
    };

    // Month sales
    let month_sales: f64 = if branch_filter.is_empty() {
        sqlx::query_scalar(
            "SELECT COALESCE(SUM(total), 0.0) FROM invoices WHERE invoice_date >= ? AND doc_type = 'invoice'",
        )
        .bind(&month_start)
        .fetch_one(pool)
        .await?
    } else {
        sqlx::query_scalar(
            "SELECT COALESCE(SUM(total), 0.0) FROM invoices WHERE invoice_date >= ? AND branch_id = ? AND doc_type = 'invoice'",
        )
        .bind(&month_start)
        .bind(branch_filter)
        .fetch_one(pool)
        .await?
    };

    // Outstanding balance
    let total_outstanding: f64 = if branch_filter.is_empty() {
        sqlx::query_scalar(
            "SELECT COALESCE(SUM(balance), 0.0) FROM invoices WHERE status != 'paid' AND doc_type = 'invoice'",
        )
        .fetch_one(pool)
        .await?
    } else {
        sqlx::query_scalar(
            "SELECT COALESCE(SUM(balance), 0.0) FROM invoices WHERE status != 'paid' AND branch_id = ? AND doc_type = 'invoice'",
        )
        .bind(branch_filter)
        .fetch_one(pool)
        .await?
    };

    // Invoice count today
    let invoice_count_today: i64 = if branch_filter.is_empty() {
        sqlx::query_scalar("SELECT COUNT(*) FROM invoices WHERE invoice_date = ? AND doc_type = 'invoice'")
            .bind(&today)
            .fetch_one(pool)
            .await?
    } else {
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM invoices WHERE invoice_date = ? AND branch_id = ? AND doc_type = 'invoice'",
        )
        .bind(&today)
        .bind(branch_filter)
        .fetch_one(pool)
        .await?
    };

    // Top designs (by total revenue from invoice items)
    let top_rows = sqlx::query(
        "SELECT d.design_no, COALESCE(SUM(ii.amount), 0) AS total_sold
         FROM invoice_items ii
         JOIN invoices inv ON inv.id = ii.invoice_id AND inv.doc_type = 'invoice'
         JOIN designs d ON d.id = ii.design_id
         WHERE ii.design_id IS NOT NULL
         GROUP BY ii.design_id, d.design_no
         ORDER BY total_sold DESC
         LIMIT 5",
    )
    .fetch_all(pool)
    .await?;

    let top_designs: Vec<TopDesign> = top_rows
        .into_iter()
        .map(|r| TopDesign {
            design_no: r.get("design_no"),
            total_sold: r.get("total_sold"),
        })
        .collect();

    // Low stock (< 5 units)
    let low_rows = sqlx::query(
        "SELECT i.design_id, d.design_no, d.name AS design_name, i.branch_id, i.quantity, i.unit
         FROM inventory i
         JOIN designs d ON d.id = i.design_id
         WHERE i.quantity < 5 AND d.is_active = 1
         ORDER BY i.quantity ASC
         LIMIT 10",
    )
    .fetch_all(pool)
    .await?;

    let low_stock: Vec<InventoryAlert> = low_rows
        .into_iter()
        .map(|r| InventoryAlert {
            design_id: r.get("design_id"),
            design_no: r.get("design_no"),
            design_name: r.get("design_name"),
            branch_id: r.get("branch_id"),
            quantity: r.get("quantity"),
            unit: r.get("unit"),
        })
        .collect();

    Ok(DashboardStats {
        today_sales,
        week_sales,
        month_sales,
        total_outstanding,
        invoice_count_today,
        top_designs,
        low_stock,
    })
}
