# -*- coding: utf-8 -*-
"""Pages Documentation, Playground et Téléchargements."""
import json
from site_core import (
    SITE, VERSION, DATE_FR, REPO, ISSUES, RELEASES, RELEASE_TAG, DL_SETUP, DL_EXE, DL_SUMS,
    SHA_SETUP, SHA_EXE, SIZE_SETUP, SIZE_EXE, code_block, callout, table, icon, e, layout,
    page_hero, shared_tabs, tab_panel, toc_nav, write, DOCS, asset_rev,
)
from contenu_docs import SECTIONS, SIDEBAR, FAQ
from search_index import add, strip_html, excerpt


# ---------------------------------------------------------------------------
# Documentation
# ---------------------------------------------------------------------------
def build_docs():
    groups = []
    for title, items in SIDEBAR:
        lis = "".join('<li><a href="#%s">%s</a></li>' % (i, e(l)) for i, l in items)
        groups.append(
            '<div class="side-group"><button class="side-group-title" type="button" aria-expanded="true">%s %s</button><ul>%s</ul></div>'
            % (e(title), icon("chevron-down", 11), lis)
        )
    sections_html = "".join(
        '<section class="doc-section" id="%s"><h2><span class="anchor-num">%s</span>%s</h2>%s</section>'
        % (s["id"], s["num"], e(s["title"]), s["html"])
        for s in SECTIONS
    )
    toc = toc_nav([(s["id"], s["toc"]) for s in SECTIONS])
    body = f"""
<div class="docs-shell">
  <div class="docs-layout">
    <aside class="docs-sidebar" id="docs-sidebar" aria-label="Sommaire de la documentation">
      <input class="sidebar-search" type="search" placeholder="Filtrer le sommaire…" aria-label="Filtrer le sommaire de la documentation" data-side-search>
      {''.join(groups)}
    </aside>
    <div class="docs-content">
      <div class="docs-mobile-bar">
        <button type="button" data-docs-sidebar-toggle aria-controls="docs-sidebar" aria-expanded="false">{icon('book', 14)} Sommaire</button>
        <button type="button" data-docs-toc-toggle aria-controls="toc-panel" aria-expanded="false">{icon('layers', 14)} Sur cette page</button>
      </div>
      <header class="doc-intro">
        <div class="eyebrow">Documentation · version {VERSION}</div>
        <h1>Référence Frython</h1>
        <p class="lead">Tout le langage, la bibliothèque standard, les modules natifs Rust, les paquets <code>.fy</code> et la ligne de commande — la référence exacte de Frython {VERSION}, sans fonctionnalité inventée.</p>
        <div class="page-hero-meta">
          <span class="badge badge-success">Stable {VERSION}</span>
          <span class="badge">Licence MIT</span>
          <span class="badge badge-muted">Mis à jour le {DATE_FR}</span>
          <a class="badge" href="../llms.txt">llms.txt</a>
          <a class="badge" href="../llms-full.txt">llms-full.txt</a>
        </div>
      </header>
      {sections_html}
      <nav class="doc-pager" aria-label="Navigation précédent et suivant">
        <a class="prev" href="../download/"><small>← Précédent</small><span>Téléchargements &amp; installation</span></a>
        <a class="next" href="../playground/"><small>Suivant →</small><span>Playground</span></a>
      </nav>
    </div>
    <aside class="docs-toc" id="toc-panel" aria-label="Sur cette page">
      <h3>Sur cette page</h3>
      {toc}
      <a class="edit-link" href="{REPO}/edit/main/documentation.md" target="_blank" rel="noopener">{icon('github', 13)} Proposer une correction sur GitHub</a>
    </aside>
  </div>
</div>"""
    jsonld = {
        "@context": "https://schema.org",
        "@type": "TechArticle",
        "headline": "Documentation Frython " + VERSION,
        "description": "Référence complète du langage Frython : syntaxe, fonctions intégrées, méthodes, modules natifs, paquets, erreurs, architecture et benchmarks.",
        "inLanguage": "fr-FR",
        "url": SITE + "docs/",
        "author": {"@type": "Person", "name": "Arthur Godart"},
        "about": {"@type": "SoftwareApplication", "name": "Frython", "softwareVersion": VERSION},
    }
    page = layout(
        title=f"Documentation Frython {VERSION} — référence du langage, des modules et du CLI",
        desc="Référence complète de Frython 2.2.1 : syntaxe française, types, fonctions, classes, exceptions, modules natifs regex/empreintes/fichiers/image/parallélisme, paquets .fy, CLI, erreurs, architecture et benchmarks.",
        path="docs/", rel="../", active="docs", body=body, jsonld=jsonld,
    )
    write("docs/index.html", page)

    add("docs", "Documentation", "Référence Frython 2.2.1", "Langage, bibliothèque standard, modules natifs Rust, paquets .fy, CLI, erreurs et architecture.", "docs/", body="documentation référence langage frython 2.2.1", tags="docs documentation référence")
    for s in SECTIONS:
        add("docs", "Documentation › " + s["toc"], s["title"], excerpt(s["html"], 155), "docs/#" + s["id"], body=strip_html(s["html"]), tags="docs " + s["toc"])


# ---------------------------------------------------------------------------
# Playground
# ---------------------------------------------------------------------------
PLAYGROUND_HELLO = '''# Bonjour depuis le navigateur
prenom = "Frython"
age = 3

afficher(f"Bonjour {prenom} !")
afficher("Langage natif en Rust, sans Python à l'exécution.")

si age >= 2:
    afficher("Modules natifs et paquets disponibles.")
'''


