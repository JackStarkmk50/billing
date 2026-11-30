-- Mock designs for testing
INSERT OR IGNORE INTO designs (id, design_no, group_id, name, hsn_code, unit, rate, description, is_active, created_at, updated_at)
VALUES
  ('des-wp-101', 'WP-101', 'grp-wallpaper', 'Royal Damask Gold', '4814', 'roll', 2800.0, 'Imported textured gold damask wallpaper (57 sqft/roll)', 1, datetime('now'), datetime('now')),
  ('des-wp-102', 'WP-102', 'grp-wallpaper', 'Nordic Linen Grey', '4814', 'roll', 2400.0, 'Matte Nordic linen weave wallpaper (57 sqft/roll)', 1, datetime('now'), datetime('now')),
  ('des-fl-201', 'FL-201', 'grp-flooring', 'Oak Herringbone 4mm', '3918', 'sqft', 145.0, 'SPC interlocking waterproof vinyl flooring', 1, datetime('now'), datetime('now')),
  ('des-cb-301', 'CB-301', 'grp-curtains', 'Zebra Sheer Roller Blind', '6303', 'sqft', 185.0, 'Dual-layer day/night zebra roller blind', 1, datetime('now'), datetime('now'));

-- Initial mock inventory for HO and BO
INSERT OR IGNORE INTO inventory (id, design_id, branch_id, quantity, unit, updated_at)
VALUES
  ('inv-ho-101', 'des-wp-101', 'branch-ho', 24, 'roll', datetime('now')),
  ('inv-bo-101', 'des-wp-101', 'branch-bo', 10, 'roll', datetime('now')),
  ('inv-ho-102', 'des-wp-102', 'branch-ho', 18, 'roll', datetime('now')),
  ('inv-ho-201', 'des-fl-201', 'branch-ho', 850, 'sqft', datetime('now')),
  ('inv-bo-201', 'des-fl-201', 'branch-bo', 420, 'sqft', datetime('now')),
  ('inv-ho-301', 'des-cb-301', 'branch-ho', 320, 'sqft', datetime('now'));

-- Mock customers
INSERT OR IGNORE INTO customers (id, name, address, gstin, cell, created_at, updated_at)
VALUES
  ('cust-demo-1', 'Sri Lakshmi Interiors', '42 Fairlands Main Road, Salem - 636016', '33AABCS1429B1Z5', '98427 11223', datetime('now'), datetime('now')),
  ('cust-demo-2', 'Arunachala Builders', '18 Saradha College Road, Salem - 636007', NULL, '94431 55667', datetime('now'), datetime('now'));

-- Mock invoice #101 for immediate PDF testing
INSERT OR IGNORE INTO invoices (
  id, order_form_no, branch_id, customer_id, customer_name, customer_address,
  customer_gstin, customer_cell, invoice_date, subtotal, discount, transport,
  gst_type, gst_rate, gst_amount, total, advance, balance, status, notes,
  created_at, updated_at
)
VALUES (
  'inv-demo-101', 101, 'branch-ho', 'cust-demo-1', 'Sri Lakshmi Interiors',
  '42 Fairlands Main Road, Salem - 636016', '33AABCS1429B1Z5', '98427 11223',
  date('now'), 25700.0, 700.0, 500.0,
  'cgst_sgst', 18.0, 4590.0, 30090.0, 10000.0, 20090.0, 'partial',
  'Sample order for testing PDF layout', datetime('now'), datetime('now')
);

INSERT OR IGNORE INTO invoice_items (id, invoice_id, design_id, description, hsn_code, quantity, unit, rate, amount, sort_order)
VALUES
  ('item-demo-1', 'inv-demo-101', 'des-wp-101', 'Royal Damask Gold Wallpaper', '4814', 4, 'roll', 2800.0, 11200.0, 1),
  ('item-demo-2', 'inv-demo-101', 'des-fl-201', 'Oak Herringbone 4mm SPC Flooring', '3918', 100, 'sqft', 145.0, 14500.0, 2);
