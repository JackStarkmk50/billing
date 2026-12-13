// pdf/mod.rs — Salem Wallpapers Invoice PDF Generator
// Uses printpdf 0.6 with built-in Helvetica font

use printpdf::*;
use std::fs;
use std::io::BufWriter;

// ─────────────────────────────────────────────────────────────────────────────
// Data Structures
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct InvoiceData {
    pub order_form_no: i64,
    pub invoice_date: String,
    pub customer_name: String,
    pub customer_address: Option<String>,
    pub customer_gstin: Option<String>,
    pub customer_cell: Option<String>,
    pub items: Vec<InvoiceItemData>,
    pub subtotal: f64,
    pub discount: f64,
    pub transport: f64,
    pub gst_type: Option<String>,
    pub gst_rate: Option<f64>,
    pub gst_amount: f64,
    pub total: f64,
    pub advance: f64,
    pub balance: f64,
    pub branch: BranchData,
    pub is_quotation: bool,
}

#[derive(Debug, Clone)]
pub struct InvoiceItemData {
    pub description: String,
    pub design_no: Option<String>,
    pub hsn_code: Option<String>,
    pub quantity: f64,
    pub unit: Option<String>,
    pub rate: f64,
    pub amount: f64,
    pub image_path: Option<String>, // local path to thumbnail JPEG
}