def build_playground():
    body = f"""
<div class="playground-page">
  <div class="container-wide">
    <div class="playground-head">
      <div>
        <div class="eyebrow">Éditeur en ligne</div>
        <h1>Playground Frython</h1>
        <p>Écrivez et exécutez un sous-ensemble du langage directement dans votre navigateur. Aucun code n'est envoyé à un serveur ; pour le compilateur complet et les modules natifs, installez <code>frython.exe</code>.</p>
      </div>
      <div class="page-hero-meta">
        <span class="badge badge-success">Exécution locale</span>
        <span class="badge">Sous-ensemble {VERSION}</span>
      </div>
    </div>

    <div class="playground-shell">
      <div class="pg-toolbar">
        <select class="pg-select" id="pg-example" aria-label="Choisir un exemple"></select>
        <select class="pg-select" id="pg-version" aria-label="Choisir une version">
          <option value="stable">Stable {VERSION}</option>
          <option value="nightly">Nightly (bientôt)</option>
        </select>
        <span class="pg-toolbar-spacer"></span>
        <span class="pg-hint">Ctrl + Entrée pour exécuter</span>
        <button class="btn btn-secondary btn-sm" type="button" id="pg-format">{icon('wrench', 14)} Formater</button>
        <button class="btn btn-secondary btn-sm" type="button" id="pg-share">{icon('send', 14)} Partager</button>
        <button class="btn btn-primary btn-sm magnetic" type="button" id="pg-run">{icon('play', 14)} Exécuter</button>
      </div>
      <div class="pg-ide" id="pg-ide">
        <div class="pg-editor-wrap">
          <div class="pg-gutter" id="pg-gutter" aria-hidden="true">1
2
3
4
5
6
7
8
9
10</div>
          <textarea class="pg-editor" id="pg-editor" spellcheck="false" autocomplete="off" autocapitalize="off" aria-label="Éditeur de code Frython" placeholder="# Écrivez votre code Frython ici…">{e(PLAYGROUND_HELLO)}</textarea>
        </div>
        <div class="pg-resizer" id="pg-resizer" role="separator" tabindex="0" aria-orientation="vertical" aria-label="Redimensionner l'éditeur et la console" title="Glisser ou utiliser les flèches pour redimensionner"></div>
        <div class="pg-console">
          <div class="pg-console-head">
            <strong>Console</strong>
            <span class="pg-time" id="pg-time"></span>
            <button type="button" id="pg-clear">Effacer</button>
          </div>
          <pre class="pg-output" id="pg-output" aria-live="polite" tabindex="0"></pre>
        </div>
      </div>
      <div class="pg-status">
        <div class="pg-status-left">
          <span id="pg-status-text">Prêt</span>
          <span id="pg-pos">Ln 1, Col 1</span>
        </div>
        <span>Mini-interpréteur JavaScript · sous-ensemble du langage</span>
      </div>
    </div>

    <p class="playground-note">{icon('info', 15)}<span><strong>Démonstration navigateur.</strong> Le Playground exécute un sous-ensemble de Frython (variables, conditions, boucles, fonctions, listes, f-strings, <code>regex</code>, <code>empreintes.sha256</code>, <code>parallelisme.nb_coeurs</code>). Les classes, exceptions, dictionnaires, ensembles, fichiers, images et threads ne sont pas disponibles ici : ils fonctionnent dans le vrai compilateur <code>frython.exe</code>. Le code de partage est encodé dans le fragment d'URL (#code=…), jamais envoyé au serveur.</span></p>
  </div>
</div>"""
    jsonld = {
        "@context": "https://schema.org",
        "@type": "WebApplication",
        "name": "Playground Frython",
        "url": SITE + "playground/",
        "applicationCategory": "DeveloperApplication",
        "operatingSystem": "Tout navigateur moderne",
        "inLanguage": "fr-FR",
        "offers": {"@type": "Offer", "price": "0", "priceCurrency": "EUR"},
        "description": "Éditeur Frython en ligne : sous-ensemble du langage exécuté localement dans le navigateur.",
    }
    page = layout(
        title="Playground Frython — essayer le langage dans le navigateur",
        desc="Éditeur Frython en ligne avec exemples (Bonjour, Fibonacci, crible, modules natifs), formatage, partage par lien, console redimensionnable et exécution locale (Ctrl+Entrée).",
        path="playground/", rel="../", active="playground", body=body, jsonld=jsonld,
        page_js='<script src="{rel}assets/js/playground.js?v=' + asset_rev("assets/js/playground.js") + '" defer></script>',
    )
    write("playground/index.html", page)
    add("playground", "Playground", "Playground Frython", "Éditeur en ligne : exemples, exécution locale Ctrl+Entrée, formatage, partage, console stdout/stderr et temps d'exécution.", "playground/", body="playground éditeur en ligne essayer code navigateur exemples fibonacci crible modules natifs formater partager exécuter console majuscules", tags="playground éditeur")
    add("playground", "Playground · Raccourcis & limites", "Playground : raccourcis, partage et sous-ensemble", "Ctrl+Entrée exécute, Tab insère quatre espaces, Partager encode le code dans #code= ; le Playground est un sous-ensemble navigateur, pas le compilateur complet.", "playground/#pg-editor", body="playground raccourcis ctrl entrée tab partager lien code partiel sous-ensemble limites navigateur", tags="playground raccourcis partage")
