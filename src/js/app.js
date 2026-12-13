// app.js — WallBill  (router, auth, branch selector)

const App = (() => {

  const PAGES = ['dashboard', 'catalogue', 'quotations', 'invoice', 'sales', 'inventory', 'settings'];
  const NAV_ICONS = {
    dashboard:  '⊞',
    catalogue:  '◧',
    quotations: '▤',
    invoice:    '◻',
    sales:      '◈',
    inventory:  '◱',
    settings:   '⚙',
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
