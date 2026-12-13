use anyhow::Result;
use chrono::Utc;
use sqlx::{QueryBuilder, Row, Sqlite, SqlitePool};
use uuid::Uuid;

use crate::models::{
    Invoice, InvoiceFilter, InvoiceInput, InvoiceItem, InvoiceItemInput, InvoiceSummary,
    InvoiceWithItems, Payment,
};

fn compute_invoice_status(balance: f64, advance: f64) -> &'static str {
    if balance <= 0.0 {
        "paid"
    } else if advance > 0.0 {
        "partial"
    } else {
        "unpaid"
    }
}

async fn insert_invoice_items(
    pool: &SqlitePool,
    invoice_id: &str,
    items: &[InvoiceItemInput],
) -> Result<()> {
    for (i, item) in items.iter().enumerate() {
        let item_id = Uuid::new_v4().to_string();
        let sort_order = item.sort_order.unwrap_or(i as i64);
        sqlx::query(
            "INSERT INTO invoice_items (id, invoice_id, design_id, description, hsn_code, quantity, unit, rate, amount, sort_order)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&item_id)
        .bind(invoice_id)
        .bind(&item.design_id)
        .bind(&item.description)
        .bind(&item.hsn_code)
        .bind(item.quantity)
        .bind(&item.unit)
        .bind(item.rate)
        .bind(item.amount)
        .bind(sort_order)
        .execute(pool)
        .await?;
    }
    Ok(())
}

pub async fn get_next_order_no(pool: &SqlitePool) -> Result<i64> {
    let next_no: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(order_form_no), 0) + 1 FROM invoices")
        .fetch_one(pool)
        .await?;
    Ok(next_no)
}

pub async fn create_invoice(pool: &SqlitePool, input: InvoiceInput) -> Result<Invoice> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let order_form_no = get_next_order_no(pool).await?;
    let doc_type = match input.doc_type.as_deref() {
        Some("quotation") => "quotation",
        _ => "invoice",
    };
    let status = if doc_type == "quotation" {
        "quote"
    } else {
        compute_invoice_status(input.balance, input.advance)
    };

    sqlx::query(
        "INSERT INTO invoices (id, order_form_no, branch_id, customer_id, customer_name, customer_address,
         customer_gstin, customer_cell, invoice_date, subtotal, discount, transport, gst_type, gst_rate,
         gst_amount, total, advance, balance, status, notes, doc_type, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(order_form_no)
    .bind(&input.branch_id)
    .bind(&input.customer_id)
    .bind(&input.customer_name)
    .bind(&input.customer_address)
    .bind(&input.customer_gstin)
    .bind(&input.customer_cell)
    .bind(&input.invoice_date)
    .bind(input.subtotal)
    .bind(input.discount)
    .bind(input.transport)
    .bind(&input.gst_type)
    .bind(input.gst_rate)
    .bind(input.gst_amount)
    .bind(input.total)
    .bind(input.advance)
    .bind(input.balance)
    .bind(status)
    .bind(&input.notes)
    .bind(doc_type)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    insert_invoice_items(pool, &id, &input.items).await?;

    Ok(Invoice {
        id,
        order_form_no,
        branch_id: input.branch_id,
        customer_id: input.customer_id,
        customer_name: input.customer_name,
        customer_address: input.customer_address,
        customer_gstin: input.customer_gstin,
        customer_cell: input.customer_cell,
        invoice_date: input.invoice_date,
        subtotal: input.subtotal,
        discount: input.discount,
        transport: input.transport,
        gst_type: input.gst_type,
        gst_rate: input.gst_rate,
        gst_amount: input.gst_amount,
        total: input.total,
        advance: input.advance,
        balance: input.balance,
        status: status.to_string(),
        notes: input.notes,
        quotation_path: None,
        doc_type: doc_type.to_string(),
        created_at: now.clone(),
        updated_at: now,
    })
}

