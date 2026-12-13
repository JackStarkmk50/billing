// app.js — WallBill  (router, auth, branch selector)

const App = (() => {

  const PAGES = ['dashboard', 'catalogue', 'quotations', 'invoice', 'sales', 'inventory', 'settings'];
  const NAV_ICONS = {
    dashboard:  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/></svg>`,
    catalogue:  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg>`,
    quotations: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="8" y1="13" x2="16" y2="13"/><line x1="8" y1="17" x2="13" y2="17"/></svg>`,
    invoice:    `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 2v20l2-1 2 1 2-1 2 1 2-1 2 1 2-1 2 1V2l-2 1-2-1-2 1-2-1-2 1-2-1-2 1Z"/><path d="M8 7h8"/><path d="M8 11h8"/><path d="M8 15h5"/></svg>`,
    sales:      `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="20" x2="18" y2="10"/><line x1="12" y1="20" x2="12" y2="4"/><line x1="6" y1="20" x2="6" y2="14"/></svg>`,
    inventory:  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m7.5 4.27 9 5.15"/><path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z"/><path d="m3.3 7 8.7 5 8.7-5"/><path d="M12 22V12"/></svg>`,
    settings:   `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>`,
  };
  const NAV_LABELS = {
    dashboard:  'Dashboard',
    catalogue:  'Catalogue',
    quotations: 'Quotations',
    invoice:    'Invoice',
    sales:      'Sales',
    inventory:  'Inventory',
    settings:   'Settings',
  };

  let currentPage = null;
  let branches = [];
  let currentBranchId = null;
  let pinUnlocked = false;

  // ── Init ──────────────────────────────────────────────────
  async function init() {
    buildNav();
    buildToastContainer();

    // Load branches
    try {
      branches = await API.getBranches();
    } catch (e) {
      branches = [{ id: 1, name: 'HO' }, { id: 2, name: 'BO' }];
    }
    populateBranchSelector();

    currentBranchId = localStorage.getItem('selected_branch_id') || (branches[0]?.id ?? 'branch-ho');
    document.getElementById('branch-select').value = currentBranchId;

    // Show PIN screen
    showPinOverlay();
  }

  // ── PIN Overlay ───────────────────────────────────────────
  function showPinOverlay() {
    const overlay = document.getElementById('pin-overlay');
    const errorEl = overlay.querySelector('.pin-error');
    const dots = overlay.querySelectorAll('.pin-dot');
    const keys = overlay.querySelectorAll('.pin-key');
    let entered = '';

    function updateDots() {
      dots.forEach((d, i) => d.classList.toggle('filled', i < entered.length));
    }

    function clear() { entered = ''; updateDots(); }

    async function submit() {
      if (entered.length < 4) return;
      try {
        const ok = await API.verifyPin(entered);
        if (ok) {
          pinUnlocked = true;
          overlay.style.display = 'none';
          navigate('dashboard');
        } else {
          errorEl.textContent = 'Wrong PIN. Try again.';
          setTimeout(() => { errorEl.textContent = ''; }, 2000);
          clear();
        }
      } catch (e) {
        // If PIN is not set yet (first run), allow any 4-digit PIN
        if (String(e).includes('no pin') || String(e).includes('NotFound') || String(e).includes('pin_not_set')) {
          pinUnlocked = true;
          overlay.style.display = 'none';
          navigate('dashboard');
        } else {
          errorEl.textContent = 'Error checking PIN: ' + (e?.message || e);
          clear();
        }
      }
    }

    keys.forEach(key => {
      key.addEventListener('click', () => {
        const val = key.dataset.key;
        if (val === 'del') {
          entered = entered.slice(0, -1);
          updateDots();
          errorEl.textContent = '';
        } else if (val === 'ok') {
          submit();
        } else if (entered.length < 4) {
          entered += val;
          updateDots();
          if (entered.length === 4) submit();
        }
      });
    });

    document.addEventListener('keydown', function pinKeyHandler(e) {
      if (pinUnlocked) { document.removeEventListener('keydown', pinKeyHandler); return; }
      if (e.key >= '0' && e.key <= '9' && entered.length < 4) {
        entered += e.key; updateDots();
        if (entered.length === 4) submit();
      } else if (e.key === 'Backspace') {
        entered = entered.slice(0, -1); updateDots();
      } else if (e.key === 'Enter') {
        submit();
      }
    });
  }

  // ── Nav ───────────────────────────────────────────────────
  function buildNav() {
    const nav = document.getElementById('sidebar-nav');
    PAGES.forEach(page => {
      const item = document.createElement('div');
      item.className = 'nav-item';
      item.dataset.page = page;
      item.innerHTML = `<span class="nav-icon">${NAV_ICONS[page]}</span><span>${NAV_LABELS[page]}</span>`;
      item.addEventListener('click', () => navigate(page));
      nav.appendChild(item);
    });
  }

  function setActiveNav(page) {
    document.querySelectorAll('.nav-item').forEach(el => {
      el.classList.toggle('active', el.dataset.page === page);
    });
  }

  // ── Branch selector ───────────────────────────────────────
  function populateBranchSelector() {
    const sel = document.getElementById('branch-select');
    sel.innerHTML = '';
    branches.forEach(b => {
      const opt = document.createElement('option');
      opt.value = b.id;
      opt.textContent = b.name;
      sel.appendChild(opt);
    });
    sel.addEventListener('change', () => {
      currentBranchId = sel.value;
      localStorage.setItem('selected_branch_id', currentBranchId);
      // Re-render current page with new branch
      if (currentPage) navigate(currentPage);
    });
  }

  // ── Router ────────────────────────────────────────────────
  async function navigate(page) {
    if (!PAGES.includes(page)) return;
    currentPage = page;
    setActiveNav(page);

    const main = document.getElementById('main');
    main.innerHTML = '<div class="loading">Loading…</div>';

    try {
      const res = await fetch(`pages/${page}.html`);
      if (!res.ok) throw new Error('Page not found');
      const html = await res.text();
      main.innerHTML = html;

      // Run page init if defined
      if (window[`init_${page}`]) {
        await window[`init_${page}`]({ branchId: currentBranchId });
      }

      // Init Alpine only if MutationObserver hasn't already initialized it
      if (window.Alpine && main.firstElementChild && !main.firstElementChild._x_dataStack) {
        Alpine.initTree(main);
      }
    } catch (e) {
      main.innerHTML = `<div class="page"><p style="color:var(--danger)">Failed to load page: ${page}. ${e.message}</p></div>`;
    }
  }

  // ── Toast container ───────────────────────────────────────
  function buildToastContainer() {
    if (!document.getElementById('toast-container')) {
      const c = document.createElement('div');
      c.id = 'toast-container';
      document.body.appendChild(c);
    }
  }

  // ── Public ────────────────────────────────────────────────
  return {
    init,
    navigate,
    getBranches: () => branches,
    getCurrentBranchId: () => currentBranchId,
  };

})();

document.addEventListener('DOMContentLoaded', App.init);
window.App = App;
