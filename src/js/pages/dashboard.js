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
    pendingInvoices: [],
    showReminderModal: false,
    loading: true,

    async init() {
      this.loading = true;
      const branchId = App.getCurrentBranchId();
      const branchStr = branchId != null ? String(branchId) : null;

      try {
        const [statsRes, invoicesRes, allInvRes] = await Promise.all([
          API.getDashboardStats(branchStr),
          API.listInvoices({ branch_id: branchStr }),
          API.listInvoices({}),
        ]);

        if (statsRes) {
          this.stats = statsRes;
        }
        this.recentInvoices = Array.isArray(invoicesRes) ? invoicesRes.slice(0, 10) : [];
        const allInvs = Array.isArray(allInvRes) ? allInvRes : [];
        this.pendingInvoices = allInvs.filter(inv => Number(inv.balance || 0) > 0);
        if (this.pendingInvoices.length > 0 && !window.__pendingReminderShown) {
          window.__pendingReminderShown = true;
          this.showReminderModal = true;
        }
      } catch (e) {
        WBUtils.showToast('Failed to load dashboard: ' + e, 'error');
      } finally {
        this.loading = false;
      }
    },

    reminderText(inv) {
      return `Hello ${inv.customer_name}, friendly reminder from Salem Wallpapers: Balance of ${this.fmt(inv.balance)} is pending for Invoice #${inv.order_form_no} (${this.fmtDate(inv.invoice_date)}). Note: Upto 75% min advance. Ref: https://salemwallpapers.com/`;
    },

    sendWhatsApp(inv) {
      const digits = String(inv.customer_cell || '').replace(/\D/g, '');
      if (!digits) {
        WBUtils.showToast('No phone number saved for this customer', 'error');
        return;
      }
      const phone = digits.length === 10 ? '91' + digits : digits;
      const url = `https://wa.me/${phone}?text=${encodeURIComponent(this.reminderText(inv))}`;
      API.openPath(url);
    },

    async copyReminder(inv) {
      try {
        await navigator.clipboard.writeText(this.reminderText(inv));
        WBUtils.showToast('Reminder copied to clipboard', 'success');
      } catch (_) {
        WBUtils.showToast('Could not copy message', 'error');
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