#[derive(Debug, Clone)]
pub struct BranchData {
    pub name: String,
    pub address: String,
    pub phone: Option<String>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Layout Constants (mm)
// ─────────────────────────────────────────────────────────────────────────────

const PAGE_W: f32 = 210.0;
const PAGE_H: f32 = 297.0;
const MARGIN: f32 = 10.0;
const INNER_W: f32 = PAGE_W - 2.0 * MARGIN; // 190mm

// Column x positions (from left margin) — HSN removed, width given to Product Description
const COL_SNO_X: f32 = MARGIN;
const COL_SNO_W: f32 = 12.0;
const COL_DESC_X: f32 = COL_SNO_X + COL_SNO_W;
const COL_DESC_W: f32 = 90.0;
const COL_QTY_X: f32 = COL_DESC_X + COL_DESC_W;
const COL_QTY_W: f32 = 25.0;
const COL_RATE_X: f32 = COL_QTY_X + COL_QTY_W;
const COL_RATE_W: f32 = 25.0;
const COL_AMT_X: f32 = COL_RATE_X + COL_RATE_W;
const COL_AMT_W: f32 = 38.0; // reaches right margin (10 + 190 = 200)

const TABLE_RIGHT: f32 = MARGIN + INNER_W; // 200mm

// Row heights
const ROW_H_TEXT: f32 = 14.0;  // row with text only
const ROW_H_IMG: f32 = 44.0;   // row with design image (no overlap with D.No)
const TABLE_HEADER_H: f32 = 9.0;

// Image dimensions in row (max bounding box; aspect ratio preserved)
const IMG_W: f32 = 30.0;
const IMG_H: f32 = 26.0;

// Embedded company logo
const LOGO_PNG_BYTES: &[u8] = include_bytes!("../../assets/logo.png");

// Font sizes (pt)
const FS_TITLE: f32 = 16.0;
const FS_NORMAL: f32 = 8.0;
const FS_SMALL: f32 = 7.0;
const FS_TABLE: f32 = 7.5;

// Company constants
const COMPANY_NAME: &str = "SALEM WALLPAPERS";
const GSTIN: &str = "33DEQPR8816F2Z6";
const TAGLINE: &str =
    "Wallpapers  |  Customized Wallpapers  |  Curtains  |  Customized Curtains  |  Blinds";
const HO_ADDR: &str =
    "H.O.: 51/1, Ground Floor, Tamilsangam Road, Sankar Nagar, Salem - 636 007";
const BO_ADDR: &str =
    "B.O.: VSA Commercial Complex, No.9-11, Omalur Main Road, Near New Bus Stand, Salem - 636 004";
const EMAIL_WEB: &str = "info@salemwallpapers.com  |  www.salemwallpapers.com";
const PHONE_HO: &str = "90900 39001";
const PHONE_HO2: &str = "90800 28006";
const PHONE_BO: &str = "90800 88001";

const BANK_NAME: &str = "Indian Bank";
const BANK_ACC: &str = "7860151494";
const BANK_IFSC: &str = "IDIB000A039";
const BANK_BRANCH: &str = "Ayothiapattinam";
const BANK_HOLDER: &str = "Salem Wallpapers";

// ─────────────────────────────────────────────────────────────────────────────
// Number formatting helpers
// ─────────────────────────────────────────────────────────────────────────────

/// Formats a number as Indian number system: 28000 → "28,000/-"
fn format_inr(amount: f64) -> String {
    if amount == 0.0 {
        return "-".to_string();
    }
    let rounded = amount.round() as i64;
    let s = rounded.abs().to_string();
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    let mut result = String::new();

    for (i, &c) in chars.iter().enumerate() {
        if i > 0 {
            let remaining = len - i;
            // After the first 3 digits from the right, group by 2
            if remaining == 3 || (remaining < 3 && (len - remaining - 1) % 2 == 0 && len > 3) {
                result.push(',');
            }
        }
        result.push(c);
    }

    if rounded < 0 {
        format!("-{result}/-")
    } else {
        format!("{result}/-")
    }
}

/// Simpler Indian format for display amounts
fn fmt_inr_simple(amount: f64) -> String {
    if amount == 0.0 {
        return "0/-".to_string();
    }
    let rounded = amount.round() as i64;
    let abs_val = rounded.unsigned_abs();
    let s = abs_val.to_string();
    let len = s.len();
    let result = if len <= 3 {
        s
    } else {
        // Last 3 digits
        let (rest, last3) = s.split_at(len - 3);
        let mut rest_formatted = String::new();
        let mut count = 0;
        for c in rest.chars().rev() {
            if count > 0 && count % 2 == 0 {
                rest_formatted.insert(0, ',');
            }
            rest_formatted.insert(0, c);
            count += 1;
        }
        format!("{},{}", rest_formatted, last3)
    };

    if rounded < 0 {
        format!("-{}/-", result)
    } else {
        format!("{}/-", result)
    }
}

fn fmt_qty(qty: f64, unit: &Option<String>) -> String {
    let u = unit.as_deref().unwrap_or("");
    if qty == qty.floor() {
        format!("{} {}", qty as i64, u).trim().to_string()
    } else {
        format!("{:.2} {}", qty, u).trim().to_string()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Drawing helpers
// ─────────────────────────────────────────────────────────────────────────────

/// Draw a horizontal line across the full inner width
fn hline(layer: &PdfLayerReference, y: f32) {
    let points = vec![
        (Point::new(Mm(MARGIN), Mm(y)), false),
        (Point::new(Mm(TABLE_RIGHT), Mm(y)), false),
    ];
    let line = Line {
        points,
        is_closed: false,
    };
    layer.add_line(line);
}

/// Draw a vertical line segment
fn vline(layer: &PdfLayerReference, x: f32, y_top: f32, y_bot: f32) {
    let points = vec![
        (Point::new(Mm(x), Mm(y_top)), false),
        (Point::new(Mm(x), Mm(y_bot)), false),
    ];
    let line = Line {
        points,
        is_closed: false,
    };
    layer.add_line(line);
}

/// Draw a full rectangle (closed)
fn draw_rect(layer: &PdfLayerReference, x: f32, y_top: f32, w: f32, h: f32) {
    let points = vec![
        (Point::new(Mm(x), Mm(y_top)), false),
        (Point::new(Mm(x + w), Mm(y_top)), false),
        (Point::new(Mm(x + w), Mm(y_top - h)), false),
        (Point::new(Mm(x), Mm(y_top - h)), false),
    ];
    let line = Line {
        points,
        is_closed: true,
    };
    layer.add_line(line);
}

/// Write text at absolute position (x, y in mm from bottom-left)
/// printpdf uses bottom-left origin, so y is from bottom.
fn text(layer: &PdfLayerReference, font: &IndirectFontRef, size: f32, x: f32, y: f32, s: &str) {
    layer.use_text(s, size, Mm(x), Mm(y), font);
}

/// Write right-aligned text so that the right edge is at `right_x`
fn text_right(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    size: f32,
    right_x: f32,
    y: f32,
    s: &str,
) {
    // Approximate: each char ≈ size * 0.5pt wide; 1pt = 0.3528mm
    let approx_w = s.len() as f32 * size * 0.5 * 0.3528;
    let x = right_x - approx_w;
    layer.use_text(s, size, Mm(x.max(MARGIN)), Mm(y), font);
}

/// Write text centered between x_left and x_right
fn text_center(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    size: f32,
    x_left: f32,
    x_right: f32,
    y: f32,
    s: &str,
) {
    let approx_w = s.len() as f32 * size * 0.5 * 0.3528;
    let center = (x_left + x_right) / 2.0;
    let x = center - approx_w / 2.0;
    layer.use_text(s, size, Mm(x.max(x_left)), Mm(y), font);
}

// ─────────────────────────────────────────────────────────────────────────────
// Image embedding
// ─────────────────────────────────────────────────────────────────────────────

fn embed_image_bytes(
    layer: &PdfLayerReference,
    img_bytes: &[u8],
    x_mm: f32,
    y_mm: f32, // bottom of bounding box
    max_w_mm: f32,
    max_h_mm: f32,
) -> Result<(), Box<dyn std::error::Error>> {
    let rgba = ::image::load_from_memory(img_bytes)?.to_rgba8();
    let (img_w, img_h) = (rgba.width(), rgba.height());
    if img_w == 0 || img_h == 0 {
        return Ok(());
    }

    // Composite alpha onto white background so transparent PNGs don't turn black
    let mut rgb_raw = Vec::with_capacity((img_w * img_h * 3) as usize);
    for px in rgba.pixels() {
        let a = px[3] as f32 / 255.0;
        let inv = 1.0 - a;
        rgb_raw.push((px[0] as f32 * a + 255.0 * inv).round() as u8);
        rgb_raw.push((px[1] as f32 * a + 255.0 * inv).round() as u8);
        rgb_raw.push((px[2] as f32 * a + 255.0 * inv).round() as u8);
    }

    // Preserve aspect ratio inside max_w_mm x max_h_mm
    let aspect = img_w as f32 / img_h as f32;
    let (draw_w, draw_h) = if max_w_mm / max_h_mm > aspect {
        (max_h_mm * aspect, max_h_mm)
    } else {
        (max_w_mm, max_w_mm / aspect)
    };
    let offset_x = x_mm + (max_w_mm - draw_w) / 2.0;
    let offset_y = y_mm + (max_h_mm - draw_h) / 2.0;

    let pdf_img = Image::from(ImageXObject {
        width: Px(img_w as usize),
        height: Px(img_h as usize),
        color_space: ColorSpace::Rgb,
        bits_per_component: ColorBits::Bit8,
        interpolate: true,
        image_data: rgb_raw,
        image_filter: None,
        clipping_bbox: None,
    });

    let scale_x = draw_w / (img_w as f32 * 0.3528);
    let scale_y = draw_h / (img_h as f32 * 0.3528);

    pdf_img.add_to_layer(
        layer.clone(),
        ImageTransform {
            translate_x: Some(Mm(offset_x)),
            translate_y: Some(Mm(offset_y)),
            scale_x: Some(scale_x),
            scale_y: Some(scale_y),
            rotate: None,
            dpi: Some(72.0),
        },
    );
    Ok(())
}

fn embed_image(
    layer: &PdfLayerReference,
    image_path: &str,
    x_mm: f32,
    y_mm: f32,
    w_mm: f32,
    h_mm: f32,
) -> Result<(), Box<dyn std::error::Error>> {
    let img_bytes = fs::read(image_path)?;
    embed_image_bytes(layer, &img_bytes, x_mm, y_mm, w_mm, h_mm)
}

// ─────────────────────────────────────────────────────────────────────────────
// Header (top ~72mm)
// ─────────────────────────────────────────────────────────────────────────────

/// Returns the Y of the bottom of the header section (absolute from bottom)
fn draw_header(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    bold: &IndirectFontRef,
    is_quotation: bool,
) -> f32 {
    let top = PAGE_H - MARGIN; // 287mm from bottom
    let header_bot = top - 58.0; // header occupies 58mm

    // Subtle gold brand accent bar along the very top
    layer.set_fill_color(Color::Rgb(Rgb::new(0.71, 0.45, 0.09, None)));
    let bar_pts = vec![
        (Point::new(Mm(MARGIN), Mm(top)), false),
        (Point::new(Mm(TABLE_RIGHT), Mm(top)), false),
        (Point::new(Mm(TABLE_RIGHT), Mm(top - 2.0)), false),
        (Point::new(Mm(MARGIN), Mm(top - 2.0)), false),
    ];
    layer.add_polygon(Polygon {
        rings: vec![bar_pts],
        mode: PolygonMode::Fill,
        winding_order: WindingOrder::NonZero,
    });
    layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));

    // Outer border for header
    draw_rect(layer, MARGIN, top, INNER_W, 58.0);

    // ── Top bar: GSTIN left, QUOTATION (if quote) center, Phones right ──
    let y1 = top - 6.0;
    text(layer, bold, FS_SMALL, MARGIN + 2.0, y1, &format!("GSTIN: {GSTIN}"));
    if is_quotation {
        text_center(layer, bold, 10.0, MARGIN, TABLE_RIGHT, y1, "QUOTATION");
    }
    text_right(layer, font, FS_SMALL, TABLE_RIGHT - 2.0, y1, &format!("HO: {PHONE_HO}"));

    let y2 = top - 10.0;
    text_right(layer, font, FS_SMALL, TABLE_RIGHT - 2.0, y2, &format!("    {PHONE_HO2}"));

    let y3 = top - 14.0;
    text_right(layer, font, FS_SMALL, TABLE_RIGHT - 2.0, y3, &format!("BO: {PHONE_BO}"));

    // ── Embedded Logo (bigger: 48x22mm, cleanly inside header) ──
    let _ = embed_image_bytes(layer, LOGO_PNG_BYTES, MARGIN + 2.5, top - 30.0, 48.0, 22.0);

    // ── Company name centered (offset right of bigger logo) ──
    let y_name = top - 20.5;
    text_center(layer, bold, FS_TITLE, MARGIN + 34.0, TABLE_RIGHT - 22.0, y_name, COMPANY_NAME);

    // ── Tagline ──
    let y_tag = top - 33.5;
    text_center(layer, bold, FS_SMALL, MARGIN, TABLE_RIGHT, y_tag, TAGLINE);

    // ── HO Address ──
    let y_ho = top - 40.0;
    text_center(layer, font, FS_SMALL, MARGIN, TABLE_RIGHT, y_ho, HO_ADDR);

    // ── BO Address ──
    let y_bo = top - 45.5;
    text_center(layer, font, FS_SMALL, MARGIN, TABLE_RIGHT, y_bo, BO_ADDR);

    // ── Email / Website ──
    let y_email = top - 51.0;
    text_center(layer, font, FS_SMALL, MARGIN, TABLE_RIGHT, y_email, EMAIL_WEB);

    // ── Separator ──
    hline(layer, header_bot);

    header_bot
}

// ─────────────────────────────────────────────────────────────────────────────
// Customer Info Section (~28mm)
// ─────────────────────────────────────────────────────────────────────────────

/// Returns Y of bottom of customer section
fn draw_customer_info(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    bold: &IndirectFontRef,
    data: &InvoiceData,
    top: f32, // Y of top of this section (= header bottom)
) -> f32 {
    let section_h = 32.0;
    let bot = top - section_h;

    // ── Invoice/Quote No + Date on same line ──
    let y1 = top - 5.0;
    if data.is_quotation {
        text(layer, font, FS_NORMAL, MARGIN + 1.0, y1, "Quote No:");
        text(layer, bold, FS_NORMAL, MARGIN + 18.0, y1, &format!("Q-{}", data.order_form_no));
    } else {
        text(layer, font, FS_NORMAL, MARGIN + 1.0, y1, "No:");
        text(layer, bold, FS_NORMAL, MARGIN + 10.0, y1, &data.order_form_no.to_string());
    }
    text_right(
        layer,
        font,
        FS_NORMAL,
        TABLE_RIGHT - 1.0,
        y1,
        &format!("Date: {}", data.invoice_date),
    );

    // ── M/s. Customer Name ──
    let y2 = top - 11.0;
    text(layer, font, FS_NORMAL, MARGIN + 1.0, y2, "M/s.");
    text(layer, bold, FS_NORMAL, MARGIN + 10.0, y2, &data.customer_name);

    // ── Customer Address ──
    if let Some(ref addr) = data.customer_address {
        let y3 = top - 17.0;
        text(layer, font, FS_NORMAL, MARGIN + 10.0, y3, addr);
    }

    // ── GSTIN + Cell ──
    let y4 = top - 23.0;
    let gstin_str = data
        .customer_gstin
        .as_deref()
        .map(|g| format!("GSTIN: {g}"))
        .unwrap_or_default();
    if !gstin_str.is_empty() {
        text(layer, font, FS_NORMAL, MARGIN + 1.0, y4, &gstin_str);
    }
    if let Some(ref cell) = data.customer_cell {
        text_right(layer, font, FS_NORMAL, TABLE_RIGHT - 1.0, y4, &format!("Cell No: {cell}"));
    }

    // ── Separator ──
    hline(layer, bot);

    bot
}

// ─────────────────────────────────────────────────────────────────────────────
// Table Header Row
// ─────────────────────────────────────────────────────────────────────────────

fn draw_table_header(
    layer: &PdfLayerReference,
    _font: &IndirectFontRef,
    bold: &IndirectFontRef,
    top: f32,
) -> f32 {
    let bot = top - TABLE_HEADER_H;

    // Subtle warm gold-tinted header background (matching Salem Wallpapers logo)
    layer.set_fill_color(Color::Rgb(Rgb::new(0.99, 0.96, 0.90, None)));
    let bg_pts = vec![
        (Point::new(Mm(MARGIN), Mm(top)), false),
        (Point::new(Mm(TABLE_RIGHT), Mm(top)), false),
        (Point::new(Mm(TABLE_RIGHT), Mm(bot)), false),
        (Point::new(Mm(MARGIN), Mm(bot)), false),
    ];
    layer.add_polygon(Polygon {
        rings: vec![bg_pts],
        mode: PolygonMode::Fill,
        winding_order: WindingOrder::NonZero,
    });
    layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));

    // Header border
    draw_rect(layer, MARGIN, top, INNER_W, TABLE_HEADER_H);

    // Column vertical dividers (HSN column removed)
    vline(layer, COL_DESC_X, top, bot);
    vline(layer, COL_QTY_X, top, bot);
    vline(layer, COL_RATE_X, top, bot);
    vline(layer, COL_AMT_X, top, bot);

    let y_text = bot + TABLE_HEADER_H / 2.0 - 1.5;

    text_center(layer, bold, FS_TABLE, COL_SNO_X, COL_DESC_X, y_text, "S.No");
    text_center(layer, bold, FS_TABLE, COL_DESC_X, COL_QTY_X, y_text, "Product Description");
    text_center(layer, bold, FS_TABLE, COL_QTY_X, COL_RATE_X, y_text, "Qty.");
    text_center(layer, bold, FS_TABLE, COL_RATE_X, COL_AMT_X, y_text, "Rate");
    text_center(layer, bold, FS_TABLE, COL_AMT_X, TABLE_RIGHT, y_text, "Amount Rs.");

    bot
}

