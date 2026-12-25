/* ==========================================================================
   Frython — liste en direct des paquets du dépôt Artleboss2/fryfri.
   Lit l'API GitHub publique (contenu du dossier paquets/) à chaque visite,
   avec un cache de session de 5 minutes. Aucune clé ni compte requis.
   ========================================================================== */
(function () {
  "use strict";

  var section = document.querySelector("[data-repo-live]");
  if (!section) return;

  var repo = section.getAttribute("data-repo") || "Artleboss2/fryfri";
  var branch = section.getAttribute("data-branch") || "main";
  var apiUrl = "https://api.github.com/repos/" + repo + "/contents/paquets?ref=" + encodeURIComponent(branch);
  var treeUrl = "https://github.com/" + repo + "/tree/" + branch + "/paquets/";

  var listEl = section.querySelector("[data-repo-live-list]");
  var statusEl = section.querySelector("[data-repo-live-status]");
  var refreshBtn = section.querySelector("[data-repo-live-refresh]");
  var footEl = section.querySelector("[data-repo-live-foot]");
  if (!listEl) return;

  var CACHE_KEY = "frython:fryfri-live:v1";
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
      /* stockage indisponible : la liste reste affichée pour la visite en cours */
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

  function renderMessage(text) {
    listEl.textContent = "";
    var p = document.createElement("p");
    p.className = "pkg-live-msg";
    p.textContent = text;
    p.appendChild(document.createTextNode(" "));
    var a = document.createElement("a");
    a.href = treeUrl;
    a.target = "_blank";
    a.rel = "noopener";
    a.textContent = "Ouvrir le dossier paquets sur GitHub";
    p.appendChild(a);
    listEl.appendChild(p);
  }

  function render(names, fromCache, timestamp) {
    var cat = catalogue();
    listEl.textContent = "";
    var known = 0;
    names.forEach(function (name) {
      var info = Object.prototype.hasOwnProperty.call(cat, name) ? cat[name] : null;
      if (info) known += 1;

      var chip = document.createElement("span");
      chip.className = "pkg-live-chip" + (info ? " has-fiche" : "");

      var link = document.createElement("a");
      link.className = "pkg-live-link";
      link.href = treeUrl + encodeURIComponent(name);
      link.target = "_blank";
      link.rel = "noopener";
      link.textContent = name;
      link.title = info && info.summary ? info.summary : name + " — paquet du dépôt " + repo;
      chip.appendChild(link);

      if (info) {
        var badge = document.createElement("span");
        badge.className = "pkg-live-badge";
        badge.textContent = "fiche";
        badge.title = "Ce paquet a aussi une fiche détaillée dans le catalogue";
        chip.appendChild(badge);

        var btn = document.createElement("button");
        btn.type = "button";
        btn.className = "pkg-live-fiche";
        btn.textContent = "Voir";
        btn.setAttribute("data-live-fiche", name);
        btn.setAttribute("aria-label", "Voir la fiche de " + name);
        btn.setAttribute("aria-haspopup", "dialog");
        chip.appendChild(btn);
      }
      listEl.appendChild(chip);
    });

    var suffix = fromCache
      ? " (cache de session, lu à " + formatTime(timestamp) + ")"
      : " — actualisé à " + formatTime(timestamp);
    setStatus(
      names.length +
        (names.length > 1 ? " paquets dans le dépôt" : " paquet dans le dépôt") +
        ", " +
        known +
        " avec une fiche dans le catalogue" +
        suffix +
        "."
    );
    if (footEl) footEl.hidden = false;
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
      setStatus("Liste en direct indisponible.");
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
        renderMessage("Impossible de charger la liste en direct (" + message + ").");
        setStatus("Liste en direct indisponible.");
        finish();
      });
  }

  section.addEventListener("click", function (event) {
    var target = event.target;
    var btn = target && typeof target.closest === "function" ? target.closest("[data-live-fiche]") : null;
    if (!btn) return;
    event.preventDefault();
    event.stopPropagation();
    var name = btn.getAttribute("data-live-fiche");
    if (!name) return;
    var card = document.querySelector('[data-pkg-open="' + name + '"]');
    if (card && typeof card.click === "function") {
      card.click();
    } else {
      window.open(treeUrl + encodeURIComponent(name), "_blank", "noopener");
    }
  });

  if (refreshBtn) {
    refreshBtn.addEventListener("click", function () {
      load(true);
    });
  }

  load(false);
})();
