function SettingsPage() {
  return {
    settings: {
      company_name: '',
      company_address: '',
      company_phone: '',
      company_gstin: '',
      default_branch_id: '',
      supabase_url: '',
      supabase_key: '',
      sync_enabled: false,
    },
    branches: [],
    newBranch: {
      name: '',
      address: '',
      phone: '',
    },
    pinForm: {
      current: '',
      next: '',
      confirm: '',
    },
    lastSyncTime: '',
    loading: true,
    savingCompany: false,
    syncing: false,
    testingConn: false,

    showClearModal: false,
    clearPin: '',

    async init() {
      this.loading = true;
      try {
        const [s, b] = await Promise.all([
          API.getSettings().catch(() => null),
          API.getBranches().catch(() => []),
        ]);
        if (s) {
          this.settings = { ...this.settings, ...s };
        }
        this.branches = Array.isArray(b) ? b : [];
        this.lastSyncTime = localStorage.getItem('last_sync_time') || 'Never';
      } catch (e) {
        WBUtils.showToast('Failed to load settings: ' + e, 'error');
      } finally {
        this.loading = false;
      }
    },

    async saveCompanySettings() {
      this.savingCompany = true;
      try {
        await API.saveSettings(this.settings);
        WBUtils.showToast('Settings saved', 'success');
      } catch (e) {
        WBUtils.showToast('Failed to save settings: ' + e, 'error');
      } finally {
        this.savingCompany = false;
      }
    },

    async addBranch() {
      if (!this.newBranch.name.trim()) {
        WBUtils.showToast('Branch name is required', 'error');
        return;
      }
      try {
        await API.createBranch({
          name: this.newBranch.name.trim(),
          address: this.newBranch.address ? this.newBranch.address.trim() : null,
          phone: this.newBranch.phone ? this.newBranch.phone.trim() : null,
        });
        this.newBranch = { name: '', address: '', phone: '' };
        this.branches = await API.getBranches();
        this.refreshTopbarBranches();
        WBUtils.showToast('Branch added', 'success');
      } catch (e) {
        WBUtils.showToast('Failed to add branch: ' + e, 'error');
      }
    },

    async deleteBranch(b) {
      const ok = await WBUtils.showConfirm(`Delete branch <strong>${b.name}</strong>?`, 'Delete');
      if (!ok) return;
      try {
        await API.deleteBranch(b.id);
        this.branches = await API.getBranches();
        this.refreshTopbarBranches();
        WBUtils.showToast('Branch deleted', 'success');
      } catch (e) {
        WBUtils.showToast('Failed to delete branch: ' + e, 'error');
      }
    },

    refreshTopbarBranches() {
      const sel = document.getElementById('branch-select');
      if (!sel) return;
      const cur = sel.value;
      sel.innerHTML = '';
      this.branches.forEach(br => {
        const opt = document.createElement('option');
        opt.value = br.id;
        opt.textContent = br.name;
        sel.appendChild(opt);
      });
      if (this.branches.some(br => String(br.id) === String(cur))) {
        sel.value = cur;
      }
    },

    async updatePin() {
      if (!this.pinForm.next || this.pinForm.next.length < 4) {
        WBUtils.showToast('New PIN must be at least 4 digits', 'error');
        return;
      }
      if (this.pinForm.next !== this.pinForm.confirm) {
        WBUtils.showToast('New PIN and confirmation do not match', 'error');
        return;
      }
      try {
        await API.setPin(this.pinForm.current, this.pinForm.next);
        this.pinForm = { current: '', next: '', confirm: '' };
        WBUtils.showToast('PIN updated', 'success');
      } catch (e) {
        WBUtils.showToast('Failed to update PIN: ' + e, 'error');
      }
    },

    async testConnection() {
      if (!this.settings.supabase_url.trim() || !this.settings.supabase_key.trim()) {
        WBUtils.showToast('Enter Supabase URL and Key first', 'error');
        return;
      }
      this.testingConn = true;
      try {
        await API.saveSettings(this.settings);
        const url = this.settings.supabase_url.trim().replace(/\/$/, '') + '/rest/v1/';
        const res = await fetch(url, {
          method: 'GET',
          headers: {
            apikey: this.settings.supabase_key.trim(),
            Authorization: 'Bearer ' + this.settings.supabase_key.trim(),
          },
        });
        if (res.ok || res.status === 404) {
          WBUtils.showToast('Supabase connection successful', 'success');
        } else {
          WBUtils.showToast(`Connection returned status ${res.status}`, 'error');
        }
      } catch (e) {
        WBUtils.showToast('Connection test failed: ' + e, 'error');
      } finally {
        this.testingConn = false;
      }
    },

    async syncNow() {
      this.syncing = true;
      try {
        await API.saveSettings(this.settings);
        const res = await API.syncNow();
        if (res && res.success === false) {
          WBUtils.showToast('Sync error: ' + (res.error || 'Unknown error'), 'error');
        } else {
          const ts = new Date().toLocaleString('en-IN');
          this.lastSyncTime = ts;
          localStorage.setItem('last_sync_time', ts);
          const count = res?.synced_count ?? 0;
          WBUtils.showToast(`Synced ${count} records`, 'success');
        }
      } catch (e) {
        WBUtils.showToast('Sync failed: ' + e, 'error');
      } finally {
        this.syncing = false;
      }
    },

    async exportBackup() {
      try {
        const res = await API.exportBackup();
        WBUtils.showToast(res ? `Backup exported: ${res}` : 'Backup exported', 'success');
      } catch (e) {
        WBUtils.showToast('Export failed: ' + e, 'error');
      }
    },

    async importBackup() {
      try {
        const selected = await window.__TAURI__.dialog.open({
          multiple: false,
          filters: [{ name: 'Database / Backup', extensions: ['db', 'sqlite', 'json', 'zip'] }],
        });
        if (!selected) return;
        const filePath = Array.isArray(selected) ? selected[0] : selected;
        if (!filePath) return;

        const ok = await WBUtils.showConfirm(
          'Importing a backup will replace current local data. Continue?',
          'Import'
        );
        if (!ok) return;

        await API.importBackup(filePath);
        WBUtils.showToast('Backup imported successfully', 'success');
        await this.init();
      } catch (e) {
        WBUtils.showToast('Import failed: ' + e, 'error');
      }
    },

    openClearDataModal() {
      this.clearPin = '';
      this.showClearModal = true;
    },

    async confirmClearAllData() {
      if (!this.clearPin) {
        WBUtils.showToast('Enter your PIN to confirm', 'error');
        return;
      }
      try {
        await API.clearAllData(this.clearPin);
        this.showClearModal = false;
        this.clearPin = '';
        WBUtils.showToast('All data cleared', 'success');
        await this.init();
      } catch (e) {
        WBUtils.showToast('Failed to clear data: ' + e, 'error');
      }
    },
  };
}

window.SettingsPage = SettingsPage;