// ─────────────────────────────────────────────────────────────────────────────
// Items Table
// ─────────────────────────────────────────────────────────────────────────────

struct PageContext {
    doc: PdfDocumentReference,
    current_layer: PdfLayerReference,
}

impl PageContext {
    /// Add a new page, draw outer border + table header columns, return new y
    fn new_page(&mut self, font: &IndirectFontRef, bold: &IndirectFontRef) -> f32 {
        let (page, layer) = self.doc.add_page(Mm(PAGE_W), Mm(PAGE_H), "Layer 1");
        self.current_layer = self.doc.get_page(page).get_layer(layer);
        // Outer border
        draw_rect(&self.current_layer, MARGIN, PAGE_H - MARGIN, INNER_W, PAGE_H - 2.0 * MARGIN);
        let new_y = PAGE_H - MARGIN;
        draw_table_header(&self.current_layer, font, bold, new_y)
    }
}

/// Draw all item rows. Returns the Y of the bottom of the last row.
fn draw_items_table(
    ctx: &mut PageContext,
    font: &IndirectFontRef,
    bold: &IndirectFontRef,
    items: &[InvoiceItemData],
    start_y: f32,
) -> f32 {
    let mut y = start_y;
    let totals_top = MARGIN + 90.0; // 48mm footer + 42mm totals box

    for (i, item) in items.iter().enumerate() {
        let has_img = item.image_path.is_some();
        let row_h = if has_img { ROW_H_IMG } else { ROW_H_TEXT };

        // Check if we need a new page
        if y - row_h < totals_top {
            y = ctx.new_page(font, bold);
        }

        let row_top = y;
        let row_bot = y - row_h;

        // Row borders (outer sides + bottom)
        // Left border
        vline(&ctx.current_layer, MARGIN, row_top, row_bot);
        // Right border
        vline(&ctx.current_layer, TABLE_RIGHT, row_top, row_bot);
        // Column dividers (HSN removed)
        vline(&ctx.current_layer, COL_DESC_X, row_top, row_bot);
        vline(&ctx.current_layer, COL_QTY_X, row_top, row_bot);
        vline(&ctx.current_layer, COL_RATE_X, row_top, row_bot);
        vline(&ctx.current_layer, COL_AMT_X, row_top, row_bot);
        // Bottom border
        hline(&ctx.current_layer, row_bot);

        // ── S.No ──
        let sno_y = row_top - 5.0;
        text_center(
            &ctx.current_layer,
            font,
            FS_TABLE,
            COL_SNO_X,
            COL_DESC_X,
            sno_y,
            &format!("{})", i + 1),
        );

        // ── Description (line 1) ──
        let desc_y1 = row_top - 4.0;
        let desc_x = COL_DESC_X + 1.0;
        // Truncate description to fit column
        let desc_short = truncate_text(&item.description, COL_DESC_W - 2.0, FS_TABLE);
        text(&ctx.current_layer, font, FS_TABLE, desc_x, desc_y1, &desc_short);

        // ── D.No line ──
        if let Some(ref dno) = item.design_no {
            let desc_y2 = row_top - 9.0;
            text(&ctx.current_layer, font, FS_TABLE, desc_x, desc_y2, &format!("D.No: {dno}"));
        }

        // ── Design image ──
        if let Some(ref img_path) = item.image_path {
            let img_x = COL_DESC_X + 2.0;
            let img_y_bottom = row_bot + 2.5;
            if let Err(e) = embed_image(&ctx.current_layer, img_path, img_x, img_y_bottom, IMG_W, IMG_H) {
                log::warn!("Could not embed image {}: {}", img_path, e);
            }
        }

        // ── Qty + Unit ──
        let qty_str = fmt_qty(item.quantity, &item.unit);
        text_center(
            &ctx.current_layer,
            font,
            FS_TABLE,
            COL_QTY_X,
            COL_RATE_X,
            sno_y,
            &qty_str,
        );

        // ── Rate ──
        let rate_str = fmt_inr_simple(item.rate);
        text_center(
            &ctx.current_layer,
            font,
            FS_TABLE,
            COL_RATE_X,
            COL_AMT_X,
            sno_y,
            &rate_str,
        );

        // ── Amount ──
        let amt_str = fmt_inr_simple(item.amount);
        text_right(
            &ctx.current_layer,
            font,
            FS_TABLE,
            COL_AMT_X + COL_AMT_W - 1.0,
            sno_y,
            &amt_str,
        );

        y = row_bot;
    }

    y
}

