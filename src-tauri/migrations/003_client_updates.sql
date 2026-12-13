-- Add quotation file attachment column to invoices
ALTER TABLE invoices ADD COLUMN quotation_path TEXT;

-- Add missing product catalogue groups from salemwallpapers.com
INSERT OR IGNORE INTO catalogue_groups (id, group_no, name, category, created_at)
VALUES
  ('grp-custom-wp',   'GRP004', 'Customized Wallpapers', 'wallpaper', datetime('now')),
  ('grp-custom-curt', 'GRP005', 'Customized Curtains',   'curtain',   datetime('now')),
  ('grp-blinds',      'GRP006', 'Blinds',                'blinds',    datetime('now')),
  ('grp-grass',       'GRP007', 'Artificial Grass',      'flooring',  datetime('now')),
  ('grp-upholstery',  'GRP008', 'Upholstery & Fabrics',  'fabric',    datetime('now')),
  ('grp-wpc',         'GRP009', 'WPC & Fluted Panels',   'panel',     datetime('now')),
  ('grp-wooden-fl',   'GRP010', 'Wooden Flooring',       'flooring',  datetime('now'));

-- Starter product entries for newly added groups
INSERT OR IGNORE INTO designs (id, design_no, group_id, name, hsn_code, unit, rate, description, is_active, created_at, updated_at)
VALUES
  ('des-cw-401', 'CW-401', 'grp-custom-wp',   'Custom Mural Wallpaper',         '4814', 'sqft', 165.0, 'Custom printed wall mural to exact wall size', 1, datetime('now'), datetime('now')),
  ('des-cc-501', 'CC-501', 'grp-custom-curt', 'Customized Printed Curtain',     '6303', 'sqft', 210.0, 'Made-to-measure printed designer curtain', 1, datetime('now'), datetime('now')),
  ('des-bl-601', 'BL-601', 'grp-blinds',      'Wooden Venetian Blind',          '6303', 'sqft', 240.0, 'Premium slat wooden venetian blind', 1, datetime('now'), datetime('now')),
  ('des-gr-701', 'GR-701', 'grp-grass',       'Artificial Grass Turf 35mm',     '5703', 'sqft', 95.0,  'UV-protected outdoor/balcony artificial grass', 1, datetime('now'), datetime('now')),
  ('des-up-801', 'UP-801', 'grp-upholstery',  'Velvet Sofa Upholstery Fabric',  '5801', 'mtr',  480.0, 'Stain-resistant upholstery velvet fabric', 1, datetime('now'), datetime('now')),
  ('des-wpc-901','WPC-901','grp-wpc',         'WPC Fluted Charcoal Panel',      '3918', 'pcs',  550.0, '8ft interior fluted louver wall panel', 1, datetime('now'), datetime('now')),
  ('des-wf-1001','WF-1001','grp-wooden-fl',   'Laminated Wooden Flooring 8mm',  '4411', 'sqft', 160.0, 'AC4 scratch-resistant wooden laminate flooring', 1, datetime('now'), datetime('now'));

-- Seed default HO stock for new starter products
INSERT OR IGNORE INTO inventory (id, design_id, branch_id, quantity, unit, updated_at)
VALUES
  ('inv-ho-401',  'des-cw-401',  'branch-ho', 500, 'sqft', datetime('now')),
  ('inv-ho-501',  'des-cc-501',  'branch-ho', 300, 'sqft', datetime('now')),
  ('inv-ho-601',  'des-bl-601',  'branch-ho', 250, 'sqft', datetime('now')),
  ('inv-ho-701',  'des-gr-701',  'branch-ho', 600, 'sqft', datetime('now')),
  ('inv-ho-801',  'des-up-801',  'branch-ho', 120, 'mtr',  datetime('now')),
  ('inv-ho-901',  'des-wpc-901', 'branch-ho', 80,  'pcs',  datetime('now')),
  ('inv-ho-1001', 'des-wf-1001', 'branch-ho', 450, 'sqft', datetime('now'));
