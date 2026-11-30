# UI Developer Spec — WallBill

## Role
Frontend developer. Build ALL screens in HTML/CSS/Vanilla JS for Tauri v2 app.

## UI Philosophy (CRITICAL — READ FIRST)
Reference: https://github.com/Logiaweb/limora-unslop

**RULES — no exceptions:**
1. **NO AI-slop patterns**: no tiny eyebrow labels, no "INTRODUCING...", no decorative numbers like "01 //", no warm-cream backgrounds, no sage-green accents
2. **Functional, not decorative**: every element serves a purpose
3. **Tables for lists**: use `<table>` for invoice items, sales lists, inventory — NOT cards
4. **Max 2 font sizes per screen**: 14px body, 20px headings
5. **Monochrome + 1 accent**: white bg, #111 text, #0F766E teal accent ONLY
6. **NO gradients, NO box-shadow spam**: one subtle shadow for modals only
7. **Learnable in 5 min**: non-tech user (shopkeeper) must navigate without training

## Stack
- Pure HTML + CSS + Vanilla JavaScript
- Alpine.js (CDN) for reactive state — lightweight, no build step
- No React, No Vue, No heavy frameworks
- Tauri `invoke()` for backend calls

---

## Color System
```css
:root {
  --bg: #FFFFFF;
  --bg-subtle: #F8F8F8;
  --border: #E5E5E5;
  --text: #111111;
  --text-muted: #6B6B6B;
  --accent: #0F766E;
  --accent-hover: #0D6560;
  --accent-light: #CCFBF1;
  --danger: #DC2626;
  --warning: #D97706;
  --success: #16A34A;
}
```

## Typography
```css
body { font-family: 'Inter', system-ui, sans-serif; font-size: 14px; }
h1 { font-size: 20px; font-weight: 600; }
/* NO other sizes. Use font-weight for hierarchy */
```

---

## App Shell (index.html)

```
┌─────────────────────────────────────────────────────────┐
│  🏪 WALLBILL         [Branch: HO ▼]        [Admin ⚙]   │  ← Top bar (48px)
├──────────┬──────────────────────────────────────────────┤
│          │                                              │
│ Dashboard│          MAIN CONTENT AREA                  │
│ Catalogue│                                              │
│ Invoice  │                                              │
│ Sales    │                                              │
│ Inventory│                                              │
│ Settings │                                              │
│          │                                              │
└──────────┴──────────────────────────────────────────────┘
  Sidebar      Main area
  (200px)      (flex: 1)
```

Sidebar items: icon + label. Active = teal bg. No animations.

---

## Screen Specs

### 1. DASHBOARD (dashboard.html)