// ─────────────────────────────────────────────────────────────────────────────
// Totals Section
// ─────────────────────────────────────────────────────────────────────────────

fn draw_totals(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    bold: &IndirectFontRef,
    data: &InvoiceData,
    table_bottom: f32,
) -> f32 {
    let totals_top = MARGIN + 90.0;
    let footer_top = MARGIN + 48.0;

    // Extend table column dividers from last item row down to totals_top (HSN removed)
    if table_bottom > totals_top {
        vline(layer, COL_DESC_X, table_bottom, totals_top);
        vline(layer, COL_QTY_X, table_bottom, totals_top);
        vline(layer, COL_RATE_X, table_bottom, totals_top);
        vline(layer, COL_AMT_X, table_bottom, totals_top);
    }

    // Draw totals outer box (from totals_top down to footer_top)
    draw_rect(layer, MARGIN, totals_top, INNER_W, totals_top - footer_top);
    // Split left (terms / branch info) and right (totals block)
    let block_left = TABLE_RIGHT - 72.0;
    vline(layer, block_left, totals_top, footer_top);

    // Left side of totals box: Branch + Note + Terms + Reference Link
    text(layer, bold, FS_SMALL, MARGIN + 2.0, totals_top - 5.0, &format!("Branch: {}", data.branch.name));
    if !data.branch.address.is_empty() {
        let addr_short = truncate_text(&data.branch.address, 110.0, FS_SMALL);
        text(layer, font, FS_SMALL, MARGIN + 2.0, totals_top - 9.5, &addr_short);
    }
    text(layer, bold, 8.0, MARGIN + 2.0, footer_top + 18.0, "Note : Upto 75% min advance");
    text(layer, font, FS_SMALL, MARGIN + 2.0, footer_top + 12.5, "Terms: Goods once sold will not be taken back.");
    text(
        layer,
        font,
        FS_SMALL,
        MARGIN + 2.0,
        footer_top + 8.0,
        if data.is_quotation {
            "This is a quotation, not a tax invoice."
        } else {
            "Subject to Salem Jurisdiction."
        },
    );
    text(layer, font, FS_SMALL, MARGIN + 2.0, footer_top + 3.5, "Reference: https://salemwallpapers.com/");

    // Right side: Totals values
    let label_x = block_left + 2.5;
    let val_x = TABLE_RIGHT - 2.0;
    let mut y = totals_top - 5.0;

    // Subtotal
    if data.subtotal > 0.0 {
        text(layer, font, FS_NORMAL, label_x, y, "Sub Total:");
        text_right(layer, font, FS_NORMAL, val_x, y, &fmt_inr_simple(data.subtotal));
        y -= 5.0;
    }

    // Transport
    if data.transport > 0.0 {
        text(layer, font, FS_NORMAL, label_x, y, "Transport:");
        text_right(layer, font, FS_NORMAL, val_x, y, &fmt_inr_simple(data.transport));
        y -= 5.0;
    }

    // GST
    if data.gst_amount > 0.0 {
        let gst_label = match data.gst_type.as_deref() {
            Some("cgst_sgst") => format!("CGST/SGST ({:.0}%):", data.gst_rate.unwrap_or(0.0)),
            Some("igst") => format!("IGST ({:.0}%):", data.gst_rate.unwrap_or(0.0)),
            _ => "GST:".to_string(),
        };
        text(layer, font, FS_NORMAL, label_x, y, &gst_label);
        text_right(layer, font, FS_NORMAL, val_x, y, &fmt_inr_simple(data.gst_amount));
        y -= 5.0;
    }

    // Discount
    if data.discount > 0.0 {
        text(layer, font, FS_NORMAL, label_x, y, "Less: Discount:");
        text_right(layer, font, FS_NORMAL, val_x, y, &fmt_inr_simple(data.discount));
        y -= 5.0;
    }

    // Divider above Total
    let div_y = y + 2.5;
    let points = vec![
        (Point::new(Mm(block_left), Mm(div_y)), false),
        (Point::new(Mm(TABLE_RIGHT), Mm(div_y)), false),
    ];
    layer.add_line(Line { points, is_closed: false });

    // Total (bold)
    text(layer, bold, 9.0, label_x, y - 1.5, "Total:");
    text_right(layer, bold, 9.0, val_x, y - 1.5, &fmt_inr_simple(data.total));
    y -= 7.0;

    // Advance
    if data.advance > 0.0 {
        text(layer, font, FS_NORMAL, label_x, y, "Advance:");
        text_right(layer, font, FS_NORMAL, val_x, y, &fmt_inr_simple(data.advance));
        y -= 5.0;
    }

    // Balance
    text(layer, bold, 9.0, label_x, y, "Balance:");
    text_right(layer, bold, 9.0, val_x, y, &fmt_inr_simple(data.balance));

    footer_top
}

