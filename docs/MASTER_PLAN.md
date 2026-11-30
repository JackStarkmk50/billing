# Salem Wallpapers — Billing Software Master Plan

## Project: WallBill Desktop App
**Stack:** Tauri v2 (Rust backend + HTML/CSS/JS frontend)  
**OS:** Windows  
**DB:** SQLite (local) + Supabase (cloud sync)  
**PDF:** printpdf crate  

---

## Company Details (Hardcoded in invoice)
- **Name:** SALEM WALLPAPERS
- **GSTIN:** 33DEQPR8816F2Z6
- **HO:** 51/1, Ground Floor, Tamilsangam Road, Sankar Nagar, Salem - 636 007
- **BO:** VSA Commercial Complex, No.9-11, Omalur Main Road, Near New Bus Stand, Salem - 636 004
- **HO Phone:** 90900 39001, 90800 28006
- **BO Phone:** 90800 88001
- **Email:** info@salemwallpapers.com | service@salemwallpapers.com
- **Bank:** Indian Bank | Acc: 7860151494 | IFSC: IDIB000A039 | Branch: Ayothiapattinam

---

## Core Modules

### 1. CATALOGUE
- **Groups** — Wallpaper group, Flooring group, Curtains, Blinds, etc.
- **Designs** — Each design has: D.No (unique), group, HSN code, images (1-5 photos), rate/unit, unit type (roll/sqft/meter)
- Admin can search by D.No or group number
- Images stored as filesystem paths (app data folder), paths saved in SQLite

### 2. INVOICE BUILDER
- Order Form No (auto-increment)
- Customer: Name, Address, GSTIN (optional), Cell
- Line items: pick from catalogue (auto-fills D.No, description, HSN, rate) or type free text
- Quantities, rates, discounts per line
- GST: optional per invoice (CGST+SGST or IGST, configurable %)
- Transport charges (free text line)
- Advance / Balance tracking
- **Invoice PDF shows design thumbnail image for each catalogue item**

### 3. SALES TAB
- List all invoices (date, customer, total, balance due)
- Filter by date range, customer, branch
- Mark payments received (advance → balance cleared)
- Export to Excel/CSV

### 4. DASHBOARD
- Today's sales, weekly, monthly
- Total outstanding balances
- Top selling designs
- Low stock alerts
- Branch-wise breakdown

### 5. INVENTORY
- Stock per design per branch
- Add stock (purchase), deduct (sale auto-deducts)
- Inter-branch transfer (HO ↔ BO)
- Stock history log

### 6. SETTINGS
- Company details (editable)
- Branch management (HO, BO, add more)
- PIN lock for admin
- Cloud sync config (Supabase URL + key)
- Backup / Restore

---

## Architecture

```
WallBill/
├── src-tauri/              ← Rust backend
│   ├── src/
│   │   ├── main.rs
│   │   ├── db/             ← SQLite models + queries (SQLx)
│   │   ├── commands/       ← Tauri IPC commands
│   │   ├── pdf/            ← Invoice PDF generator
│   │   ├── sync/           ← Cloud sync to Supabase
│   │   └── models/         ← Shared data structs
│   └── Cargo.toml
├── src/                    ← Frontend (HTML/JS/CSS)
│   ├── index.html
│   ├── pages/
│   │   ├── dashboard.html
│   │   ├── catalogue.html
│   │   ├── invoice.html
│   │   ├── sales.html
│   │   ├── inventory.html
│   │   └── settings.html
│   ├── components/
│   ├── css/
│   └── js/
├── docs/                   ← This folder
└── tauri.conf.json
```

---

## UI Principles (Limora/Unslop)
- Clean, functional, NO decorative junk
- Sidebar navigation (icons + labels)
- Max 2 font sizes per screen
- Black/white/accent color only (accent: deep teal #0F766E)
- Tables for lists, NOT cards for dense data
- Action buttons: primary (filled), secondary (outlined)
- NO gradients, NO shadows except cards
- Every action learnable in < 5 min by non-tech user

---

## Subagent Responsibilities

| Agent | File | Owns |
|-------|------|------|
| backend-dev | BACKEND_SPEC.md | Rust + SQLite + Tauri commands |
| ui-dev | UI_SPEC.md | All HTML/CSS/JS screens |
| pdf-dev | PDF_SPEC.md | Invoice PDF generation |
| sync-dev | SYNC_SPEC.md | Cloud sync + branch logic |
| integrator | INTEGRATION.md | Wiring, build config, testing |
