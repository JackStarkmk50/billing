function CataloguePage() {
  return {
    groups: [],
    designs: [],
    selectedGroup: null,
    searchQuery: '',
    selectedDesign: null,
    activeImageIdx: 0,
    designStock: [],
    loading: true,
    saving: false,

    // Modals
    showAddDesignModal: false,
    showAddGroupModal: false,

    newDesign: {
      design_no: '',
      name: '',
      group_id: '',
      rate: '',
      unit: 'roll',
      hsn_code: '',
      description: '',
    },

    newGroup: {
      group_no: '',
      name: '',
      category: 'Wallpaper',
    },

    _debouncedSearch: null,

    async init() {
      this._debouncedSearch = WBUtils.debounce(() => {
        this.loadDesigns();
      }, 300);

      await this.loadGroups();
      await this.loadDesigns();
      this.loading = false;
    },

    async loadGroups() {
      try {
        this.groups = await API.getCatalogueGroups();
      } catch (e) {
        WBUtils.showToast('Failed to load groups: ' + e, 'error');
        this.groups = [];
      }
    },

    async loadDesigns() {
      try {
        const res = await API.searchDesigns(this.searchQuery.trim(), this.selectedGroup);
        this.designs = Array.isArray(res) ? res : [];
      } catch (e) {
        WBUtils.showToast('Failed to load designs: ' + e, 'error');
        this.designs = [];
      }
    },

    selectGroup(groupId) {
      this.selectedGroup = groupId;
      this.loadDesigns();
    },

    filterDesigns() {
      this._debouncedSearch();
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

    primaryThumb(design) {
      if (!design || !design.images || design.images.length === 0) return '';
      const img = design.images.find(i => i.is_primary) || design.images[0];
      return this.toImgSrc(img.thumbnail_path || img.file_path);
    },

    async openDesign(d) {
      try {
        const full = await API.getDesign(d.id);
        this.selectedDesign = {
          id: full.id,
          design_no: full.design_no || '',
          name: full.name || '',
          group_id: full.group_id || '',
          rate: full.rate ?? 0,
          unit: full.unit || 'roll',
          hsn_code: full.hsn_code || '',
          description: full.description || '',
          images: Array.isArray(full.images) ? full.images : [],
        };
        this.activeImageIdx = 0;
        await this.loadDesignStock(full.id, full.design_no);
      } catch (e) {
        WBUtils.showToast('Failed to load design details: ' + e, 'error');
      }
    },

    async loadDesignStock(designId, designNo) {
      try {
        const branches = App.getBranches();
        const inv = await API.getInventory(null, designNo || '', null);
        const byBranch = {};
        (inv || []).filter(i => i.design_id === designId).forEach(i => {
          byBranch[i.branch_id] = i.quantity;
        });
        this.designStock = branches.map(b => ({
          branch_id: b.id,
          branch_name: b.name,
          quantity: byBranch[b.id] ?? 0,
        }));
      } catch (e) {
        this.designStock = [];
      }
    },

    closeDetail() {
      this.selectedDesign = null;
      this.designStock = [];
    },

    async saveDesign() {
      if (!this.selectedDesign) return;
      if (!this.selectedDesign.design_no.trim() || !this.selectedDesign.name.trim()) {
        WBUtils.showToast('Design No and Name are required', 'error');
        return;
      }
      this.saving = true;
      try {
        await API.updateDesign(this.selectedDesign.id, {
          design_no: this.selectedDesign.design_no.trim(),
          group_id: this.selectedDesign.group_id,
          name: this.selectedDesign.name.trim(),
          hsn_code: this.selectedDesign.hsn_code ? this.selectedDesign.hsn_code.trim() : null,
          unit: this.selectedDesign.unit || 'roll',
          rate: WBUtils.parseNum(this.selectedDesign.rate),
          description: this.selectedDesign.description ? this.selectedDesign.description.trim() : null,
        });
        WBUtils.showToast('Design saved', 'success');
        await this.loadDesigns();
        await this.openDesign({ id: this.selectedDesign.id });
      } catch (e) {
        WBUtils.showToast('Failed to save design: ' + e, 'error');
      } finally {
        this.saving = false;
      }
    },

    async deleteDesign(d) {
      const ok = await WBUtils.showConfirm(
        `Delete design <strong>${d.design_no} — ${d.name}</strong>?`,
        'Delete'
      );
      if (!ok) return;
      try {
        await API.deleteDesign(d.id);
        WBUtils.showToast('Design deleted', 'success');
        if (this.selectedDesign && this.selectedDesign.id === d.id) {
          this.closeDetail();
        }
        await this.loadDesigns();
      } catch (e) {
        WBUtils.showToast('Failed to delete design: ' + e, 'error');
      }
    },

    async uploadImage() {
      if (!this.selectedDesign) return;
      try {
        const selected = await window.__TAURI__.dialog.open({
          multiple: false,
          filters: [{ name: 'Images', extensions: ['jpg', 'jpeg', 'png'] }],
        });
        if (!selected) return;
        const filePath = Array.isArray(selected) ? selected[0] : selected;
        if (!filePath) return;

        const newImg = await API.uploadDesignImage(this.selectedDesign.id, filePath);
        this.selectedDesign.images.push(newImg);
        this.activeImageIdx = this.selectedDesign.images.length - 1;
        WBUtils.showToast('Image uploaded', 'success');
        await this.loadDesigns();
      } catch (e) {
        WBUtils.showToast('Failed to upload image: ' + e, 'error');
      }
    },

    async deleteImage(imageId) {
      const ok = await WBUtils.showConfirm('Remove this image?', 'Delete');
      if (!ok) return;
      try {
        await API.deleteDesignImage(imageId);
        this.selectedDesign.images = this.selectedDesign.images.filter(i => i.id !== imageId);
        if (this.activeImageIdx >= this.selectedDesign.images.length) {
          this.activeImageIdx = Math.max(0, this.selectedDesign.images.length - 1);
        }
        WBUtils.showToast('Image removed', 'success');
        await this.loadDesigns();
      } catch (e) {
        WBUtils.showToast('Failed to delete image: ' + e, 'error');
      }
    },

    openAddDesignModal() {
      this.newDesign = {
        design_no: '',
        name: '',
        group_id: this.selectedGroup || (this.groups[0]?.id || ''),
        rate: '',
        unit: 'roll',
        hsn_code: '',
        description: '',
      };
      this.showAddDesignModal = true;
    },

    async createDesign() {
      if (!this.newDesign.design_no.trim() || !this.newDesign.name.trim()) {
        WBUtils.showToast('Design No and Name are required', 'error');
        return;
      }
      if (!this.newDesign.group_id) {
        WBUtils.showToast('Please select a group (create one first if needed)', 'error');
        return;
      }
      try {
        await API.createDesign({
          design_no: this.newDesign.design_no.trim(),
          group_id: this.newDesign.group_id,
          name: this.newDesign.name.trim(),
          hsn_code: this.newDesign.hsn_code ? this.newDesign.hsn_code.trim() : null,
          unit: this.newDesign.unit || 'roll',
          rate: WBUtils.parseNum(this.newDesign.rate),
          description: this.newDesign.description ? this.newDesign.description.trim() : null,
        });
        this.showAddDesignModal = false;
        WBUtils.showToast('Design added', 'success');
        await this.loadDesigns();
      } catch (e) {
        WBUtils.showToast('Failed to add design: ' + e, 'error');
      }
    },

    openAddGroupModal() {
      this.newGroup = {
        group_no: '',
        name: '',
        category: 'Wallpaper',
      };
      this.showAddGroupModal = true;
    },

    async createGroup() {
      if (!this.newGroup.name.trim()) {
        WBUtils.showToast('Group name is required', 'error');
        return;
      }
      try {
        const created = await API.createCatalogueGroup({
          group_no: this.newGroup.group_no.trim() || String(this.groups.length + 1),
          name: this.newGroup.name.trim(),
          category: this.newGroup.category.trim() || 'Wallpaper',
        });
        this.showAddGroupModal = false;
        WBUtils.showToast('Group created', 'success');
        await this.loadGroups();
        if (created && created.id) {
          this.selectGroup(created.id);
        }
      } catch (e) {
        WBUtils.showToast('Failed to create group: ' + e, 'error');
      }
    },

    fmt(n) {
      return WBUtils.formatCurrency(n);
    },
  };
}

window.CataloguePage = CataloguePage;
