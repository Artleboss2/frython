/* Frython — interactions du site (sans dépendance externe) */
(function () {
  "use strict";

  const $ = (sel, root = document) => root.querySelector(sel);
  const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));
  const reduceMotion = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const rootPrefix = window.FRYTHON_ROOT || "";
  const fin = (url) => (/^(https?:|mailto:|tel:)/.test(url) ? url : rootPrefix + url);

  /* ---------- Toast ---------- */
  let toastTimer = null;
  function toast(message) {
    const el = $("#toast");
    if (!el) return;
    el.textContent = message;
    el.classList.add("is-visible");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove("is-visible"), 2400);
  }

  window.frythonToast = toast;

  /* Piège de focus simple pour les modales (Tab / Maj+Tab). */
  function trapFocus(container, e) {
    if (e.key !== "Tab") return;
    const items = $$('a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])', container).filter((el) => el.getClientRects().length > 0);
    if (!items.length) return;
    const first = items[0];
    const last = items[items.length - 1];
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  }

  /* ---------- Presse-papiers ---------- */
  async function copyText(text) {
    try {
      if (navigator.clipboard && window.isSecureContext) {
        await navigator.clipboard.writeText(text);
      } else {
        const ta = document.createElement("textarea");
        ta.value = text;
        ta.setAttribute("readonly", "");
        ta.style.position = "fixed";
        ta.style.opacity = "0";
        document.body.appendChild(ta);
        ta.select();
        document.execCommand("copy");
        ta.remove();
      }
      return true;
    } catch (e) {
      return false;
    }
  }

  /* ---------- En-tête ---------- */
  const header = $("#site-header");
  const onScroll = () => {
    if (header) header.classList.toggle("is-scrolled", window.scrollY > 12);
  };
  onScroll();
  window.addEventListener("scroll", onScroll, { passive: true });

  const mobileToggle = $(".mobile-toggle");
  const mainNav = $("#main-nav");
  if (mobileToggle && mainNav) {
    mobileToggle.addEventListener("click", () => {
      const open = mainNav.classList.toggle("is-open");
      mobileToggle.setAttribute("aria-expanded", String(open));
    });
    $$("a", mainNav).forEach((a) =>
      a.addEventListener("click", () => {
        mainNav.classList.remove("is-open");
        mobileToggle.setAttribute("aria-expanded", "false");
      })
    );
  }

  document.addEventListener("click", (e) => {
    if (!(e.target instanceof Element)) return;
    const details = $(".version-menu[open]");
    if (details && !details.contains(e.target)) details.removeAttribute("open");
  });

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      const details = $(".version-menu[open]");
      if (details) details.removeAttribute("open");
    }
  });

  /* ---------- Compteur d'étoiles GitHub ---------- */
  const starEls = $$("[data-gh-stars]");
  if (starEls.length) {
    const cached = sessionStorage.getItem("frython_stars");
    const applyStars = (n) => {
      if (typeof n !== "number") return;
      starEls.forEach((el) => {
        el.textContent = n >= 1000 ? (n / 1000).toFixed(1).replace(".", ",") + " k" : String(n);
        el.setAttribute("aria-label", n + " étoiles sur GitHub");
      });
    };
    if (cached && !Number.isNaN(Number(cached))) applyStars(Number(cached));
    fetch("https://api.github.com/repos/Artleboss2/frython", { headers: { Accept: "application/vnd.github+json" } })
      .then((r) => (r.ok ? r.json() : null))
      .then((data) => {
        if (data && typeof data.stargazers_count === "number") {
          applyStars(data.stargazers_count);
          try {
            sessionStorage.setItem("frython_stars", String(data.stargazers_count));
          } catch (e) {}
        }
      })
      .catch(() => {});
  }

  /* ---------- Révélation au défilement ---------- */
  const revealEls = $$(".reveal");
  $$("[data-reveal-group]").forEach((group) => {
    $$(".reveal", group).forEach((el, i) => el.style.setProperty("--reveal-delay", Math.min(i, 7) * 75 + "ms"));
  });
  if (reduceMotion || !("IntersectionObserver" in window)) {
    revealEls.forEach((el) => el.classList.add("is-visible"));
  } else {
    const io = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("is-visible");
            io.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.15, rootMargin: "0px 0px -36px 0px" }
    );
    revealEls.forEach((el) => io.observe(el));
    if (document.visibilityState === "hidden") {
      revealEls.forEach((el) => {
        const r = el.getBoundingClientRect();
        if (r.top < window.innerHeight && r.bottom > 0) el.classList.add("is-visible");
      });
    }
  }

  /* ---------- Lueur de curseur sur les cartes ---------- */
  const finePointer = window.matchMedia && window.matchMedia("(hover: hover) and (pointer: fine)").matches;
  if (finePointer && !reduceMotion) {
    $$(".spotlight-card").forEach((card) => {
      let raf = null;
      let mx = 0;
      let my = 0;
      const apply = () => {
        card.style.setProperty("--mx", mx + "px");
        card.style.setProperty("--my", my + "px");
        raf = null;
      };
      card.addEventListener("pointermove", (e) => {
        const r = card.getBoundingClientRect();
        mx = e.clientX - r.left;
        my = e.clientY - r.top;
        if (!raf) raf = requestAnimationFrame(apply);
      });
    });

    /* ---------- Boutons magnétiques ---------- */
    $$(".magnetic").forEach((btn) => {
      let raf = null;
      let tx = 0;
      let ty = 0;
      const apply = () => {
        btn.style.transform = "translate(" + tx.toFixed(2) + "px," + ty.toFixed(2) + "px)";
        raf = null;
      };
      btn.addEventListener("pointermove", (e) => {
        const r = btn.getBoundingClientRect();
        tx = ((e.clientX - (r.left + r.width / 2)) / (r.width / 2)) * 3;
        ty = ((e.clientY - (r.top + r.height / 2)) / (r.height / 2)) * 3;
        if (!raf) raf = requestAnimationFrame(apply);
      });
      btn.addEventListener("pointerleave", () => {
        btn.style.transform = "";
      });
    });
  }

  /* ---------- Onglets partagés (pilule glissante + fondu) ---------- */
  function initTabScope(scope) {
    const tabs = $("[data-tabs]", scope);
    if (!tabs) return;
    const buttons = $$(".tab-btn", tabs);
    const pill = $(".tabs-pill", tabs);
    const panels = $$("[data-tab-panel-id]", scope);
    const movePill = (btn) => {
      if (!pill || !btn) return;
      pill.style.width = btn.offsetWidth + "px";
      pill.style.transform = "translateX(" + btn.offsetLeft + "px)";
    };
    const activate = (btn, focus) => {
      buttons.forEach((b) => {
        const on = b === btn;
        b.classList.toggle("is-active", on);
        b.setAttribute("aria-selected", String(on));
        b.tabIndex = on ? 0 : -1;
      });
      panels.forEach((p) => p.classList.toggle("is-active", p.dataset.tabPanelId === btn.dataset.tabPanel));
      movePill(btn);
      if (focus) btn.focus();
      if (scope.__onTab) scope.__onTab(btn.dataset.tabPanel);
    };
    buttons.forEach((btn, idx) => {
      btn.addEventListener("click", () => activate(btn, false));
      btn.addEventListener("keydown", (e) => {
        if (e.key !== "ArrowRight" && e.key !== "ArrowLeft" && e.key !== "Home" && e.key !== "End") return;
        e.preventDefault();
        let next = idx;
        if (e.key === "ArrowRight") next = (idx + 1) % buttons.length;
        if (e.key === "ArrowLeft") next = (idx - 1 + buttons.length) % buttons.length;
        if (e.key === "Home") next = 0;
        if (e.key === "End") next = buttons.length - 1;
        activate(buttons[next], true);
      });
    });
    scope.__activateTab = activate;
    const initial = buttons.find((b) => b.classList.contains("is-active")) || buttons[0];
    if (initial) activate(initial, false);
    const refresh = () => movePill(buttons.find((b) => b.classList.contains("is-active")));
    window.addEventListener("resize", refresh);
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(refresh).catch(() => {});
    scope.__refreshTabs = refresh;
  }
  $$("[data-tabs-scope]").forEach(initTabScope);

  /* ---------- Boutons copier ---------- */
  document.addEventListener("click", async (e) => {
    const btn = e.target instanceof Element ? e.target.closest("[data-copy]") : null;
    if (!btn) return;
    let text = btn.getAttribute("data-copy");
    if (text === null || text === "" || text === "true") {
      const block = btn.closest(".code-block, .command-row, .install-box");
      const code = block ? $("code", block) : null;
      if (code) {
        const clone = code.cloneNode(true);
        clone.querySelectorAll(".cmd-prompt").forEach((p) => p.remove());
        text = clone.textContent.trim();
      } else {
        text = "";
      }
    }
    const ok = await copyText(text);
    if (ok) {
      toast("Copié dans le presse-papiers");
      const original = btn.innerHTML;
      btn.classList.add("is-copied");
      if (btn.classList.contains("copy-btn")) btn.textContent = "Copié !";
      setTimeout(() => {
        btn.classList.remove("is-copied");
        if (btn.classList.contains("copy-btn")) btn.innerHTML = original;
      }, 1600);
    } else {
      toast("Impossible de copier automatiquement");
    }
  });

  /* ---------- Bouton « Essayer » : ouvre le code Frython dans le Playground ---------- */
  function encodePlaygroundCode(text) {
    const bytes = new TextEncoder().encode(text);
    let bin = "";
    bytes.forEach((b) => (bin += String.fromCharCode(b)));
    return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  }
  // Le Playground n'exécute qu'un sous-ensemble : on masque le bouton pour le reste.
  const HORS_PLAYGROUND = /\b(classe|class|essayer|try|sauf|except|enfin|finally|lever|raise|lambda|rendement|yield|asynchrone|async|attendre|await|avec|with|importer|import|ouvrir|open|global|nonlocal|dictionnaire|dict|ensemble|set|fichiers|image|random|math|temps|systeme|os|sys)\b|parallelisme\.(?!nb_coeurs)|empreintes\.(?!sha256)/;
  $$(".code-block pre code.language-frython").forEach((code) => {
    const block = code.closest(".code-block");
    const head = block ? $(".code-head", block) : null;
    if (!head || $(".try-btn", head)) return;
    const text = code.textContent.trim();
    if (!text || HORS_PLAYGROUND.test(text)) return;
    const link = document.createElement("a");
    link.className = "try-btn";
    link.href = rootPrefix + "playground/#code=" + encodePlaygroundCode(text);
    link.title = "Essayer dans le Playground (sous-ensemble : sans classes, exceptions, fichiers ni images)";
    link.innerHTML = '<svg viewBox="0 0 24 24" width="11" height="11" fill="currentColor" aria-hidden="true"><path d="m8 5 11 7-11 7z"/></svg> Essayer';
    const copyBtn = $(".copy-btn", head);
    if (copyBtn) head.insertBefore(link, copyBtn);
    else head.appendChild(link);
  });

  /* ---------- Coloration Frython côté client (démo Hero) ---------- */
  const FR_KW = new Set(
    "si sinonsi sinon tantque pour dans déf retourner classe essayer sauf enfin finalement lever affirmer importer de comme et ou non est lambda passer casser continuer supprimer global nonlocal avec async await yield Vrai Faux Rien True False None if elif else while in def return class try except finally raise assert import from as and or not is del pass break continue".split(" ")
  );
  const FR_BI = new Set(
    "afficher saisir longueur intervalle liste dictionnaire ensemble tuple chaine entier decimal type trier somme maximum minimum mapper filtrer enumerer zipper ouvrir arrondir absolu print len range list dict set tuple str int float sorted sum max min open abs".split(" ")
  );
  function escapeHtml(s) {
    return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  }
  function highlightFrython(code) {
    const re = /(#[^\n]*)|("(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|f"(?:\\.|[^"\\])*"|f'(?:\\.|[^'\\])*')|(\b\d+(?:\.\d+)?\b)|([A-Za-zÀ-ÿ_][\wÀ-ÿ]*)/g;
    let out = "";
    let last = 0;
    let m;
    while ((m = re.exec(code))) {
      out += escapeHtml(code.slice(last, m.index));
      const tok = m[0];
      if (m[1]) out += '<span class="tok-com">' + escapeHtml(tok) + "</span>";
      else if (m[2]) out += '<span class="tok-str">' + escapeHtml(tok) + "</span>";
      else if (m[3]) out += '<span class="tok-num">' + escapeHtml(tok) + "</span>";
      else {
        const next = code.slice(re.lastIndex).match(/^\s*\(/);
        if (FR_KW.has(tok)) out += '<span class="tok-kw">' + escapeHtml(tok) + "</span>";
        else if (FR_BI.has(tok)) out += '<span class="tok-fn">' + escapeHtml(tok) + "</span>";
        else if (next) out += '<span class="tok-fn">' + escapeHtml(tok) + "</span>";
        else out += escapeHtml(tok);
      }
      last = re.lastIndex;
    }
    out += escapeHtml(code.slice(last));
    return out;
  }

  /* ---------- Démo Hero : frappe de code + terminal ---------- */
  const hero = $("[data-hero-demo]");
  if (hero && window.FRYTHON_HERO) {
    const examples = window.FRYTHON_HERO.examples || {};
    const order = window.FRYTHON_HERO.order || Object.keys(examples);
    const codeEl = $("#hero-code", hero);
    const gutterEl = $("#hero-gutter", hero);
    const cursorEl = $("#hero-cursor", hero);
    const terminalEl = $("#hero-terminal", hero);
    const outputEl = $("#hero-output", hero);
    const fileEl = $("#hero-run-file", hero);
    const cmdFileEl = $("#hero-command-file", hero);
    const metaEl = $("#hero-meta", hero);
    const tabs = $$("[data-hero-tab]", hero);
    const replay = $("#hero-replay", hero);
    let runId = 0;
    let current = order[0];
    let timer = null;

    const renderGutter = (code) => {
      const n = code.split("\n").length;
      if (gutterEl) gutterEl.textContent = Array.from({ length: n }, (_, i) => i + 1).join("\n") + "\n";
    };

    const showStatic = (key) => {
      const ex = examples[key];
      if (!ex) return;
      if (fileEl) fileEl.textContent = ex.file || "programme.fy";
      if (cmdFileEl) cmdFileEl.textContent = ex.file || "programme.fy";
      if (codeEl) codeEl.innerHTML = highlightFrython(ex.code);
      if (cursorEl) cursorEl.style.display = "none";
      renderGutter(ex.code);
      if (terminalEl) terminalEl.classList.remove("is-pending");
      if (outputEl) outputEl.textContent = ex.output;
      if (metaEl) metaEl.innerHTML = ex.meta || "";
      tabs.forEach((t) => {
        const on = t.dataset.heroTab === key;
        t.classList.toggle("is-active", on);
        t.setAttribute("aria-selected", String(on));
      });
    };

    const run = (key, animate) => {
      const ex = examples[key];
      if (!ex) return;
      current = key;
      runId += 1;
      const myRun = runId;
      clearTimeout(timer);
      tabs.forEach((t) => {
        const on = t.dataset.heroTab === key;
        t.classList.toggle("is-active", on);
        t.setAttribute("aria-selected", String(on));
      });
      if (fileEl) fileEl.textContent = ex.file || "programme.fy";
      if (cmdFileEl) cmdFileEl.textContent = ex.file || "programme.fy";
      if (metaEl) metaEl.innerHTML = ex.meta || "";
      if (!animate || reduceMotion) {
        showStatic(key);
        return;
      }
      if (codeEl) codeEl.textContent = "";
      if (cursorEl) cursorEl.style.display = "inline-block";
      if (outputEl) outputEl.textContent = "";
      if (terminalEl) terminalEl.classList.add("is-pending");
      if (gutterEl) gutterEl.textContent = "1\n";
      const code = ex.code;
      let i = 0;
      const step = () => {
        if (myRun !== runId) return;
        if (i >= code.length) {
          if (codeEl) codeEl.innerHTML = highlightFrython(code);
          renderGutter(code);
          if (cursorEl) cursorEl.style.display = "none";
          if (terminalEl) terminalEl.classList.remove("is-pending");
          const lines = String(ex.output).split("\n");
          let li = 0;
          const typeLines = () => {
            if (myRun !== runId) return;
            if (li >= lines.length) return;
            if (outputEl) outputEl.textContent += (li > 0 ? "\n" : "") + lines[li];
            li += 1;
            timer = setTimeout(typeLines, 95);
          };
          timer = setTimeout(typeLines, 180);
          return;
        }
        i = Math.min(code.length, i + 2);
        if (codeEl) codeEl.textContent = code.slice(0, i);
        renderGutter(code.slice(0, i));
        timer = setTimeout(step, 12);
      };
      timer = setTimeout(step, 260);
    };

    tabs.forEach((t) => t.addEventListener("click", () => run(t.dataset.heroTab, true)));
    if (replay) replay.addEventListener("click", () => run(current, true));
    const start = () => run(current, true);
    if (!reduceMotion && "IntersectionObserver" in window) {
      const seen = new IntersectionObserver(
        (entries) => {
          entries.forEach((entry) => {
            if (entry.isIntersecting) {
              seen.disconnect();
              timer = setTimeout(start, 320);
            }
          });
        },
        { threshold: 0.2 }
      );
      seen.observe(hero);
    } else {
      showStatic(current);
    }
  }

  /* ---------- Barres de benchmarks animées à l'affichage ---------- */
  const benchShells = $$(".bench-shell");
  if (benchShells.length) {
    if (reduceMotion || !("IntersectionObserver" in window)) {
      benchShells.forEach((el) => el.classList.add("is-live"));
    } else {
      const bo = new IntersectionObserver(
        (entries) => {
          entries.forEach((entry) => {
            if (entry.isIntersecting) {
              entry.target.classList.add("is-live");
              bo.unobserve(entry.target);
            }
          });
        },
        { threshold: 0.2 }
      );
      benchShells.forEach((el) => bo.observe(el));
    }
  }

  /* ---------- Recherche globale (Ctrl+K) ---------- */
  const searchModal = $("#search-modal");
  const searchInput = $("#search-input");
  const searchResults = $("#search-results");
  const searchIndex = Array.isArray(window.FRYTHON_SEARCH) ? window.FRYTHON_SEARCH : [];
  let searchFilter = "all";
  let selectedResult = 0;
  let currentResults = [];
  let searchReturnFocus = null;

  const normalize = (s) =>
    String(s || "")
      .toLowerCase()
      .normalize("NFD")
      .replace(/[\u0300-\u036f]/g, "");

  const catLabel = { home: "Accueil", docs: "Docs", download: "Télécharger", playground: "Playground", packages: "Packages", community: "Communauté", blog: "Blog", legal: "Légal" };

  function renderSearch() {
    if (!searchResults) return;
    const q = normalize(searchInput ? searchInput.value.trim() : "");
    const terms = q.split(/\s+/).filter(Boolean);
    let list = searchIndex.filter((item) => {
      if (searchFilter !== "all" && item.group !== searchFilter) return false;
      if (!terms.length) return true;
      const hay = normalize([item.title, item.page, item.desc, item.body, String(item.tags || "")].join(" "));
      return terms.every((t) => hay.includes(t));
    });
    if (q) {
      list = list
        .map((item) => {
          const title = normalize(item.title);
          let score = 0;
          terms.forEach((t) => {
            if (title.includes(t)) score += 6;
            if (title.startsWith(t)) score += 4;
            if (normalize(item.tags || "").includes(t)) score += 2;
          });
          return { item, score };
        })
        .sort((a, b) => b.score - a.score)
        .map((x) => x.item);
    }
    list = list.slice(0, 24);
    currentResults = list;
    if (selectedResult >= list.length) selectedResult = 0;
    searchResults.innerHTML = "";
    if (!list.length) {
      const empty = document.createElement("div");
      empty.className = "search-empty";
      empty.textContent = "Aucun résultat. Essayez « regex », « paquets », « benchmarks » ou « installation ».";
      searchResults.appendChild(empty);
      return;
    }
    list.forEach((item, idx) => {
      const a = document.createElement("a");
      a.className = "search-result" + (idx === selectedResult ? " is-selected" : "");
      a.href = fin(item.url);
      a.setAttribute("role", "option");
      a.dataset.idx = String(idx);
      const icon = document.createElement("span");
      icon.className = "sr-icon";
      icon.textContent = (catLabel[item.group] || item.group || "?").slice(0, 2);
      const box = document.createElement("div");
      const page = document.createElement("span");
      page.className = "sr-page";
      page.textContent = item.page;
      const title = document.createElement("strong");
      title.textContent = item.title;
      const desc = document.createElement("p");
      desc.textContent = item.desc;
      box.append(page, title, desc);
      a.append(icon, box);
      a.addEventListener("click", closeSearch);
      searchResults.appendChild(a);
    });
  }

  function updateSelected(scroll) {
    $$(".search-result", searchResults).forEach((el, i) => {
      el.classList.toggle("is-selected", i === selectedResult);
      if (i === selectedResult && scroll) el.scrollIntoView({ block: "nearest" });
    });
  }

  function openSearch() {
    if (!searchModal) return;
    searchReturnFocus = document.activeElement;
    searchModal.hidden = false;
    document.body.classList.add("no-scroll");
    selectedResult = 0;
    renderSearch();
    setTimeout(() => searchInput && searchInput.focus(), 30);
  }
  function closeSearch() {
    if (!searchModal || searchModal.hidden) return;
    searchModal.hidden = true;
    document.body.classList.remove("no-scroll");
    if (searchReturnFocus && typeof searchReturnFocus.focus === "function") searchReturnFocus.focus();
    searchReturnFocus = null;
  }
  $$("[data-search-open]").forEach((b) =>
    b.addEventListener("click", (e) => {
      e.preventDefault();
      openSearch();
    })
  );
  if (searchModal) {
    searchModal.addEventListener("click", (e) => {
      if (e.target === searchModal) closeSearch();
    });
    searchModal.addEventListener("keydown", (e) => {
      if (e.key === "Escape") {
        e.preventDefault();
        closeSearch();
      } else {
        trapFocus(searchModal, e);
      }
    });
    $$("[data-search-close]", searchModal).forEach((b) => b.addEventListener("click", closeSearch));
    $$("[data-search-filter]", searchModal).forEach((b) =>
      b.addEventListener("click", () => {
        searchFilter = b.dataset.searchFilter;
        $$("[data-search-filter]", searchModal).forEach((x) => x.classList.toggle("is-active", x === b));
        selectedResult = 0;
        renderSearch();
      })
    );
    if (searchInput) {
      searchInput.addEventListener("input", () => {
        selectedResult = 0;
        renderSearch();
      });
      searchInput.addEventListener("keydown", (e) => {
        if (e.key === "ArrowDown") {
          e.preventDefault();
          if (currentResults.length) {
            selectedResult = (selectedResult + 1) % currentResults.length;
            updateSelected(true);
          }
        } else if (e.key === "ArrowUp") {
          e.preventDefault();
          if (currentResults.length) {
            selectedResult = (selectedResult - 1 + currentResults.length) % currentResults.length;
            updateSelected(true);
          }
        } else if (e.key === "Enter") {
          e.preventDefault();
          const item = currentResults[selectedResult];
          if (item) window.location.href = fin(item.url);
        }
      });
    }
  }
  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      if (searchModal && !searchModal.hidden) closeSearch();
      else openSearch();
    } else if (e.key === "Escape" && searchModal && !searchModal.hidden) {
      closeSearch();
    }
  });

  /* ---------- Préférences & cookies (localStorage uniquement) ---------- */
  const PREFS_KEY = "frython_prefs";
  const prefsModal = $("#prefs-modal");
  function readPrefs() {
    try {
      const p = JSON.parse(localStorage.getItem(PREFS_KEY) || "null");
      return p && typeof p === "object" ? { preferences: p.preferences !== false, analytics: false } : { preferences: true, analytics: false };
    } catch (e) {
      return { preferences: true, analytics: false };
    }
  }
  function prefsAllowed() {
    return readPrefs().preferences;
  }
  let prefsReturnFocus = null;
  function openPrefs() {
    if (!prefsModal) return;
    prefsReturnFocus = document.activeElement;
    const p = readPrefs();
    const chkPref = $("#pref-preferences", prefsModal);
    const chkAna = $("#pref-analytics", prefsModal);
    if (chkPref) chkPref.checked = p.preferences;
    if (chkAna) chkAna.checked = false;
    prefsModal.hidden = false;
    document.body.classList.add("no-scroll");
    if (chkPref) chkPref.focus();
  }
  function closePrefs() {
    if (!prefsModal || prefsModal.hidden) return;
    prefsModal.hidden = true;
    document.body.classList.remove("no-scroll");
    if (prefsReturnFocus && typeof prefsReturnFocus.focus === "function") prefsReturnFocus.focus();
    prefsReturnFocus = null;
  }
  $$("[data-prefs-open]").forEach((b) =>
    b.addEventListener("click", (e) => {
      e.preventDefault();
      openPrefs();
    })
  );
  if (prefsModal) {
    prefsModal.addEventListener("click", (e) => {
      if (e.target === prefsModal) closePrefs();
    });
    prefsModal.addEventListener("keydown", (e) => {
      if (e.key === "Escape") {
        e.preventDefault();
        closePrefs();
      } else {
        trapFocus(prefsModal, e);
      }
    });
    $$("[data-prefs-close]", prefsModal).forEach((b) => b.addEventListener("click", closePrefs));
    const saveBtn = $("#prefs-save", prefsModal);
    if (saveBtn) {
      saveBtn.addEventListener("click", () => {
        const p = { preferences: $("#pref-preferences", prefsModal)?.checked !== false, analytics: false };
        try {
          localStorage.setItem(PREFS_KEY, JSON.stringify(p));
          if (!p.preferences) {
            localStorage.removeItem("frython_os");
            localStorage.removeItem("frython_playground_code");
          }
        } catch (e) {}
        closePrefs();
        toast("Préférences enregistrées");
      });
    }
    const clearBtn = $("#prefs-clear", prefsModal);
    if (clearBtn) {
      clearBtn.addEventListener("click", () => {
        try {
          localStorage.removeItem(PREFS_KEY);
          localStorage.removeItem("frython_os");
          localStorage.removeItem("frython_playground_code");
        } catch (e) {}
        closePrefs();
        toast("Préférences effacées");
      });
    }
  }

  /* ---------- Détection OS & préférence de téléchargement ---------- */
  const detectOS = () => {
    const ua = navigator.userAgentData && navigator.userAgentData.platform ? navigator.userAgentData.platform : navigator.platform || navigator.userAgent || "";
    const s = ua.toLowerCase();
    if (s.includes("win")) return "windows";
    if (s.includes("mac") || s.includes("iphone") || s.includes("ipad")) return "macos";
    if (s.includes("linux") || s.includes("android") || s.includes("cros")) return "linux";
    return "";
  };
  const detectArch = async () => {
    try {
      if (navigator.userAgentData && typeof navigator.userAgentData.getHighEntropyValues === "function") {
        const v = await navigator.userAgentData.getHighEntropyValues(["architecture", "bitness"]);
        if (v.architecture === "arm") return v.bitness === "64" ? "ARM64" : v.bitness === "32" ? "ARM 32 bits" : "ARM";
        if (v.architecture === "x86") return v.bitness === "64" ? "x86_64" : v.bitness === "32" ? "x86 (32 bits)" : "x86";
      }
    } catch (e) {}
    const s = (navigator.userAgent || "") + " " + (navigator.platform || "");
    if (/arm64|aarch64|armv8/i.test(s)) return "ARM64";
    if (/x86_64|win64|wow64|amd64|x64|intel mac/i.test(s)) return "x86_64";
    if (/i[3-6]86|x86\b/i.test(s)) return "x86 (32 bits)";
    return "non exposée par ce navigateur";
  };
  const osLabel = { windows: "Windows", macos: "macOS", linux: "Linux" };
  let savedOS = null;
  try {
    savedOS = prefsAllowed() ? localStorage.getItem("frython_os") : null;
  } catch (e) {}
  const detected = detectOS();
  const activeOS = savedOS && osLabel[savedOS] ? savedOS : detected || "windows";
  $$("[data-detect-os]").forEach((el) => {
    el.textContent = osLabel[detected] || "non détecté";
  });
  detectArch().then((arch) => $$("[data-detect-arch]").forEach((el) => (el.textContent = arch)));
  const initialOsTab = document.querySelector('[data-os-tab="' + activeOS + '"]');
  if (initialOsTab) {
    const osScope = initialOsTab.closest("[data-tabs-scope]");
    if (osScope && osScope.__activateTab) osScope.__activateTab(initialOsTab, false);
  }
  $$("[data-os-tab]").forEach((btn) => {
    btn.addEventListener("click", () => {
      if (!osLabel[btn.dataset.osTab]) return;
      try {
        if (prefsAllowed()) localStorage.setItem("frython_os", btn.dataset.osTab);
      } catch (e) {}
    });
  });

  /* ---------- Filtres et recherche du registre de paquets ---------- */
  const pkgSearch = $("[data-pkg-search]");

  function applyPkgFilters() {
    const cards = $$("[data-pkg-card]");
    const activeFilter = $("[data-pkg-filter].is-active");
    const cat = activeFilter ? activeFilter.dataset.pkgFilter : "all";
    const q = pkgSearch ? normalize(pkgSearch.value.trim()) : "";
    let shown = 0;
    cards.forEach((card) => {
      const okCat = cat === "all" || (card.dataset.category || "").split(" ").includes(cat);
      const okQ = !q || normalize(card.dataset.search || card.textContent).includes(q);
      card.hidden = !(okCat && okQ);
      if (!card.hidden) shown += 1;
    });
    const empty = $("[data-pkg-empty]");
    if (empty) empty.hidden = shown > 0 || !!$(".pkg-live-message");
  }
  window.FrythonFiltrerPaquets = applyPkgFilters;

  /* ---------- Filtres génériques (blog, packages) ---------- */
  function initFilterGroup(filterSel, itemSel) {
    const buttons = $$(filterSel);
    if (!buttons.length) return;
    buttons.forEach((btn) => {
      btn.addEventListener("click", () => {
        const cat = btn.dataset.filter || btn.dataset.postFilter || btn.dataset.pkgFilter || "all";
        buttons.forEach((b) => b.classList.toggle("is-active", b === btn));
        if (filterSel === "[data-pkg-filter]") {
          applyPkgFilters();
          return;
        }
        $$(itemSel).forEach((item) => {
          item.hidden = !(cat === "all" || (item.dataset.category || "").split(" ").includes(cat));
        });
      });
    });
  }
  initFilterGroup("[data-post-filter]", "[data-post-card]");
  initFilterGroup("[data-pkg-filter]", "[data-pkg-card]");

  if (pkgSearch) {
    pkgSearch.addEventListener("input", applyPkgFilters);
  }

  /* ---------- Modale de détail d'un paquet ---------- */
  const pkgModal = $("#pkg-modal");
  if (pkgModal && window.FRYTHON_PACKAGES) {
    const body = $("#pkg-modal-body", pkgModal);
    let pkgReturnFocus = null;
    const openPkg = (id) => {
      const p = window.FRYTHON_PACKAGES[id];
      if (!p || !body) return;
      pkgReturnFocus = document.activeElement;
      const list = (arr) => "<ul>" + arr.map((x) => "<li>" + x + "</li>").join("") + "</ul>";
      body.innerHTML =
        '<span class="badge">' + p.badge + "</span>" +
        "<h2>" + p.name + "</h2>" +
        '<p class="muted" style="font-size:.88rem">' + p.summary + "</p>" +
        '<div class="pkg-detail-grid">' +
        '<div class="pkg-detail-stat"><small>Version</small><span>' + p.version + "</span></div>" +
        '<div class="pkg-detail-stat"><small>Licence</small><span>' + p.license + "</span></div>" +
        '<div class="pkg-detail-stat"><small>Statut</small><span>' + p.status + "</span></div>" +
        "</div>" +
        '<div class="code-block compact"><div class="code-head"><span class="code-lang">frython</span><span class="code-file">terminal</span></div><pre><code>' + escapeHtml(p.install) + "</code></pre></div>" +
        "<h3>Fonctions & API</h3><p style=\"font-size:.88rem;color:var(--text-2)\">" + p.api + "</p>" +
        "<h3>README</h3>" + list(p.readme) +
        "<h3>Dépendances</h3><p style=\"font-size:.88rem;color:var(--text-2)\">" + p.deps + "</p>" +
        "<h3>Historique</h3>" + list(p.history) +
        '<p class="small muted" style="margin-top:18px">Un problème ? <a href="' + p.report + '" target="_blank" rel="noopener">Signaler un abus ou une faille sur GitHub</a>.</p>';
      pkgModal.hidden = false;
      document.body.classList.add("no-scroll");
      const close = $(".modal-close", pkgModal);
      if (close) close.focus();
    };
    document.addEventListener("click", (e) => {
      const target = e.target;
      const card = target && typeof target.closest === "function" ? target.closest("[data-pkg-open]") : null;
      if (!card || pkgModal.contains(card)) return;
      openPkg(card.dataset.pkgOpen);
    });
    const closePkg = () => {
      if (pkgModal.hidden) return;
      pkgModal.hidden = true;
      document.body.classList.remove("no-scroll");
      if (pkgReturnFocus && typeof pkgReturnFocus.focus === "function") pkgReturnFocus.focus();
      pkgReturnFocus = null;
    };
    pkgModal.addEventListener("click", (e) => {
      if (e.target === pkgModal) closePkg();
    });
    pkgModal.addEventListener("keydown", (e) => {
      if (e.key === "Escape") {
        e.preventDefault();
        closePkg();
      } else {
        trapFocus(pkgModal, e);
      }
    });
    $$("[data-pkg-close]", pkgModal).forEach((b) => b.addEventListener("click", closePkg));
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && !pkgModal.hidden) closePkg();
    });
  }

  /* ---------- Sommaire docs : filtre, pliage, scrollspy ---------- */
  const sideSearch = $("[data-side-search]");
  if (sideSearch) {
    const links = $$(".docs-sidebar ul li");
    sideSearch.addEventListener("input", () => {
      const q = normalize(sideSearch.value);
      links.forEach((li) => {
        li.hidden = !!q && !normalize(li.textContent).includes(q);
      });
      $$(".side-group").forEach((g) => {
        if (q) g.classList.remove("is-closed");
      });
    });
  }
  $$(".side-group-title").forEach((btn) => {
    btn.addEventListener("click", () => {
      const group = btn.closest(".side-group");
      const closed = group.classList.toggle("is-closed");
      btn.setAttribute("aria-expanded", String(!closed));
    });
  });
  const sideToggle = $("[data-docs-sidebar-toggle]");
  if (sideToggle) {
    const sidebar = $(".docs-sidebar");
    sideToggle.addEventListener("click", () => {
      if (!sidebar) return;
      const open = sidebar.classList.toggle("is-open");
      sideToggle.setAttribute("aria-expanded", String(open));
    });
  }
  const tocToggle = $("[data-docs-toc-toggle]");
  if (tocToggle) {
    const toc = $("#toc-panel") || $(".docs-toc");
    tocToggle.addEventListener("click", () => {
      if (!toc) return;
      toc.classList.toggle("is-open-mobile");
      const open = toc.classList.contains("is-open-mobile");
      tocToggle.setAttribute("aria-expanded", String(open));
    });
    document.addEventListener("click", (e) => {
      if (!toc || !toc.classList.contains("is-open-mobile")) return;
      if (!toc.contains(e.target) && !tocToggle.contains(e.target)) {
        toc.classList.remove("is-open-mobile");
        tocToggle.setAttribute("aria-expanded", "false");
      }
    });
  }

  const toc = $(".toc-list");
  if (toc) {
    const links = $$("a[href^='#']", toc);
    const targets = links.map((a) => document.getElementById(a.getAttribute("href").slice(1))).filter(Boolean);
    const indicator = $(".toc-indicator", toc);
    const setActive = (id) => {
      links.forEach((a) => a.classList.toggle("is-active", a.getAttribute("href") === "#" + id));
      const active = links.find((a) => a.classList.contains("is-active"));
      if (indicator && active) {
        indicator.style.transform = "translateY(" + active.offsetTop + "px)";
        indicator.style.height = active.offsetHeight + "px";
      }
      $$(".docs-sidebar a[href]").forEach((a) => {
        const href = a.getAttribute("href") || "";
        a.classList.toggle("is-active", href.endsWith("#" + id));
      });
    };
    if (targets.length) {
      const onScrollSpy = () => {
        const y = window.scrollY + (parseInt(getComputedStyle(document.documentElement).getPropertyValue("--nav-h"), 10) || 72) + 70;
        let current = targets[0];
        for (const t of targets) {
          if (t.offsetTop <= y) current = t;
          else break;
        }
        if (current) setActive(current.id);
      };
      onScrollSpy();
      window.addEventListener("scroll", onScrollSpy, { passive: true });
      window.addEventListener("resize", onScrollSpy);
    }
    links.forEach((a) => {
      a.addEventListener("click", () => {
        const panel = a.closest(".docs-toc");
        if (panel) panel.classList.remove("is-open-mobile");
        if (tocToggle) tocToggle.setAttribute("aria-expanded", "false");
      });
    });
  }

  /* ---------- Bouton impression ---------- */
  $$("[data-print]").forEach((b) => b.addEventListener("click", () => window.print()));

  /* ---------- Année ---------- */
  $$("[data-year]").forEach((el) => (el.textContent = String(new Date().getFullYear())));
})();
