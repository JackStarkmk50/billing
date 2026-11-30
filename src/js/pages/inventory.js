function InventoryPage() {
  return {
    branches: [],
    groups: [],
    categories: [],
    allDesigns: [],
    rawInventory: [],
    rows: [],

    filters: {
      branchId: '',
      category: '',
      search: '',
    },

    loading: true,
    showAddModal: false,
    showTransferModal: false,

    addForm: {
      design_id: '',
      branch_id: '',
      quantity: '',
      reason: '',
    },

    transferForm: {
      design_id: '',
      from_branch_id: '',
      to_branch_id: '',
      quantity: '',
    },

    _debouncedFilter: null,

    async init() {
      this._debouncedFilter = WBUtils.debounce(() => this.buildRows(), 250);
      this.branches = App.getBranches();
      if (!this.branches || this.branches.length === 0) {
        try {
          this.branches = await API.getBranches();
        } catch (_) {
          this.branches = [
            { id: 'branch-ho', name: 'HO' },
            { id: 'branch-bo', name: 'BO' },
          ];
        }
      }

      await this.loadData();
    },

    async loadData() {
      this.loading = true;
      try {
        const [groups, designs, inv] = await Promise.all([
          API.getCatalogueGroups().catch(() => []),
          API.searchDesigns('', null).catch(() => []),
          API.getInventory(null, '', null).catch(() => []),
        ]);
        this.groups = Array.isArray(groups) ? groups : [];
        this.allDesigns = Array.isArray(designs) ? designs : [];
        this.rawInventory = Array.isArray(inv) ? inv : [];

        const cats = new Set();
        this.groups.forEach(g => {
          if (g.category) cats.add(g.category);
        });
        this.categories = Array.from(cats).sort();

        this.buildRows();
      } catch (e) {
        WBUtils.showToast('Failed to load inventory: ' + e, 'error');
      } finally {
        this.loading = false;
      }
    },

    filterRows() {
      this._debouncedFilter();
    },

    buildRows() {
      const groupMap = {};
      this.groups.forEach(g => {
        groupMap[g.id] = g;
      });

      const stockByDesign = {};
      this.rawInventory.forEach(item => {
        if (!stockByDesign[item.design_id]) {
          stockByDesign[item.design_id] = {};
        }
        stockByDesign[item.design_id][item.branch_id] = item.quantity;
      });

      const q = (this.filters.search || '').trim().toLowerCase();
      const catFilter = this.filters.category;
      const branchFilter = this.filters.branchId;

      const list = [];
      this.allDesigns.forEach(d => {
        const grp = groupMap[d.group_id];
        const category = grp ? grp.category : '';

        if (catFilter && category !== catFilter) return;
        if (q) {
          const matchNo = (d.design_no || '').toLowerCase().includes(q);
          const matchName = (d.name || '').toLowerCase().includes(q);
          if (!matchNo && !matchName) return;
        }

        const branchStocks = {};
        this.branches.forEach(b => {
          branchStocks[b.id] = stockByDesign[d.id]?.[b.id] ?? 0;
        });

        if (branchFilter && (branchStocks[branchFilter] ?? 0) <= 0) {
          // If a specific branch is selected, show items stocked in that branch (or check if any stock row exists)
          if (stockByDesign[d.id]?.[branchFilter] === undefined) return;
        }

        list.push({
          design_id: d.id,
          design_no: d.design_no,
          name: d.name,
          unit: d.unit || 'roll',
          category,
          branchStocks,
        });
      });

      this.rows = list;
    },

    openAddStockModal(designId = '') {
      this.addForm = {
        design_id: designId || (this.allDesigns[0]?.id || ''),
        branch_id: String(App.getCurrentBranchId() || this.branches[0]?.id || ''),
        quantity: '',
        reason: '',
      };
      this.showAddModal = true;
    },

    async submitAddStock() {
      if (!this.addForm.design_id) {
        WBUtils.showToast('Please select a design', 'error');
        return;
      }
      if (!this.addForm.branch_id) {
        WBUtils.showToast('Please select a branch', 'error');
        return;
      }
      const qty = WBUtils.parseNum(this.addForm.quantity);
      if (qty === 0) {
        WBUtils.showToast('Enter a non-zero quantity', 'error');
        return;
      }

      try {
        await API.addStock(
          this.addForm.design_id,
          String(this.addForm.branch_id),
          qty,
          this.addForm.reason ? this.addForm.reason.trim() : ''
        );
        this.showAddModal = false;
        WBUtils.showToast('Stock updated', 'success');
        await this.loadData();
      } catch (e) {
        WBUtils.showToast('Failed to add stock: ' + e, 'error');
      }
    },

    openTransferModal(designId = '') {
      const fromId = String(App.getCurrentBranchId() || this.branches[0]?.id || '');
      const other = this.branches.find(b => String(b.id) !== fromId);
      this.transferForm = {
        design_id: designId || (this.allDesigns[0]?.id || ''),
        from_branch_id: fromId,
        to_branch_id: other ? String(other.id) : '',
        quantity: '',
      };
      this.showTransferModal = true;
    },

    async submitTransfer() {
      if (!this.transferForm.design_id) {
        WBUtils.showToast('Please select a design', 'error');
        return;
      }
      if (!this.transferForm.from_branch_id || !this.transferForm.to_branch_id) {
        WBUtils.showToast('Select both source and destination branches', 'error');
        return;
      }
      if (this.transferForm.from_branch_id === this.transferForm.to_branch_id) {
        WBUtils.showToast('Source and destination branches must be different', 'error');
        return;
      }
      const qty = WBUtils.parseNum(this.transferForm.quantity);
      if (qty <= 0) {
        WBUtils.showToast('Transfer quantity must be greater than 0', 'error');
        return;
      }

      try {
        await API.transferStock(
          this.transferForm.design_id,
          String(this.transferForm.from_branch_id),
          String(this.transferForm.to_branch_id),
          qty
        );
        this.showTransferModal = false;
        WBUtils.showToast('Stock transferred', 'success');
        await this.loadData();
      } catch (e) {
        WBUtils.showToast('Transfer failed: ' + e, 'error');
      }
    },
  };
}

window.InventoryPage = InventoryPage;
