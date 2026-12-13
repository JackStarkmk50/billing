-- Add document type ('invoice' | 'quotation') to support full quotation workflow
ALTER TABLE invoices ADD COLUMN doc_type TEXT NOT NULL DEFAULT 'invoice';