pub async fn update_invoice(pool: &SqlitePool, id: String, input: InvoiceInput) -> Result<Invoice> {
    let now = Utc::now().to_rfc3339();
    let status = compute_invoice_status(input.balance, input.advance);

    sqlx::query(
        "UPDATE invoices SET branch_id = ?, customer_id = ?, customer_name = ?, customer_address = ?,
         customer_gstin = ?, customer_cell = ?, invoice_date = ?, subtotal = ?, discount = ?, transport = ?,
         gst_type = ?, gst_rate = ?, gst_amount = ?, total = ?, advance = ?, balance = ?, status = ?, notes = ?, updated_at = ?
         WHERE id = ?",
    )
    .bind(&input.branch_id)
    .bind(&input.customer_id)
    .bind(&input.customer_name)
    .bind(&input.customer_address)
    .bind(&input.customer_gstin)
    .bind(&input.customer_cell)
    .bind(&input.invoice_date)
    .bind(input.subtotal)
    .bind(input.discount)
    .bind(input.transport)
    .bind(&input.gst_type)
    .bind(input.gst_rate)
    .bind(input.gst_amount)
    .bind(input.total)
    .bind(input.advance)
    .bind(input.balance)
    .bind(status)
    .bind(&input.notes)
    .bind(&now)
    .bind(&id)
    .execute(pool)
    .await?;

    sqlx::query("DELETE FROM invoice_items WHERE invoice_id = ?")
        .bind(&id)
        .execute(pool)
        .await?;

    insert_invoice_items(pool, &id, &input.items).await?;

    get_invoice_by_id(pool, &id).await
}