// ─────────────────────────────────────────────────────────────────────────────
// Footer Section
// ─────────────────────────────────────────────────────────────────────────────

fn draw_footer(layer: &PdfLayerReference, font: &IndirectFontRef, bold: &IndirectFontRef) {
    let footer_top = MARGIN + 48.0; // start 48mm from bottom margin
    let footer_bot = MARGIN;

    // Footer outer box
    draw_rect(layer, MARGIN, footer_top, INNER_W, footer_top - footer_bot);

    // Three-column footer: bank | QR | signature
    let col1_right = MARGIN + 65.0;
    let col2_right = col1_right + 42.0;

    vline(layer, col1_right, footer_top, footer_bot + 8.0); // leave party sig row
    vline(layer, col2_right, footer_top, footer_bot + 8.0);

    // Party signature separator
    hline(layer, footer_bot + 8.0);

    // ── LEFT: Bank Details ──
    let bx = MARGIN + 1.5;
    let mut by = footer_top - 5.0;
    text(layer, bold, FS_SMALL, bx, by, "BANK DETAILS:");
    by -= 5.0;
    text(layer, font, FS_SMALL, bx, by, &format!("Bank: {BANK_NAME}"));
    by -= 4.5;
    text(layer, font, FS_SMALL, bx, by, &format!("Account No: {BANK_ACC}"));
    by -= 4.5;
    text(layer, font, FS_SMALL, bx, by, &format!("IFSC: {BANK_IFSC}"));
    by -= 4.5;
    text(layer, font, FS_SMALL, bx, by, &format!("Branch: {BANK_BRANCH}"));
    by -= 4.5;
    text(layer, font, FS_SMALL, bx, by, &format!("Name: {BANK_HOLDER}"));

    // ── CENTER: QR Code placeholder ──
    let qr_x = col1_right + 3.0;
    let qr_y_top = footer_top - 4.0;
    let qr_size = 28.0;
    draw_rect(layer, qr_x, qr_y_top, qr_size, qr_size);
    // Label inside QR box placeholder
    text_center(layer, font, FS_SMALL, qr_x, qr_x + qr_size, qr_y_top - qr_size / 2.0 - 1.0, "QR CODE");
    // "Salem Wallpapers" label below QR box
    let qr_bot = qr_y_top - qr_size - 1.5;
    text_center(layer, font, FS_SMALL, col1_right, col2_right, qr_bot, "Salem Wallpapers");
    text_center(layer, font, FS_SMALL, col1_right, col2_right, qr_bot - 4.5, "BHIM UPI");

    // ── RIGHT: Signature block ──
    let sx = col2_right + 2.0;
    let sy_top = footer_top - 6.0;
    text(layer, font, FS_SMALL, sx, sy_top, "For Salem Wallpapers");

    // Signature line
    let sig_y = footer_bot + 13.0;
    let points = vec![
        (Point::new(Mm(sx), Mm(sig_y)), false),
        (Point::new(Mm(TABLE_RIGHT - 2.0), Mm(sig_y)), false),
    ];
    layer.add_line(Line { points, is_closed: false });
    text_center(layer, font, FS_SMALL, col2_right, TABLE_RIGHT, sig_y - 4.0, "Authorised Signatory");

    // ── Bottom: Party Signature ──
    let party_y = footer_bot + 4.0;
    text(layer, font, FS_SMALL, MARGIN + 2.0, party_y, "Party Signature: __________________________");
}