```
┌─────────────────────────────────────────────────────────┐
│ Dashboard                              [Today ▼]        │
├──────────┬──────────┬──────────┬───────────────────────┤
│ ₹28,000  │ ₹1.2L    │ ₹4.8L   │ ₹12,500 outstanding   │
│ Today    │ This Wk  │ This Mo │ Balance Due            │
├──────────┴──────────┴──────────┴───────────────────────┤
│ Recent Invoices                        Top Designs      │
│ ┌──────────────────────────────┐  ┌──────────────────┐ │
│ │ #201 Kavi Priya  ₹28,000 ✓  │  │ D-63180  ₹2.0L   │ │
│ │ #200 XYZ Company ₹15,000 ⚠  │  │ D-55880  ₹85K    │ │
│ │ #199 ABC Traders ₹8,500  ✓  │  │ ...              │ │
│ └──────────────────────────────┘  └──────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

Stats: 4 stat boxes (border, no color fill, number in bold).
Recent: simple table, last 10 invoices.
Top designs: simple list.

---

### 2. CATALOGUE (catalogue.html)

```
┌─────────────────────────────────────────────────────────┐
│ Catalogue                   [+ Add Design] [+ Add Group]│
├─────────────────────────────────────────────────────────┤
│ 🔍 Search: [________________________]  Group: [All ▼]   │
├─────────────────────────────────────────────────────────┤
│ ┌──────────┬────────────────────────────────────────┐  │
│ │ GROUPS   │  DESIGNS (table)                        │  │
│ │ ──────── │  S.No | Img | D.No | Name | Rate | Stk  │  │
│ │ Wallpaper│  1    | [□] | 63180| 50 Me| 2900 | 7    │  │
│ │ Flooring │  2    | [□] | 55880| Vinyl| 35   | 230  │  │
│ │ Curtains │  ...                                    │  │
│ │ + Add    │                                         │  │
│ └──────────┴────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
```

**Design row click** → opens right panel (not modal) showing:
- Large image carousel (3 images max shown)
- Design details editable inline
- Upload image button
- Stock by branch table

**Search behavior:**
- Type design no or name → live filter (debounce 300ms)
- Instant results, no page reload

---

### 3. INVOICE BUILDER (invoice.html)

```
┌─────────────────────────────────────────────────────────┐
│ New Invoice                    Order Form #201  [Save]  │
├─────────────────────────────────────────────────────────┤
│ Customer: [________________________] [🔍 Search/Add]    │
│ Address:  [________________________]  Date: [29/11/26]  │
│ Cell:     [__________] GSTIN: [___________________]     │
├─────────────────────────────────────────────────────────┤
│ ITEMS                                       [+ Add Item]│
│ ┌───┬──────────────────────┬─────┬──────┬──────┬──────┐│
│ │ # │ Description          │ HSN │ Qty  │ Rate │  Amt ││
│ │ 1 │[Design picker🔍]     │auto │[7]   │[2900]│20300 ││
│ │ 2 │[Free text entry  ]   │[   ]│[230] │[35]  │ 8050 ││
│ │ 3 │Transport             │     │      │      │  500 ││
│ └───┴──────────────────────┴─────┴──────┴──────┴──────┘│
├─────────────────────────────────────────────────────────┤
│                           Subtotal:         ₹28,850     │
│                           Discount:         ₹  850      │
│ GST: [None ▼] [18%]       Total:           ₹28,000     │
│                           Advance:         [₹20,000]   │
│                           Balance:          ₹ 8,000     │
├─────────────────────────────────────────────────────────┤
│ [Save Draft]  [Preview Invoice]  [Save & Print PDF]     │
└─────────────────────────────────────────────────────────┘
```

**Design Picker (inline search popup):**
- Type D.No or name → shows list with thumbnail
- Click → fills description, HSN, rate automatically
- Design thumbnail shown in row (small 32x32)

**Key UX rules:**
- Tab through fields (keyboard-friendly for fast entry)
- Qty / Rate cells: click to edit in-place
- Amount auto-calculates
- Balance auto-calculates (Total - Advance)

---

### 4. SALES (sales.html)

```
┌─────────────────────────────────────────────────────────┐
│ Sales                                    [Export CSV]   │
├─────────────────────────────────────────────────────────┤
│ From: [__/__/__] To: [__/__/__] Status:[All▼] [Filter]  │
├─────────────────────────────────────────────────────────┤
│ # │ Order# │ Date     │ Customer     │ Total  │ Status  │
│───┼────────┼──────────┼──────────────┼────────┼─────────│
│ 1 │ #201   │ 05/09/26 │ Kavi Priya   │ 28,000 │ Partial │
│ 2 │ #200   │ 04/09/26 │ XYZ Company  │ 15,000 │ Paid    │
│ ...                                                     │
└─────────────────────────────────────────────────────────┘
```

**Row click** → slide panel from right:
- Invoice details summary
- Payment history
- [Add Payment] button → quick form (amount, method, date)
- [View/Print PDF] button
- [Edit Invoice] button

Status badges: Paid=green, Partial=orange, Unpaid=red (text color only, no background color)

---

### 5. INVENTORY (inventory.html)

```
┌─────────────────────────────────────────────────────────┐
│ Inventory                    Branch:[HO▼]  [+ Add Stock]│
├─────────────────────────────────────────────────────────┤
│ 🔍 [Search design...]    Category:[All▼]                │
├─────────────────────────────────────────────────────────┤
│ Design No │ Name         │ Unit  │ HO Stock │ BO Stock  │
│───────────┼──────────────┼───────┼──────────┼───────────│
│ 63180     │ 50 Metallic  │ Rolls │    7     │    3      │
│ 55880     │ Vinyl Floor  │ Sqft  │  230     │  150      │
│ ...                                                     │
├─────────────────────────────────────────────────────────┤
│                              [Transfer Stock Between Br]│
└─────────────────────────────────────────────────────────┘
```

**Transfer Stock modal:**
- Design: [search/pick]
- From: [HO ▼] → To: [BO ▼]
- Quantity: [___]
- [Transfer] button

---

### 6. SETTINGS (settings.html)

Sections with dividers (not tabs):
1. **Company Info** — name, addresses, GSTIN, phones, bank details (editable)
2. **Branches** — list + [+ Add Branch]
3. **Security** — Change PIN (current PIN → new PIN → confirm)
4. **Cloud Sync** — Supabase URL + API key, [Test Connection], [Sync Now], last sync time
5. **Data** — [Export Backup], [Import Backup], [Clear All Data ⚠]

---

## Modal / Panel Patterns
- **Modals**: centered, max-width 500px, dark overlay, ESC to close
- **Side panels**: slide in from right (320px wide), backdrop click to close
- **Confirm dangerous actions**: show inline red warning text + type "DELETE" to confirm

## Notifications (toast)
- Top-right corner, 3 seconds
- Success: green left border
- Error: red left border  
- Info: teal left border
- NO icons, just text

## Form Validation
- Inline error below field (red text, 12px)
- Required fields: subtle red border on blur if empty
- No popup alerts

---

## Implementation Notes
1. Use `window.__TAURI__.invoke('command_name', {args})` for all backend calls
2. Store current branch in `localStorage` as `selected_branch_id`
3. Auth: show PIN screen on app load, store hashed PIN in settings DB
4. Alpine.js `x-data` on each page component for local state
5. All monetary values: use `toLocaleString('en-IN')` for Indian number format

## File Structure
```
src/
├── index.html              ← app shell with sidebar + router
├── css/
│   ├── reset.css
│   ├── variables.css       ← CSS custom properties
│   ├── layout.css          ← sidebar, topbar, main area
│   ├── components.css      ← buttons, tables, modals, forms
│   └── pages.css           ← page-specific overrides
├── js/
│   ├── app.js              ← init, routing, auth
│   ├── api.js              ← Tauri invoke wrappers
│   ├── utils.js            ← formatters, helpers
│   └── pages/
│       ├── dashboard.js
│       ├── catalogue.js
│       ├── invoice.js
│       ├── sales.js
│       ├── inventory.js
│       └── settings.js
└── pages/
    ├── dashboard.html
    ├── catalogue.html
    ├── invoice.html
    ├── sales.html
    ├── inventory.html
    └── settings.html
```

## Output Expected
All HTML/CSS/JS files. Must work in Tauri WebView (Chromium-based).
No build tools needed. CDN links for Alpine.js and Inter font only.
Every page interactive and wired to `invoke()` calls per BACKEND_SPEC.md.
