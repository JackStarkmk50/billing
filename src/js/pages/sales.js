function SalesPage() {
  return {
    invoices: [],
    filters: {
      dateFrom: '',
      dateTo: '',
      status: '',
    },
    selectedInvoice: null,
    payments: [],
    newPayment: {
      amount: '',
      method: 'Cash',
      payment_date: WBUtils.todayISO(),
      notes: '',
    },
    loading: true,
    addingPayment: false,

    async init() {
      await this.applyFilters();

      const openId = window.__openSalesInvoiceId || null;
      window.__openSalesInvoiceId = null;
      if (openId) {
        const match = this.invoices.find(i => i.id === openId) || { id: openId };
        await this.openInvoice(match);
      }
    },

    async applyFilters() {
      this.loading = true;
      const branchId = App.getCurrentBranchId();
      try {
        const res = await API.listInvoices({
          date_from: this.filters.dateFrom || null,
          date_to: this.filters.dateTo || null,
          branch_id: branchId != null ? String(branchId) : null,
          status: this.filters.status || null,
        });
        this.invoices = Array.isArray(res) ? res : [];
      } catch (e) {
        WBUtils.showToast('Failed to load sales: ' + e, 'error');
        this.invoices = [];
      } finally {
        this.loading = false;
      }
    },

    clearFilters() {
      this.filters = { dateFrom: '', dateTo: '', status: '' };
      this.applyFilters();
    },

    async openInvoice(inv) {
      try {
        const [full, pmts] = await Promise.all([
          API.getInvoice(inv.id),
          API.getPayments(inv.id).catch(() => null),
        ]);
        this.selectedInvoice = full;
        this.payments = Array.isArray(pmts) ? pmts : (full.payments || []);
        this.newPayment = {
          amount: full.balance > 0 ? full.balance : '',
          method: 'Cash',
          payment_date: WBUtils.todayISO(),
          notes: '',
        };
      } catch (e) {
        WBUtils.showToast('Failed to load invoice details: ' + e, 'error');
      }
    },

    closePanel() {
      this.selectedInvoice = null;
      this.payments = [];
    },

    async addPayment() {
      if (!this.selectedInvoice) return;
      const amt = WBUtils.parseNum(this.newPayment.amount);
      if (amt <= 0) {
        WBUtils.showToast('Enter a valid payment amount', 'error');
        return;
      }

      this.addingPayment = true;
      try {
        await API.addPayment(this.selectedInvoice.id, {
          amount: amt,
          payment_date: this.newPayment.payment_date || WBUtils.todayISO(),
          method: this.newPayment.method || 'Cash',
          notes: this.newPayment.notes ? this.newPayment.notes.trim() : null,
        });
        WBUtils.showToast('Payment recorded', 'success');
        await this.applyFilters();
        await this.openInvoice({ id: this.selectedInvoice.id });
      } catch (e) {
        WBUtils.showToast('Failed to add payment: ' + e, 'error');
      } finally {
        this.addingPayment = false;
      }
    },

    editInvoice(id) {
      window.__editInvoiceId = id;
      App.navigate('invoice');
    },

    async printPdf(id) {
      try {
        const filePath = await API.generateInvoicePdf(id);
        if (filePath) {
          await API.openPath(filePath);
          WBUtils.showToast('PDF opened: ' + filePath, 'success');
        }
      } catch (e) {
        WBUtils.showToast('Failed to open PDF: ' + e, 'error');
      }
    },

    async viewQuotation(path) {
      try {
        await API.openPath(path);
      } catch (e) {
        WBUtils.showToast('Failed to open quotation: ' + e, 'error');
      }
    },

    async uploadQuotation(inv) {
      try {
        if (window.__TAURI__?.dialog?.open) {
          const selected = await window.__TAURI__.dialog.open({
            multiple: false,
            filters: [{ name: 'Quotation', extensions: ['pdf', 'png', 'jpg', 'jpeg'] }],
          });
          if (!selected) return;
          const filePath = Array.isArray(selected) ? selected[0] : selected;
          await API.uploadQuotation(inv.id, filePath);
          WBUtils.showToast('Quotation uploaded', 'success');
          await this.applyFilters();
          return;
        }
        // Web / ngrok fallback: browser file picker -> base64 upload
        const input = document.createElement('input');
        input.type = 'file';
        input.accept = '.pdf,.png,.jpg,.jpeg';
        input.onchange = async () => {
          const file = input.files?.[0];
          if (!file) return;
          const reader = new FileReader();
          reader.onload = async () => {
            const b64 = String(reader.result).split(',')[1] || '';
            try {
              await API.uploadQuotationBase64(inv.id, file.name, b64);
              WBUtils.showToast('Quotation uploaded', 'success');
              await this.applyFilters();
            } catch (err) {
              WBUtils.showToast('Upload failed: ' + err, 'error');
            }
          };
          reader.readAsDataURL(file);
        };
        input.click();
      } catch (e) {
        WBUtils.showToast('Failed to upload quotation: ' + e, 'error');
      }
    },

    async deleteInvoice(inv) {
      const ok = await WBUtils.showConfirm(
        `Delete Invoice <strong>#${inv.order_form_no}</strong> (${inv.customer_name})?`,
        'Delete'
      );
      if (!ok) return;
      try {
        await API.deleteInvoice(inv.id);
        WBUtils.showToast('Invoice deleted', 'success');
        if (this.selectedInvoice && this.selectedInvoice.id === inv.id) {
          this.closePanel();
        }
        await this.applyFilters();
      } catch (e) {
        WBUtils.showToast('Failed to delete invoice: ' + e, 'error');
      }
    },

    advanceFor(inv) {
      if (inv.advance !== undefined && inv.advance !== null) return inv.advance;
      return Math.max(0, (inv.total || 0) - (inv.balance || 0));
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

    fmt(n) {
      return WBUtils.formatCurrency(n);
    },

    fmtDate(d) {
      return WBUtils.formatDate(d);
    },
  };
}

window.SalesPage = SalesPage;
