function QuotationsPage() {
  return {
    quotations: [],
    loading: true,

    async init() {
      await this.load();
    },

    async load() {
      this.loading = true;
      try {
        const res = await API.listInvoices({ doc_type: 'quotation' });
        this.quotations = Array.isArray(res) ? res : [];
      } catch (e) {
        WBUtils.showToast('Failed to load quotations: ' + e, 'error');
      } finally {
        this.loading = false;
      }
    },

    newQuotation() {
      window.__editInvoiceId = null;
      window.__docType = 'quotation';
      App.navigate('invoice');
    },

    editQuotation(id) {
      window.__editInvoiceId = id;
      window.__docType = 'quotation';
      App.navigate('invoice');
    },

    async printPdf(id) {
      try {
        const pdfPath = await API.generateInvoicePdf(id);
        if (pdfPath) {
          await API.openPath(pdfPath);
          WBUtils.showToast('Quotation PDF opened', 'success');
        }
      } catch (e) {
        WBUtils.showToast('Failed to open PDF: ' + e, 'error');
      }
    },

    async convertToInvoice(q) {
      const ok = await WBUtils.showConfirm(
        `Convert <strong>Q-${q.order_form_no}</strong> (${q.customer_name}) into an Invoice?`,
        'Convert'
      );
      if (!ok) return;
      try {
        await API.convertQuotation(q.id);
        WBUtils.showToast(`Q-${q.order_form_no} converted to Invoice!`, 'success');
        await this.load();
      } catch (e) {
        WBUtils.showToast('Failed to convert quotation: ' + e, 'error');
      }
    },

    async deleteQuotation(q) {
      const ok = await WBUtils.showConfirm(
        `Delete Quotation <strong>Q-${q.order_form_no}</strong> (${q.customer_name})?`,
        'Delete'
      );
      if (!ok) return;
      try {
        await API.deleteInvoice(q.id);
        WBUtils.showToast('Quotation deleted', 'success');
        await this.load();
      } catch (e) {
        WBUtils.showToast('Failed to delete quotation: ' + e, 'error');
      }
    },

    fmt(n) {
      return WBUtils.formatCurrency(n);
    },

    fmtDate(d) {
      return WBUtils.formatDate(d);
    },
  };
}

window.QuotationsPage = QuotationsPage;
