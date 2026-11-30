// utils.js — WallBill

/**
 * Format a number as Indian currency (₹)
 * @param {number} amount
 * @returns {string}
 */
function formatCurrency(amount) {
  if (amount == null || isNaN(amount)) return '₹0';
  return '₹' + Number(amount).toLocaleString('en-IN', { maximumFractionDigits: 2 });
}

/**
 * Format a date string/Date to DD/MM/YY
 * @param {string|Date} d
 * @returns {string}
 */
function formatDate(d) {
  if (!d) return '';
  const dt = typeof d === 'string' ? new Date(d) : d;
  if (isNaN(dt)) return d;
  const dd = String(dt.getDate()).padStart(2, '0');
  const mm = String(dt.getMonth() + 1).padStart(2, '0');
  const yy = String(dt.getFullYear()).slice(-2);
  return `${dd}/${mm}/${yy}`;
}

/**
 * Format a date to YYYY-MM-DD for <input type="date">
 * @param {string|Date} d
 * @returns {string}
 */
function formatDateInput(d) {
  if (!d) return '';
  const dt = typeof d === 'string' ? new Date(d) : d;
  if (isNaN(dt)) return '';
  return dt.toISOString().slice(0, 10);
}

/**
 * Today as YYYY-MM-DD
 */
function todayISO() {
  return new Date().toISOString().slice(0, 10);
}

/**
 * Show a toast notification
 * @param {string} message
 * @param {'success'|'error'|'info'} type
 */
function showToast(message, type = 'info') {
  const container = document.getElementById('toast-container');
  if (!container) return;

  const toast = document.createElement('div');
  toast.className = `toast ${type}`;
  toast.textContent = message;
  container.appendChild(toast);

  setTimeout(() => {
    toast.style.opacity = '0';
    toast.style.transition = 'opacity 0.3s';
    setTimeout(() => toast.remove(), 350);
  }, 3000);
}

/**
 * Show a confirm modal — returns a Promise<boolean>
 * @param {string} message
 * @param {string} [confirmLabel]
 */
function showConfirm(message, confirmLabel = 'Confirm') {
  return new Promise(resolve => {
    const backdrop = document.createElement('div');
    backdrop.className = 'modal-backdrop';
    backdrop.innerHTML = `
      <div class="modal" style="max-width:380px">
        <div class="modal-header"><h2>Confirm</h2></div>
        <div class="modal-body"><p style="line-height:1.6">${message}</p></div>
        <div class="modal-footer">
          <button class="btn btn-secondary" id="confirm-cancel">Cancel</button>
          <button class="btn btn-danger" id="confirm-ok">${confirmLabel}</button>
        </div>
      </div>`;
    document.body.appendChild(backdrop);
    backdrop.querySelector('#confirm-cancel').onclick = () => { backdrop.remove(); resolve(false); };
    backdrop.querySelector('#confirm-ok').onclick = () => { backdrop.remove(); resolve(true); };
  });
}

/**
 * Debounce a function
 */
function debounce(fn, delay) {
  let timer;
  return (...args) => { clearTimeout(timer); timer = setTimeout(() => fn(...args), delay); };
}

/**
 * Parse a number safely from a string/number input
 */
function parseNum(v) {
  const n = parseFloat(String(v).replace(/[^0-9.-]/g, ''));
  return isNaN(n) ? 0 : n;
}

/**
 * Short number format: 1200000 → ₹12L, 85000 → ₹85K
 */
function formatShort(n) {
  if (n >= 100000) return '₹' + (n / 100000).toFixed(1).replace(/\.0$/, '') + 'L';
  if (n >= 1000) return '₹' + (n / 1000).toFixed(0) + 'K';
  return formatCurrency(n);
}

// Export to global scope (no module system in Tauri WebView)
window.WBUtils = { formatCurrency, formatDate, formatDateInput, todayISO, showToast, showConfirm, debounce, parseNum, formatShort };
