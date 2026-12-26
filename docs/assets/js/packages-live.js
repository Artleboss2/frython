/* ==========================================================================
   Frython — cartes des paquets du dépôt Artleboss2/fryfri.
   Lit l'API GitHub publique (contenu du dossier paquets/) à chaque visite,
   avec un cache de session de 5 minutes. Aucune clé ni compte requis.
   Les cartes connues du catalogue ouvrent leur fiche ; un paquet inconnu
   devient une carte qui ouvre son dossier GitHub.
   ========================================================================== */
(function () {
  "use strict";

  var section = document.querySelector("[data-repo-live]");
  if (!section) return;

  var repo = section.getAttribute("data-repo") || "Artleboss2/fryfri";
  var branch = section.getAttribute("data-branch") || "main";
  var apiUrl = "https://api.github.com/repos/" + repo + "/contents/paquets?ref=" + encodeURIComponent(branch);
  var treeUrl = "https://github.com/" + repo + "/tree/" + branch + "/paquets/";

  var grid = section.querySelector("[data-repo-live-grid]");
  var statusEl = section.querySelector("[data-repo-live-status]");
  var refreshBtn = section.querySelector("[data-repo-live-refresh]");
  var emptyEl = document.querySelector("[data-pkg-empty]");
  if (!grid) return;

  var CACHE_KEY = "frython:fryfri-live:v2";
  var CACHE_TTL = 5 * 60 * 1000;
  var loading = false;

  function catalogue() {
    return window.FRYTHON_PACKAGES || {};
  }

  function readCache() {
    try {
      var raw = window.sessionStorage.getItem(CACHE_KEY);
      if (!raw) return null;
      var data = JSON.parse(raw);
      if (!data || !Array.isArray(data.names) || typeof data.time !== "number") return null;
      if (Date.now() - data.time > CACHE_TTL) return null;
      return data;
    } catch (err) {
      return null;
    }
  }

  function writeCache(names) {
    try {
      window.sessionStorage.setItem(CACHE_KEY, JSON.stringify({ time: Date.now(), names: names }));
    } catch (err) {
      /* stockage indisponible : les cartes restent affichées pour la visite en cours */
    }
  }

  function formatTime(timestamp) {
    try {
      return new Date(timestamp).toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" });
    } catch (err) {
      return "";
    }
  }

  function setStatus(text) {
    if (statusEl) statusEl.textContent = text;
  }

  function staticNames() {
    var names = {};
    Array.prototype.forEach.call(grid.querySelectorAll("[data-pkg-card]:not(.pkg-card-live)"), function (card) {
      var name = card.getAttribute("data-pkg-name") || card.getAttribute("data-pkg-open");
      if (name) names[name] = true;
    });
    return names;
  }

  function removeLiveCards() {
    Array.prototype.forEach.call(
      grid.querySelectorAll(".pkg-card-live, .pkg-live-message"),
      function (node) {
        if (node.parentNode) node.parentNode.removeChild(node);
      }
    );
  }

  function make(tag, className, text) {
    var node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined && text !== null) node.textContent = text;
    return node;
  }

  function insertCard(card) {
    if (emptyEl && emptyEl.parentNode === grid) grid.insertBefore(card, emptyEl);
    else grid.appendChild(card);
  }

  function renderMessage(text) {
    removeLiveCards();
    var box = make("div", "pkg-empty pkg-live-message", text + " ");
    var link = make("a", "", "Ouvrir le dossier paquets sur GitHub");
    link.href = treeUrl;
    link.target = "_blank";
    link.rel = "noopener";
    box.appendChild(link);
    insertCard(box);
    if (emptyEl) emptyEl.hidden = true;
  }

  function buildCard(name, info) {
    var card;
    var badgeText;
    if (info) {
      card = document.createElement("button");
      card.type = "button";
      card.setAttribute("data-pkg-open", name);
      card.setAttribute("aria-label", "Voir le détail de " + name);
      badgeText = info.badge || "Vérifié · dépôt fryfri";
    } else {
      card = document.createElement("a");
      card.href = treeUrl + encodeURIComponent(name);
      card.target = "_blank";
      card.rel = "noopener";
      card.setAttribute("aria-label", "Ouvrir le paquet " + name + " sur GitHub");
      badgeText = "Dépôt fryfri";
    }
    card.className = "pkg-card pkg-card-live";
    card.setAttribute("data-pkg-card", "");
    card.setAttribute("data-pkg-name", name);
    card.setAttribute("data-category", info && info.category ? info.category : "");
    card.setAttribute(
      "data-search",
      info && info.search ? info.search : name + " paquet depot fryfri github"
    );

    var top = make("div", "pkg-card-top");
    top.appendChild(make("span", "pkg-icon", info && info.icon ? info.icon : name.slice(0, 2)));
    top.appendChild(make("span", info ? "badge badge-success" : "badge", badgeText));
    card.appendChild(top);

    var title = make("h3", "", name);
    if (info && info.version) {
      title.appendChild(document.createTextNode(" "));
      title.appendChild(make("span", "small muted", "v" + info.version));
    }
    card.appendChild(title);
    card.appendChild(
      make(
        "p",
        "",
        info && info.summary
          ? info.summary
          : "Paquet du dépôt fryfri. Ouvre le dossier du paquet sur GitHub."
      )
    );

    var meta = make("div", "pkg-meta");
    if (info) {
      var nonOfficiel = info.badge && info.badge.indexOf("Non officiel") === 0;
      meta.appendChild(make("span", nonOfficiel ? "" : "verified", nonOfficiel ? "Non officiel" : "Vérifié"));
      meta.appendChild(make("span", "", info.license || "MIT"));
      meta.appendChild(make("span", "", info.downloads || "Dépôt fryfri"));
      if (info.updated) meta.appendChild(make("span", "", info.updated));
    } else {
      meta.appendChild(make("span", "", "Dépôt GitHub"));
      meta.appendChild(make("span", "", "Ouvrir le dossier"));
    }
    card.appendChild(meta);
    return card;
  }

  function render(names, fromCache, timestamp) {
    removeLiveCards();
    var cat = catalogue();
    var statics = staticNames();
    var catalogueCount = 0;
    var withDetails = 0;
    var links = 0;
    var rendered = 0;

    names.forEach(function (name) {
      var info = Object.prototype.hasOwnProperty.call(cat, name) ? cat[name] : null;
      if (statics[name]) {
        catalogueCount += 1;
        return;
      }
      if (info) withDetails += 1;
      else links += 1;
      insertCard(buildCard(name, info));
      rendered += 1;
    });

    var suffix = fromCache
      ? " (cache de session, lu à " + formatTime(timestamp) + ")"
      : " — actualisé à " + formatTime(timestamp);
    setStatus(
      names.length +
        (names.length > 1 ? " paquets dans le dépôt : " : " paquet dans le dépôt : ") +
        catalogueCount +
        (catalogueCount > 1
          ? " paquets officiels déjà dans le catalogue, "
          : " paquet officiel déjà dans le catalogue, ") +
        rendered +
        (rendered > 1 ? " cartes ajoutées (" : " carte ajoutée (") +
        withDetails +
        " avec fiche, " +
        links +
        (links > 1 ? " liens GitHub)" : " lien GitHub)") +
        suffix +
        "."
    );
    if (typeof window.FrythonFiltrerPaquets === "function") window.FrythonFiltrerPaquets();
  }

  function load(force) {
    if (loading) return;
    if (!force) {
      var cached = readCache();
      if (cached) {
        render(cached.names, true, cached.time);
        return;
      }
    }
    loading = true;
    setStatus("Chargement des paquets du dépôt…");
    if (refreshBtn) {
      refreshBtn.disabled = true;
      refreshBtn.setAttribute("aria-busy", "true");
    }

    var finish = function () {
      loading = false;
      if (refreshBtn) {
        refreshBtn.disabled = false;
        refreshBtn.removeAttribute("aria-busy");
      }
    };

    if (typeof window.fetch !== "function") {
      renderMessage("Ce navigateur ne prend pas en charge la lecture en direct.");
      setStatus("Cartes du dépôt indisponibles.");
      finish();
      return;
    }

    window
      .fetch(apiUrl, {
        headers: { Accept: "application/vnd.github+json" },
        cache: "no-store",
      })
      .then(function (response) {
        if (!response.ok) {
          if (response.status === 403 || response.status === 429) {
            throw new Error("limite de l’API GitHub atteinte, réessayez dans quelques minutes");
          }
          throw new Error("réponse GitHub " + response.status);
        }
        return response.json();
      })
      .then(function (items) {
        if (!Array.isArray(items)) throw new Error("réponse GitHub inattendue");
        var names = items
          .filter(function (item) {
            return item && item.type === "dir" && typeof item.name === "string" && item.name.charAt(0) !== ".";
          })
          .map(function (item) {
            return item.name;
          })
          .sort(function (a, b) {
            return a.localeCompare(b, "fr");
          });
        if (!names.length) {
          renderMessage("Le dépôt ne contient aucun paquet pour le moment.");
          setStatus("Dépôt lu, mais aucun paquet trouvé.");
          finish();
          return;
        }
        writeCache(names);
        render(names, false, Date.now());
        finish();
      })
      .catch(function (err) {
        var message = err && err.message ? err.message : "erreur inconnue";
        if ((err && err.name === "TypeError") || /failed to fetch|networkerror|load failed/i.test(message)) {
          message = "erreur réseau ou API GitHub inaccessible";
        }
        renderMessage("Impossible de charger les cartes du dépôt (" + message + ").");
        setStatus("Cartes du dépôt indisponibles.");
        finish();
      });
  }

  if (refreshBtn) {
    refreshBtn.addEventListener("click", function () {
      load(true);
    });
  }

  load(false);
})();
