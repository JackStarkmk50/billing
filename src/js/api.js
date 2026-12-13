// api.js — WallBill  (dual-mode: Tauri invoke + HTTP /api fallback for web/ngrok)
(() => {
const getTauriInvoke = () =>
  window.__TAURI__?.core?.invoke || window.__TAURI_INTERNALS__?.invoke || null;

const isTauri = () => Boolean(getTauriInvoke());

const invoke = async (cmd, args) => {
  const tauriInvoke = getTauriInvoke();
  if (tauriInvoke) {
    return tauriInvoke(cmd, args);
  }
  const res = await fetch('/api/' + encodeURIComponent(cmd), {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(args || {}),
  });
  if (!res.ok) {
    throw new Error(await res.text());
  }
  return res.json();
};

const API = {

  // ── SETTINGS ──────────────────────────────────────────────
  async getSettings() {
    return invoke('get_settings');
  },
  async saveSettings(data) {
    return invoke('save_settings', { data });
  },
  async verifyPin(pin) {
    return invoke('verify_pin', { pin });
  },
  async setPin(currentPin, newPin) {
    return invoke('set_pin', { currentPin, newPin });
  },
  async syncNow() {
    return invoke('sync_now');
  },

  // ── DASHBOARD ─────────────────────────────────────────────
  async getDashboardStats(branchId) {
    return invoke('get_dashboard_stats', { branchId });
  },

  // ── CATALOGUE ─────────────────────────────────────────────
  async getCatalogueGroups() {
    return invoke('get_catalogue_groups');
  },
  async searchDesigns(query, groupId) {
    return invoke('search_designs', { query: query || '', groupId: groupId || null });
  },
  async getDesign(designId) {
    return invoke('get_design', { designId });
  },
  async createDesign(data) {
    return invoke('create_design', { data });
  },
  async updateDesign(designId, data) {
    return invoke('update_design', { designId, data });
  },
  async deleteDesign(designId) {
    return invoke('delete_design', { designId });
  },
  async uploadDesignImage(designId, filePath) {
    return invoke('upload_design_image', { designId, filePath });
  },
  async deleteDesignImage(imageId) {
    return invoke('delete_design_image', { imageId });
  },
  async createCatalogueGroup(data) {
    return invoke('create_catalogue_group', { data });
  },
  async updateCatalogueGroup(groupId, data) {
    return invoke('update_catalogue_group', { groupId, data });
  },
  async deleteCatalogueGroup(groupId) {
    return invoke('delete_catalogue_group', { groupId });
  },

  // ── INVOICE ───────────────────────────────────────────────
  async getNextOrderNo() {
    return invoke('get_next_order_no');
  },
  async createInvoice(data) {
    return invoke('create_invoice', { data });
  },
  async updateInvoice(invoiceId, data) {
    return invoke('update_invoice', { invoiceId, data });
  },
  async getInvoice(invoiceId) {
    return invoke('get_invoice', { invoiceId });
  },
  async listInvoices(filters) {
    return invoke('list_invoices', { filters: filters || {} });
  },
  async generateInvoicePdf(invoiceId) {
    return invoke('generate_invoice_pdf', { invoiceId });
  },
  async uploadQuotation(invoiceId, filePath) {
    return invoke('upload_quotation', { invoiceId, filePath });
  },
  async uploadQuotationBase64(invoiceId, fileName, dataBase64) {
    return invoke('upload_quotation_base64', { invoiceId, fileName, dataBase64 });
  },
  async convertQuotation(invoiceId) {
    return invoke('convert_quotation_to_invoice', { invoiceId });
  },
  async deleteInvoice(invoiceId) {
    return invoke('delete_invoice', { invoiceId });
  },

  // ── CUSTOMERS ─────────────────────────────────────────────
  async searchCustomers(query) {
    return invoke('search_customers', { query: query || '' });
  },
  async createCustomer(data) {
    return invoke('create_customer', { data });
  },
  async getCustomer(customerId) {
    return invoke('get_customer', { customerId });
  },

  // ── PAYMENTS ──────────────────────────────────────────────
  async addPayment(invoiceId, data) {
    return invoke('add_payment', { invoiceId, data });
  },
  async getPayments(invoiceId) {
    return invoke('get_payments', { invoiceId });
  },

  // ── INVENTORY ─────────────────────────────────────────────
  async getInventory(branchId, query, groupId) {
    return invoke('get_inventory', { branchId: branchId || null, query: query || '', groupId: groupId || null });
  },
  async addStock(designId, branchId, quantity, note) {
    return invoke('add_stock', { designId, branchId, quantity, note: note || '' });
  },
  async transferStock(designId, fromBranchId, toBranchId, quantity) {
    return invoke('transfer_stock', { designId, fromBranchId, toBranchId, quantity });
  },
  async getStockHistory(designId) {
    return invoke('get_stock_history', { designId });
  },

  // ── BRANCHES ──────────────────────────────────────────────
  async getBranches() {
    return invoke('get_branches');
  },
  async createBranch(data) {
    return invoke('create_branch', { data });
  },
  async updateBranch(branchId, data) {
    return invoke('update_branch', { branchId, data });
  },
  async deleteBranch(branchId) {
    return invoke('delete_branch', { branchId });
  },

  // ── DATA ──────────────────────────────────────────────────
  async exportBackup() {
    return invoke('export_backup');
  },
  async importBackup(filePath) {
    return invoke('import_backup', { filePath });
  },
  async clearAllData(pin) {
    return invoke('clear_all_data', { pin });
  },

  // ── FILE DIALOG ───────────────────────────────────────────
  async openFileDialog(filters) {
    return window.__TAURI__.dialog.open({ filters: filters || [] });
  },
  async saveFileDialog(filters) {
    return window.__TAURI__.dialog.save({ filters: filters || [] });
  },
  async openPath(path) {
    if (isTauri()) {
      return invoke('open_file', { path });
    }
    if (path && !path.startsWith('/') && !path.startsWith('http://') && !path.startsWith('https://')) {
      const fname = path.replace(/\\/g, '/').split('/').pop();
      window.open('/quotations/' + encodeURIComponent(fname), '_blank');
      return;
    }
    window.open(path, '_blank');
  },
};

window.API = API;
})();