// ─────────────────────────────────────────────────────────────────────────────
// Text truncation helper
// ─────────────────────────────────────────────────────────────────────────────

fn truncate_text(s: &str, max_w_mm: f32, font_size: f32) -> String {
    let char_w = font_size * 0.5 * 0.3528;
    let max_chars = (max_w_mm / char_w).max(4.0) as usize;
    let char_count = s.chars().count();
    if char_count <= max_chars {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max_chars.saturating_sub(3)).collect();
        format!("{cut}...")
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Main entry point
// ─────────────────────────────────────────────────────────────────────────────

pub fn generate_pdf(data: &InvoiceData, output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Create document
    let (doc, page1, layer1) = PdfDocument::new(
        format!("Invoice #{}", data.order_form_no),
        Mm(PAGE_W),
        Mm(PAGE_H),
        "Layer 1",
    );

    // Built-in Helvetica fonts (no external files needed)
    let font = doc.add_builtin_font(BuiltinFont::Helvetica)?;
    let bold = doc.add_builtin_font(BuiltinFont::HelveticaBold)?;

    let layer = doc.get_page(page1).get_layer(layer1);

    // Outer border for page 1
    draw_rect(&layer, MARGIN, PAGE_H - MARGIN, INNER_W, PAGE_H - 2.0 * MARGIN);

    // ── Draw Header ──
    let header_bot = draw_header(&layer, &font, &bold, data.is_quotation);

    // ── Draw Customer Info ──
    let cust_bot = draw_customer_info(&layer, &font, &bold, data, header_bot);

    // ── Draw Table Header ──
    let table_header_bot = draw_table_header(&layer, &font, &bold, cust_bot);

    // ── Draw Items ──
    let mut ctx = PageContext {
        doc,
        current_layer: layer.clone(),
    };

    let table_bot = draw_items_table(&mut ctx, &font, &bold, &data.items, table_header_bot);

    // After items, we continue on the last page layer
    let final_layer = &ctx.current_layer;

    // ── Draw Totals ──
    let _totals_bot = draw_totals(final_layer, &font, &bold, data, table_bot);

    // ── Draw Footer ──
    draw_footer(final_layer, &font, &bold);

    // ── Save ──
    let file = fs::File::create(output_path)?;
    ctx.doc.save(&mut BufWriter::new(file))?;

    Ok(())
}

// ─────────────────────────────────────────────────────────────────────────────
// Tauri Command
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(feature = "tauri")]
pub mod command {
    use super::*;
    use crate::state::AppState;
    use sqlx::Row;