pub async fn get_invoice_by_id(pool: &SqlitePool, id: &str) -> Result<Invoice> {
    let r = sqlx::query(
        "SELECT id, order_form_no, branch_id, customer_id, customer_name, customer_address,
         customer_gstin, customer_cell, invoice_date, subtotal, discount, transport, gst_type,
         gst_rate, gst_amount, total, advance, balance, status, notes, quotation_path, doc_type, created_at, updated_at
         FROM invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(Invoice {
        id: r.get("id"),
        order_form_no: r.get("order_form_no"),
        branch_id: r.get("branch_id"),
        customer_id: r.get("customer_id"),
        customer_name: r.get("customer_name"),
        customer_address: r.get("customer_address"),
        customer_gstin: r.get("customer_gstin"),
        customer_cell: r.get("customer_cell"),
        invoice_date: r.get("invoice_date"),
        subtotal: r.get("subtotal"),
        discount: r.get("discount"),
        transport: r.get("transport"),
        gst_type: r.get("gst_type"),
        gst_rate: r.get("gst_rate"),
        gst_amount: r.get("gst_amount"),
        total: r.get("total"),
        advance: r.get("advance"),
        balance: r.get("balance"),
        status: r.get("status"),
        notes: r.get("notes"),
        quotation_path: r.get("quotation_path"),
        doc_type: r.get("doc_type"),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
    })
}

pub async fn get_invoice(pool: &SqlitePool, id: String) -> Result<InvoiceWithItems> {
    let inv = get_invoice_by_id(pool, &id).await?;

    let item_rows = sqlx::query(
        "SELECT id, invoice_id, design_id, description, hsn_code, quantity, unit, rate, amount, sort_order
         FROM invoice_items WHERE invoice_id = ? ORDER BY sort_order",
    )
    .bind(&id)
    .fetch_all(pool)
    .await?;

    let items = item_rows
        .into_iter()
        .map(|r| InvoiceItem {
            id: r.get("id"),
            invoice_id: r.get("invoice_id"),
            design_id: r.get("design_id"),
            description: r.get("description"),
            hsn_code: r.get("hsn_code"),
            quantity: r.get("quantity"),
            unit: r.get("unit"),
            rate: r.get("rate"),
            amount: r.get("amount"),
            sort_order: r.get("sort_order"),
        })
        .collect();

    let payments = get_payments_for_invoice(pool, &id).await?;

    Ok(InvoiceWithItems {
        id: inv.id,
        order_form_no: inv.order_form_no,
        branch_id: inv.branch_id,
        customer_id: inv.customer_id,
        customer_name: inv.customer_name,
        customer_address: inv.customer_address,
        customer_gstin: inv.customer_gstin,
        customer_cell: inv.customer_cell,
        invoice_date: inv.invoice_date,
        subtotal: inv.subtotal,
        discount: inv.discount,
        transport: inv.transport,
        gst_type: inv.gst_type,
        gst_rate: inv.gst_rate,
        gst_amount: inv.gst_amount,
        total: inv.total,
        advance: inv.advance,
        balance: inv.balance,
        status: inv.status,
        notes: inv.notes,
        quotation_path: inv.quotation_path,
        doc_type: inv.doc_type,
        created_at: inv.created_at,
        updated_at: inv.updated_at,
        items,
        payments,
    })
}

pub async fn list_invoices(pool: &SqlitePool, filter: InvoiceFilter) -> Result<Vec<InvoiceSummary>> {
    let mut qb = QueryBuilder::<Sqlite>::new(
        "SELECT id, order_form_no, branch_id, customer_name, customer_cell, invoice_date, total, balance, status, quotation_path, doc_type
         FROM invoices WHERE 1=1",
    );

    let effective_doc_type = filter
        .doc_type
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("invoice");
    if effective_doc_type != "all" {
        qb.push(" AND doc_type = ");
        qb.push_bind(effective_doc_type.to_string());
    }

    let filters = [
        (" AND invoice_date >= ", &filter.date_from),
        (" AND invoice_date <= ", &filter.date_to),
        (" AND branch_id = ", &filter.branch_id),
        (" AND customer_id = ", &filter.customer_id),
        (" AND status = ", &filter.status),
    ];
    for (clause, val) in filters {
        if let Some(v) = val {
            if !v.is_empty() {
                qb.push(clause);
                qb.push_bind(v);
            }
        }
    }

    qb.push(" ORDER BY order_form_no DESC");

    let rows = qb.build().fetch_all(pool).await?;

    Ok(rows
        .into_iter()
        .map(|r| InvoiceSummary {
            id: r.get("id"),
            order_form_no: r.get("order_form_no"),
            branch_id: r.get("branch_id"),
            customer_name: r.get("customer_name"),
            customer_cell: r.get("customer_cell"),
            invoice_date: r.get("invoice_date"),
            total: r.get("total"),
            balance: r.get("balance"),
            status: r.get("status"),
            quotation_path: r.get("quotation_path"),
            doc_type: r.get("doc_type"),
        })
        .collect())
}

pub async fn convert_quotation_to_invoice(pool: &SqlitePool, id: &str) -> Result<InvoiceWithItems> {
    let q = get_invoice_by_id(pool, id).await?;
    let status = compute_invoice_status(q.balance, q.advance);
    let now = Utc::now().to_rfc3339();
    let today = Utc::now().format("%Y-%m-%d").to_string();
    sqlx::query(
        "UPDATE invoices SET doc_type = 'invoice', status = ?, invoice_date = ?, updated_at = ? WHERE id = ?",
    )
    .bind(status)
    .bind(today)
    .bind(now)
    .bind(id)
    .execute(pool)
    .await?;
    get_invoice(pool, id.to_string()).await
}

pub async fn set_quotation_path(
    pool: &SqlitePool,
    invoice_id: &str,
    quotation_path: &str,
) -> Result<bool> {
    let now = Utc::now().to_rfc3339();
    let res = sqlx::query("UPDATE invoices SET quotation_path = ?, updated_at = ? WHERE id = ?")
        .bind(quotation_path)
        .bind(now)
        .bind(invoice_id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

pub async fn delete_invoice(pool: &SqlitePool, id: String) -> Result<bool> {
    let result = sqlx::query("DELETE FROM invoices WHERE id = ?")
        .bind(&id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn add_payment(
    pool: &SqlitePool,
    invoice_id: String,
    amount: f64,
    payment_date: String,
    method: Option<String>,
    notes: Option<String>,
) -> Result<Payment> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO payments (id, invoice_id, amount, payment_date, method, notes, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&invoice_id)
    .bind(amount)
    .bind(&payment_date)
    .bind(&method)
    .bind(&notes)
    .bind(&now)
    .execute(pool)
    .await?;

    let total_paid: f64 =
        sqlx::query_scalar("SELECT COALESCE(SUM(amount), 0.0) FROM payments WHERE invoice_id = ?")
            .bind(&invoice_id)
            .fetch_one(pool)
            .await?;

    let inv = sqlx::query("SELECT total, advance FROM invoices WHERE id = ?")
        .bind(&invoice_id)
        .fetch_one(pool)
        .await?;

    let inv_total: f64 = inv.get("total");
    let inv_advance: f64 = inv.get("advance");
    let balance = inv_total - inv_advance - total_paid;
    let status = if balance <= 0.0 { "paid" } else { "partial" };
    let now2 = Utc::now().to_rfc3339();

    sqlx::query("UPDATE invoices SET balance = ?, status = ?, updated_at = ? WHERE id = ?")
        .bind(balance)
        .bind(status)
        .bind(&now2)
        .bind(&invoice_id)
        .execute(pool)
        .await?;

    Ok(Payment {
        id,
        invoice_id,
        amount,
        payment_date,
        method,
        notes,
        created_at: now,
    })
}

pub async fn get_payments_for_invoice(pool: &SqlitePool, invoice_id: &str) -> Result<Vec<Payment>> {
    let rows = sqlx::query(
        "SELECT id, invoice_id, amount, payment_date, method, notes, created_at
         FROM payments WHERE invoice_id = ? ORDER BY created_at",
    )
    .bind(invoice_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| Payment {
            id: r.get("id"),
            invoice_id: r.get("invoice_id"),
            amount: r.get("amount"),
            payment_date: r.get("payment_date"),
            method: r.get("method"),
            notes: r.get("notes"),
            created_at: r.get("created_at"),
        })
        .collect())
}
