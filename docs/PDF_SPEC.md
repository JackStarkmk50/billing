# PDF Engine Spec — WallBill Invoice PDF

## Role
Rust developer. Build invoice PDF generator that EXACTLY matches the Salem Wallpapers bill format.

## Crate
`printpdf = "0.6"` — pure Rust, no external tools needed

---

## Invoice PDF Layout (match bill image exactly)

### Page Setup
- A4 Portrait: 210mm × 297mm
- Margins: 10mm all sides

### Header Section (top 70mm)

```
┌─────────────────────────────────────────────────────────┐
│ GSTIN: 33DEQPR8816F2Z6    [ORDER FORM]    HO: 90900 39001│
│                                               90800 28006│
│               [COMPANY LOGO/NAME]        BO: 90800 88001│
│                                                         │
│             SALEM WALLPAPERS                            │
│         (bold, centered, large font ~18pt)              │
│                                                         │
│ Wallpapers | Customized Wallpapers | Curtains | ...     │
│            (tagline, small, centered)                   │
│                                                         │
│ H.O.: 51/1, Ground Floor, Tamilsangam Road, Salem 636007│
│ B.O.: VSA Commercial Complex, Omalur Main Rd, Salem 636004│
│ info@salemwallpapers.com | www.salemwallpapers.com      │
├─────────────────────────────────────────────────────────┤
│ Order Form No: [201]                  Date: [05/09/2026]│
│ M/s. [Customer Name]                                    │
│      [Customer Address]                                 │
│ GSTIN: [________]          Cell No: [6382292329]        │
└─────────────────────────────────────────────────────────┘
```

### Items Table (dynamic height)

```
┌────┬───────────────────────┬─────┬───────┬───────┬──────────┐
│S.No│ Product Description   │ HSN │  Qty  │ Rate  │ Amount Rs│
│    │                       │ No. │       │       │          │
├────┼───────────────────────┼─────┼───────┼───────┼──────────┤
│ 1) │ Imported Wall Paper   │     │       │       │          │
│    │ 50 Metallic Catalock  │     │7 Rolls│ 2900/-│  20300/- │
│    │ D.No: 63180 / P51     │     │       │       │          │
│    │ [DESIGN IMAGE 60x60]  │     │       │       │          │
├────┼───────────────────────┼─────┼───────┼───────┼──────────┤
│ 2) │ Vinyle Flooring       │     │230    │  35/- │   8050/- │
│    │ 0.65mm  D.No: 55880   │     │sqft   │       │     500/-│
│    │ [DESIGN IMAGE 60x60]  │     │       │       │          │
├────┼───────────────────────┼─────┼───────┼───────┼──────────┤
│ 3) │ Transport             │     │       │       │     500/-│
└────┴───────────────────────┴─────┴───────┴───────┴──────────┘
```