    #[tauri::command]
    pub async fn generate_invoice_pdf(
        state: tauri::State<'_, AppState>,
        invoice_id: String,
    ) -> Result<String, String> {
        let pool = state.pool.lock().await;

        // ── 1. Fetch invoice ──
        let inv_row = sqlx::query(
            r#"
            SELECT
                i.id, i.order_form_no, i.invoice_date,
                i.customer_name, i.customer_address, i.customer_gstin, i.customer_cell,
                i.subtotal, i.discount, i.transport,
                i.gst_type, i.gst_rate, i.gst_amount,
                i.total, i.advance, i.balance,
                b.name AS branch_name, b.address AS branch_address, b.phone AS branch_phone
            FROM invoices i
            LEFT JOIN branches b ON b.id = i.branch_id
            WHERE i.id = ?
            "#,
        )
        .bind(&invoice_id)
        .fetch_one(&*pool)
        .await
        .map_err(|e| format!("Invoice not found: {e}"))?;

        // ── 2. Fetch invoice items ──
        let item_rows = sqlx::query(
            r#"
            SELECT
                ii.id, ii.description, ii.design_id, ii.hsn_code,
                ii.quantity, ii.unit, ii.rate, ii.amount,
                d.design_no,
                di.thumbnail_path
            FROM invoice_items ii
            LEFT JOIN designs d ON d.id = ii.design_id
            LEFT JOIN design_images di ON di.design_id = ii.design_id AND di.is_primary = 1
            WHERE ii.invoice_id = ?
            ORDER BY ii.sort_order
            "#,
        )
        .bind(&invoice_id)
        .fetch_all(&*pool)
        .await
        .map_err(|e| format!("Failed to fetch items: {e}"))?;

        // ── 3. Build InvoiceData ──
        let branch = BranchData {
            name: inv_row.try_get::<String, _>("branch_name").unwrap_or_default(),
            address: inv_row.try_get::<String, _>("branch_address").unwrap_or_default(),
            phone: inv_row.try_get::<Option<String>, _>("branch_phone").unwrap_or(None),
        };

        let items: Vec<InvoiceItemData> = item_rows
            .iter()
            .map(|r| {
                let thumb: Option<String> = r.try_get("thumbnail_path").unwrap_or(None);
                // Validate that file actually exists
                let image_path = thumb.filter(|p| std::path::Path::new(p).exists());

                InvoiceItemData {
                    description: r.try_get("description").unwrap_or_default(),
                    design_no: r.try_get("design_no").unwrap_or(None),
                    hsn_code: r.try_get("hsn_code").unwrap_or(None),
                    quantity: r.try_get::<f64, _>("quantity").unwrap_or(0.0),
                    unit: r.try_get("unit").unwrap_or(None),
                    rate: r.try_get::<f64, _>("rate").unwrap_or(0.0),
                    amount: r.try_get::<f64, _>("amount").unwrap_or(0.0),
                    image_path,
                }
            })
            .collect();

        let order_form_no: i64 = inv_row.try_get("order_form_no").unwrap_or(0);
        let invoice_date: String = inv_row.try_get("invoice_date").unwrap_or_default();

        let data = InvoiceData {
            order_form_no,
            invoice_date: invoice_date.clone(),
            customer_name: inv_row.try_get("customer_name").unwrap_or_default(),
            customer_address: inv_row.try_get("customer_address").unwrap_or(None),
            customer_gstin: inv_row.try_get("customer_gstin").unwrap_or(None),
            customer_cell: inv_row.try_get("customer_cell").unwrap_or(None),
            items,
            subtotal: inv_row.try_get("subtotal").unwrap_or(0.0),
            discount: inv_row.try_get("discount").unwrap_or(0.0),
            transport: inv_row.try_get("transport").unwrap_or(0.0),
            gst_type: inv_row.try_get("gst_type").unwrap_or(None),
            gst_rate: inv_row.try_get("gst_rate").unwrap_or(None),
            gst_amount: inv_row.try_get("gst_amount").unwrap_or(0.0),
            total: inv_row.try_get("total").unwrap_or(0.0),
            advance: inv_row.try_get("advance").unwrap_or(0.0),
            balance: inv_row.try_get("balance").unwrap_or(0.0),
            branch,
        };

        // ── 4. Determine output path ──
        let exports_dir = state.app_data_dir.join("exports");
        std::fs::create_dir_all(&exports_dir)
            .map_err(|e| format!("Could not create exports dir: {e}"))?;

        // Format date for filename: replace '/' or '-' chars
        let date_safe = invoice_date.replace(['/', '-', ' '], "_");
        let filename = format!("invoice_{}_{}.pdf", order_form_no, date_safe);
        let output_path = exports_dir.join(&filename);
        let output_str = output_path.to_string_lossy().to_string();

        // ── 5. Generate PDF ──
        generate_pdf(&data, &output_str).map_err(|e| format!("PDF generation failed: {e}"))?;

        log::info!("Generated PDF: {}", output_str);

        // ── 6. Return path ──
        Ok(output_str)
    }
}
