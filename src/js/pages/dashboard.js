function DashboardPage() {
  return {
    stats: {
      today_sales: 0,
      week_sales: 0,
      month_sales: 0,
      total_outstanding: 0,
      invoice_count_today: 0,
      top_designs: [],
      low_stock: [],
    },
    recentInvoices: [],
    loading: true,

    async init() {
      this.loading = true;
      const branchId = App.getCurrentBranchId();
      const branchStr = branchId != null ? String(branchId) : null;

      try {
        const [statsRes, invoicesRes] = await Promise.all([
          API.getDashboardStats(branchStr),
          API.listInvoices({ branch_id: branchStr }),
        ]);

        if (statsRes) {
          this.stats = statsRes;
        }
        this.recentInvoices = Array.isArray(invoicesRes) ? invoicesRes.slice(0, 10) : [];
      } catch (e) {
        WBUtils.showToast('Failed to load dashboard: ' + e, 'error');
      } finally {
        this.loading = false;
      }
    },

    fmt(n) {
      return WBUtils.formatCurrency(n);
    },

    fmtDate(d) {
      return WBUtils.formatDate(d);
    },

    statusClass(status) {
      const s = (status || '').toLowerCase();
      if (s === 'paid') return 'badge badge-paid';
      if (s === 'partial') return 'badge badge-partial';
      return 'badge badge-unpaid';
    },

    statusLabel(status) {
      const s = (status || '').toLowerCase();
      if (s === 'paid') return 'Paid';
      if (s === 'partial') return 'Partial';
      return 'Unpaid';
    },

    openInvoice(inv) {
      window.__openSalesInvoiceId = inv.id;
      App.navigate('sales');
    },

    newInvoice() {
      window.__editInvoiceId = null;
      App.navigate('invoice');
    },
  };
}

window.DashboardPage = DashboardPage;
