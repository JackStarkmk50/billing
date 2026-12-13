function InvoicePage() {
  return {
    editingId: null,
    docType: 'invoice',
    orderNo: '',
    invoiceDate: WBUtils.todayISO(),
    notes: '',

    customer: {
      id: null,
      name: '',
      address: '',
      cell: '',
      gstin: '',
    },
    customerResults: [],
    showCustomerDropdown: false,

    items: [],
    activePickerRow: null,
    designResults: [],
    showAddPicker: false,
    addSearchQuery: '',
    addDesignResults: [],

    discountAmt: 0,
    transport: 0,
    gstType: 'none', // 'none' | 'CGST+SGST' | 'IGST'
    gstRate: 18,
    advance: 0,

    subtotal: 0,
    gstAmt: 0,
    total: 0,
    balance: 0,

    saving: false,
    showPreviewModal: false,
    companyInfo: {
      company_name: 'Salem Wallpapers',
      company_address: '51/1 Tamilsangam Rd, Salem 636007',
      company_phone: '90900 39001',
      company_gstin: '33DEQPR8816F2Z6',
    },

    _debouncedCustSearch: null,
    _debouncedDesignSearch: null,
    _debouncedAddSearch: null,

    async init() {
      this._debouncedCustSearch = WBUtils.debounce((q) => this.runCustomerSearch(q), 250);
      this._debouncedDesignSearch = WBUtils.debounce((q, idx) => this.runDesignSearch(q, idx), 250);
      this._debouncedAddSearch = WBUtils.debounce((q) => this.runAddDesignSearch(q), 250);

      try {
        const s = await API.getSettings();
        if (s) this.companyInfo = s;
      } catch (_) {}

      const editId = window.__editInvoiceId || null;
      const requestedDocType = window.__docType || 'invoice';
      window.__editInvoiceId = null;
      window.__docType = null;

      if (editId) {
        await this.loadExistingInvoice(editId);
      } else {
        this.docType = requestedDocType;
        await this.resetNew();
      }
    },

    async resetNew() {
      this.editingId = null;
      this.invoiceDate = WBUtils.todayISO();
      this.notes = '';
      this.customer = { id: null, name: '', address: '', cell: '', gstin: '' };
      this.discountAmt = 0;
      this.transport = 0;
      this.gstType = 'none';
      this.gstRate = 18;
      this.advance = 0;
      this.items = [this.blankItem()];
      this.calcTotals();

      try {
        const next = await API.getNextOrderNo();
        this.orderNo = next || 1;
      } catch (_) {
        this.orderNo = 1;
      }
    },

    async loadExistingInvoice(id) {
      try {
        const inv = await API.getInvoice(id);
        this.editingId = inv.id;
        this.docType = inv.doc_type || 'invoice';
        this.orderNo = inv.order_form_no;
        this.invoiceDate = WBUtils.formatDateInput(inv.invoice_date) || WBUtils.todayISO();
        this.notes = inv.notes || '';
        this.customer = {
          id: inv.customer_id || null,
          name: inv.customer_name || '',
          address: inv.customer_address || '',
          cell: inv.customer_cell || '',
          gstin: inv.customer_gstin || '',
        };
        this.discountAmt = inv.discount || 0;
        this.transport = inv.transport || 0;
        this.gstType = inv.gst_type || 'none';
        this.gstRate = inv.gst_rate ?? 18;
        this.advance = inv.advance || 0;

        const loadedItems = [];
        for (const it of (inv.items || [])) {
          let designNo = '';
          let thumb = '';
          if (it.design_id) {
            try {
              const d = await API.getDesign(it.design_id);
              designNo = d.design_no || '';
              if (d.images && d.images.length > 0) {
                const img = d.images.find(i => i.is_primary) || d.images[0];
                thumb = img.thumbnail_path || img.file_path || '';
              }
            } catch (_) {}
          }
          loadedItems.push({
            design_id: it.design_id || null,
            design_no: designNo,
            description: it.description || '',
            hsn: it.hsn_code || '',
            unit: it.unit || '',
            qty: it.quantity || 1,
            rate: it.rate || 0,
            amount: it.amount || 0,
            thumbnail: thumb,
          });
        }
        this.items = loadedItems.length > 0 ? loadedItems : [this.blankItem()];
        this.calcTotals();
      } catch (e) {
        WBUtils.showToast('Failed to load invoice: ' + e, 'error');
        await this.resetNew();
      }
    },

    blankItem() {
      return {
        design_id: null,
        design_no: '',
        description: '',
        hsn: '',
        unit: '',
        qty: 1,
        rate: 0,
        amount: 0,
        thumbnail: '',
      };
    },

    toImgSrc(path) {
      if (!path) return '';
      if (window.__TAURI__?.core?.convertFileSrc) {
        return window.__TAURI__.core.convertFileSrc(path);
      }
      if (window.__TAURI_INTERNALS__?.convertFileSrc) {
        return window.__TAURI_INTERNALS__.convertFileSrc(path);
      }
      const fname = path.replace(/\\/g, '/').split('/').pop();
      return '/images/' + encodeURIComponent(fname);
    },

    // ── Customer autocomplete ──
    customerSearch(q) {
      this.customer.id = null;
      if (!q || q.trim().length < 1) {
        this.customerResults = [];
        this.showCustomerDropdown = false;
        return;
      }
      this._debouncedCustSearch(q);
    },

    async runCustomerSearch(q) {
      try {
        const res = await API.searchCustomers(q.trim());
        this.customerResults = Array.isArray(res) ? res : [];
        this.showCustomerDropdown = this.customerResults.length > 0;
      } catch (_) {
        this.customerResults = [];
        this.showCustomerDropdown = false;
      }
    },

    selectCustomer(c) {
      this.customer = {
        id: c.id,
        name: c.name || '',
        address: c.address || '',
        cell: c.cell || '',
        gstin: c.gstin || '',
      };
      this.showCustomerDropdown = false;
      this.customerResults = [];
    },

    // ── Design picker inside row ──
    designSearch(q, idx) {
      this.activePickerRow = idx;
      if (!q || q.trim().length < 1) {
        this.designResults = [];
        return;
      }
      this._debouncedDesignSearch(q, idx);
    },

    async runDesignSearch(q, idx) {
      try {
        const res = await API.searchDesigns(q.trim(), null);
        if (this.activePickerRow === idx) {
          this.designResults = Array.isArray(res) ? res.slice(0, 12) : [];
        }
      } catch (_) {
        this.designResults = [];
      }
    },

    designThumb(d) {
      if (!d || !d.images || d.images.length === 0) return '';
      const img = d.images.find(i => i.is_primary) || d.images[0];
      return img.thumbnail_path || img.file_path || '';
    },

    pickDesignForRow(d, idx) {
      const row = this.items[idx];
      if (!row) return;
      row.design_id = d.id;
      row.design_no = d.design_no || '';
      row.description = d.name || d.design_no || '';
      row.hsn = d.hsn_code || '';
      row.unit = d.unit || '';
      row.rate = d.rate || 0;
      row.thumbnail = this.designThumb(d);
      this.activePickerRow = null;
      this.designResults = [];
      this.calcRow(idx);
    },

    // ── "+ Add Item" expandable picker ──
    openAddPicker() {
      this.showAddPicker = true;
      this.addSearchQuery = '';
      this.runAddDesignSearch('');
    },

    searchAddDesigns() {
      this._debouncedAddSearch(this.addSearchQuery);
    },

    async runAddDesignSearch(q) {
      try {
        const res = await API.searchDesigns((q || '').trim(), null);
        this.addDesignResults = Array.isArray(res) ? res.slice(0, 10) : [];
      } catch (_) {
        this.addDesignResults = [];
      }
    },

    addDesignItem(d) {
      const item = {
        design_id: d.id,
        design_no: d.design_no || '',
        description: d.name || d.design_no || '',
        hsn: d.hsn_code || '',
        unit: d.unit || '',
        qty: 1,
        rate: d.rate || 0,
        amount: d.rate || 0,
        thumbnail: this.designThumb(d),
      };
      this.items.push(item);
      this.showAddPicker = false;
      this.calcTotals();
    },

    addItem() {
      this.items.push(this.blankItem());
      this.showAddPicker = false;
      this.calcTotals();
    },

    removeItem(i) {
      this.items.splice(i, 1);
      if (this.items.length === 0) {
        this.items.push(this.blankItem());
      }
      this.calcTotals();
    },

    calcRow(i) {
      const row = this.items[i];
      if (!row) return;
      const qty = WBUtils.parseNum(row.qty);
      const rate = WBUtils.parseNum(row.rate);
      row.amount = Math.round(qty * rate * 100) / 100;
      this.calcTotals();
    },

    calcTotals() {
      const sub = this.items.reduce((sum, it) => sum + WBUtils.parseNum(it.amount), 0);
      this.subtotal = Math.round(sub * 100) / 100;

      const disc = WBUtils.parseNum(this.discountAmt);
      const trans = WBUtils.parseNum(this.transport);
      const taxable = Math.max(0, this.subtotal - disc);

      if (this.gstType && this.gstType !== 'none') {
        const rate = WBUtils.parseNum(this.gstRate);
        this.gstAmt = Math.round((taxable * rate / 100) * 100) / 100;
      } else {
        this.gstAmt = 0;
      }

      this.total = Math.round((taxable + trans + this.gstAmt) * 100) / 100;
      const adv = WBUtils.parseNum(this.advance);
      this.balance = Math.round((this.total - adv) * 100) / 100;
    },

    buildPayload() {
      const validItems = this.items.filter(it => (it.description || '').trim() !== '');
      if (!this.customer.name.trim()) {
        throw new Error('Please enter customer name');
      }
      if (validItems.length === 0) {
        throw new Error('Please add at least one item');
      }

      const branchId = App.getCurrentBranchId();
      return {
        branch_id: String(branchId || 'branch-ho'),
        customer_id: this.customer.id || null,
        customer_name: this.customer.name.trim(),
        customer_address: this.customer.address ? this.customer.address.trim() : null,
        customer_gstin: this.customer.gstin ? this.customer.gstin.trim() : null,
        customer_cell: this.customer.cell ? this.customer.cell.trim() : null,
        invoice_date: this.invoiceDate || WBUtils.todayISO(),
        subtotal: this.subtotal,
        discount: WBUtils.parseNum(this.discountAmt),
        transport: WBUtils.parseNum(this.transport),
        gst_type: this.gstType === 'none' ? null : this.gstType,
        gst_rate: this.gstType === 'none' ? 0 : WBUtils.parseNum(this.gstRate),
        gst_amount: this.gstAmt,
        total: this.total,
        advance: WBUtils.parseNum(this.advance),
        balance: this.balance,
        notes: this.notes ? this.notes.trim() : null,
        doc_type: this.docType || 'invoice',
        items: validItems.map((it, idx) => ({
          design_id: it.design_id || null,
          description: it.description.trim(),
          hsn_code: it.hsn ? it.hsn.trim() : null,
          quantity: WBUtils.parseNum(it.qty),
          unit: it.unit || null,
          rate: WBUtils.parseNum(it.rate),
          amount: WBUtils.parseNum(it.amount),
          sort_order: idx,
        })),
      };
    },

    async saveDraft() {
      let payload;
      try {
        payload = this.buildPayload();
      } catch (e) {
        WBUtils.showToast(e.message, 'error');
        return null;
      }

      this.saving = true;
      try {
        let saved;
        if (this.editingId) {
          saved = await API.updateInvoice(this.editingId, payload);
          WBUtils.showToast(this.docType === 'quotation' ? 'Quotation updated' : 'Invoice updated', 'success');
        } else {
          saved = await API.createInvoice(payload);
          this.editingId = saved.id;
          this.orderNo = saved.order_form_no;
          WBUtils.showToast(this.docType === 'quotation' ? `Quotation Q-${saved.order_form_no} saved` : `Invoice #${saved.order_form_no} saved`, 'success');
        }
        return saved;
      } catch (e) {
        WBUtils.showToast('Failed to save: ' + e, 'error');
        return null;
      } finally {
        this.saving = false;
      }
    },

    async convertCurrentToInvoice() {
      if (!this.editingId) return;
      try {
        await API.convertQuotation(this.editingId);
        this.docType = 'invoice';
        WBUtils.showToast(`Q-${this.orderNo} converted to Invoice #${this.orderNo}!`, 'success');
      } catch (e) {
        WBUtils.showToast('Failed to convert: ' + e, 'error');
      }
    },

    async printPdf() {
      const saved = await this.saveDraft();
      if (!saved) return;
      try {
        const pdfPath = await API.generateInvoicePdf(saved.id);
        if (pdfPath) {
          await API.openPath(pdfPath);
          WBUtils.showToast('PDF opened: ' + pdfPath, 'success');
        }
      } catch (e) {
        WBUtils.showToast('Failed to generate/open PDF: ' + e, 'error');
      }
    },

    openPreview() {
      this.calcTotals();
      this.showPreviewModal = true;
    },

    fmt(n) {
      return WBUtils.formatCurrency(n);
    },

    fmtDate(d) {
      return WBUtils.formatDate(d);
    },
  };
}

window.InvoicePage = InvoicePage;
