-- BRANCHES
CREATE TABLE IF NOT EXISTS branches (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  address TEXT,
  phone TEXT,
  created_at TEXT NOT NULL
);

-- CATALOGUE GROUPS
CREATE TABLE IF NOT EXISTS catalogue_groups (
  id TEXT PRIMARY KEY,
  group_no TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  category TEXT NOT NULL,
  created_at TEXT NOT NULL
);

-- DESIGNS
CREATE TABLE IF NOT EXISTS designs (
  id TEXT PRIMARY KEY,
  design_no TEXT NOT NULL UNIQUE,
  group_id TEXT NOT NULL REFERENCES catalogue_groups(id),
  name TEXT NOT NULL,
  hsn_code TEXT,
  unit TEXT NOT NULL DEFAULT 'sqft',
  rate REAL NOT NULL DEFAULT 0,
  description TEXT,
  is_active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

-- DESIGN IMAGES
CREATE TABLE IF NOT EXISTS design_images (
  id TEXT PRIMARY KEY,
  design_id TEXT NOT NULL REFERENCES designs(id) ON DELETE CASCADE,
  file_path TEXT NOT NULL,
  thumbnail_path TEXT,
  is_primary INTEGER NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);

-- INVENTORY
CREATE TABLE IF NOT EXISTS inventory (
  id TEXT PRIMARY KEY,
  design_id TEXT NOT NULL REFERENCES designs(id),
  branch_id TEXT NOT NULL REFERENCES branches(id),
  quantity REAL NOT NULL DEFAULT 0,
  unit TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE(design_id, branch_id)
);

-- INVENTORY MOVEMENTS
CREATE TABLE IF NOT EXISTS inventory_movements (
  id TEXT PRIMARY KEY,
  design_id TEXT NOT NULL REFERENCES designs(id),
  from_branch_id TEXT,
  to_branch_id TEXT,
  quantity REAL NOT NULL,
  movement_type TEXT NOT NULL,
  reference_id TEXT,
  notes TEXT,
  created_at TEXT NOT NULL
);

-- CUSTOMERS
CREATE TABLE IF NOT EXISTS customers (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  address TEXT,
  gstin TEXT,
  cell TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

-- INVOICES
CREATE TABLE IF NOT EXISTS invoices (
  id TEXT PRIMARY KEY,
  order_form_no INTEGER NOT NULL UNIQUE,
  branch_id TEXT NOT NULL REFERENCES branches(id),
  customer_id TEXT REFERENCES customers(id),
  customer_name TEXT NOT NULL,
  customer_address TEXT,
  customer_gstin TEXT,
  customer_cell TEXT,
  invoice_date TEXT NOT NULL,
  subtotal REAL NOT NULL DEFAULT 0,
  discount REAL NOT NULL DEFAULT 0,
  transport REAL NOT NULL DEFAULT 0,
  gst_type TEXT,
  gst_rate REAL DEFAULT 0,
  gst_amount REAL DEFAULT 0,
  total REAL NOT NULL DEFAULT 0,
  advance REAL NOT NULL DEFAULT 0,
  balance REAL NOT NULL DEFAULT 0,
  status TEXT NOT NULL DEFAULT 'unpaid',
  notes TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

-- INVOICE ITEMS
CREATE TABLE IF NOT EXISTS invoice_items (
  id TEXT PRIMARY KEY,
  invoice_id TEXT NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
  design_id TEXT REFERENCES designs(id),
  description TEXT NOT NULL,
  hsn_code TEXT,
  quantity REAL NOT NULL DEFAULT 1,
  unit TEXT,
  rate REAL NOT NULL DEFAULT 0,
  amount REAL NOT NULL DEFAULT 0,
  sort_order INTEGER NOT NULL DEFAULT 0
);

-- PAYMENTS
CREATE TABLE IF NOT EXISTS payments (
  id TEXT PRIMARY KEY,
  invoice_id TEXT NOT NULL REFERENCES invoices(id),
  amount REAL NOT NULL,
  payment_date TEXT NOT NULL,
  method TEXT,
  notes TEXT,
  created_at TEXT NOT NULL
);

-- APP SETTINGS
CREATE TABLE IF NOT EXISTS app_settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

-- SYNC LOG
CREATE TABLE IF NOT EXISTS sync_log (
  id TEXT PRIMARY KEY,
  table_name TEXT NOT NULL,
  record_id TEXT NOT NULL,
  operation TEXT NOT NULL,
  synced INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);

-- Seed data
INSERT OR IGNORE INTO branches VALUES ('branch-ho', 'HO (Head Office)', '51/1 Tamilsangam Rd, Salem 636007', '90900 39001', datetime('now'));
INSERT OR IGNORE INTO branches VALUES ('branch-bo', 'BO (Branch Office)', 'VSA Complex, Omalur Main Rd, Salem 636004', '90800 88001', datetime('now'));

INSERT OR IGNORE INTO catalogue_groups VALUES ('grp-wallpaper', 'GRP001', 'Imported Wallpapers', 'wallpaper', datetime('now'));
INSERT OR IGNORE INTO catalogue_groups VALUES ('grp-flooring', 'GRP002', 'Vinyl Flooring', 'flooring', datetime('now'));
INSERT OR IGNORE INTO catalogue_groups VALUES ('grp-curtains', 'GRP003', 'Curtains & Blinds', 'curtain', datetime('now'));

INSERT OR IGNORE INTO app_settings VALUES ('company_name', 'Salem Wallpapers');
INSERT OR IGNORE INTO app_settings VALUES ('company_address', '51/1 Tamilsangam Rd, Salem 636007');
INSERT OR IGNORE INTO app_settings VALUES ('company_phone', '90900 39001');
INSERT OR IGNORE INTO app_settings VALUES ('company_gstin', '');
INSERT OR IGNORE INTO app_settings VALUES ('default_branch_id', 'branch-ho');
INSERT OR IGNORE INTO app_settings VALUES ('pin', '');
INSERT OR IGNORE INTO app_settings VALUES ('supabase_url', '');
INSERT OR IGNORE INTO app_settings VALUES ('supabase_key', '');
INSERT OR IGNORE INTO app_settings VALUES ('sync_enabled', 'false');