**Design image in PDF:**
- Each line item that has a design_id: embed 60x60mm image thumbnail
- Position: below the description text in the Product Description cell
- Use base64-decoded image bytes, embed as JPEG in PDF
- If no image: leave space empty (don't shrink row)

### Totals Section (right-aligned, 60mm wide)

```
                              ─────────────────────
Less: discount                            850/-
                              ─────────────────────
                    Total:             28,000/-
                    Advance:           20,000/-
                    Balance:            8,000/-
```

### Footer Section (bottom 50mm)

```
┌──────────────────────┬────────────┬──────────────────────┐
│ BANK DETAILS         │ [QR CODE]  │                      │
│ Name: INDIAN BANK    │ Salem      │                      │
│ Account No: 7860...  │ Wallpapers │                      │
│ IFSC: IDIB000A039    │            │  For Salem Wallpapers│
│ Branch: Ayothiapattn │ [BHIM UPI] │                      │
│ Account: Salem Wall  │            │  ___________________ │
│                      │            │  Authorised Signatory│
├──────────────────────┴────────────┴──────────────────────┤
│ Party Signature: _________________________               │
└─────────────────────────────────────────────────────────-┘
```

---

## Rust Implementation

### Module: `src-tauri/src/pdf/mod.rs`

```rust
use printpdf::*;
use std::fs;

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
}

pub struct InvoiceItemData {
    pub description: String,
    pub hsn_code: Option<String>,
    pub quantity: f64,
    pub unit: Option<String>,
    pub rate: f64,
    pub amount: f64,
    pub image_path: Option<String>,  // local path to thumbnail
}

pub struct BranchData {
    pub name: String,
    pub address: String,
}

pub fn generate_invoice_pdf(data: &InvoiceData, output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (doc, page1, layer1) = PdfDocument::new(
        format!("Invoice #{}", data.order_form_no),
        Mm(210.0),
        Mm(297.0),
        "Layer 1",
    );
    
    let current_layer = doc.get_page(page1).get_layer(layer1);
    
    // Load fonts
    let font_regular = doc.add_external_font(/* embed Inter or Helvetica */)?;
    let font_bold = doc.add_external_font(/* embed Inter Bold */)?;
    
    // ---- DRAW HEADER ----
    draw_header(&current_layer, &doc, &data.branch, &font_regular, &font_bold)?;
    
    // ---- DRAW CUSTOMER INFO ----
    draw_customer_info(&current_layer, data, &font_regular, &font_bold)?;
    
    // ---- DRAW ITEMS TABLE ----
    let table_bottom_y = draw_items_table(&current_layer, &doc, &data.items, &font_regular, &font_bold)?;
    
    // ---- DRAW TOTALS ----
    draw_totals(&current_layer, data, table_bottom_y, &font_regular, &font_bold)?;
    
    // ---- DRAW FOOTER ----
    draw_footer(&current_layer, &doc, data, &font_regular, &font_bold)?;
    
    // Save PDF
    doc.save(&mut std::io::BufWriter::new(fs::File::create(output_path)?))?;
    
    Ok(())
}
```

### Key drawing functions to implement:

**`draw_header()`**:
- Draw outer border rectangle (full page - margins)
- Write company name centered, bold, 18pt
- Write GSTIN top-left, phone top-right (8pt)
- Write tagline centered (7pt)
- Write HO/BO addresses centered (8pt)
- Write email/website centered (7pt)
- Draw separator line

**`draw_customer_info()`**:
- Write "Order Form No:" + number (bold) on left
- Write "Date:" + date on right  
- Write "M/s." + customer name
- Write customer address
- Write "GSTIN:" + cell on same line
- Draw separator line + table header

**`draw_items_table()`**:
- Draw table header row with column borders
- For each item:
  - Write item number, description, HSN, qty+unit, rate, amount
  - If `image_path` is Some: load JPEG, embed as `printpdf::Image`, scale to 30x30mm, position below text
  - Draw row bottom border
- Return Y position of table bottom

**`draw_totals()`**:
- Right-aligned section
- Write "Less: discount" + amount if discount > 0
- Separator line
- Write Total, Advance, Balance with values

**`draw_footer()`**:
- Left: bank details (8pt)
- Center: placeholder box for QR code (draw rectangle)
- Right: "For Salem Wallpapers" + signature line
- Bottom: "Party Signature" line

### Image embedding in PDF:
```rust
fn embed_image_in_pdf(
    layer: &PdfLayerReference,
    doc: &PdfDocumentReference, 
    image_path: &str,
    x_mm: f64,
    y_mm: f64,
    width_mm: f64,
    height_mm: f64,
) -> Result<(), Box<dyn std::error::Error>> {
    let img_bytes = fs::read(image_path)?;
    let image = Image::try_from(image::load_from_memory(&img_bytes)?.to_rgb8())?;
    
    image.add_to_layer(
        layer.clone(),
        ImageTransform {
            translate_x: Some(Mm(x_mm)),
            translate_y: Some(Mm(y_mm)),
            scale_x: Some(width_mm / 25.4),  // convert mm to inches for DPI calc
            scale_y: Some(height_mm / 25.4),
            ..Default::default()
        },
    );
    Ok(())
}
```

---

## Tauri Command
```rust
#[tauri::command]
async fn generate_invoice_pdf(
    state: tauri::State<'_, AppState>,
    invoice_id: String,
) -> Result<String, String> {
    // 1. Fetch invoice + items from DB
    // 2. For each item with design_id, fetch thumbnail path
    // 3. Build InvoiceData struct
    // 4. Generate PDF to exports/ folder
    // 5. Return PDF file path
    // 6. Frontend opens PDF via shell::open()
}
```

---

## Fonts
Embed these fonts (download at build time or bundle):
- `Helvetica` — available in printpdf built-in (use as fallback)
- OR bundle `Inter` TTF files in `src-tauri/resources/fonts/`

## Output
- `src-tauri/src/pdf/mod.rs` — complete, compiling PDF generator
- Generated PDF saved to `{app_data}/exports/invoice_{order_no}_{date}.pdf`
- File path returned to frontend for preview/open
