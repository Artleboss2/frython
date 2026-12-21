# -*- coding: utf-8 -*-
"""Pages légales, sécurité, lecteur PDF, 404 et redirections."""
import json
from site_core import (
    DOCS, SITE, VERSION, DATE_FR, REPO, ISSUES, icon, e, layout, page_hero, toc_nav, write, callout,
)
from contenu_legal import PAGES
from search_index import add, strip_html


def _pdf_documents():
    """Liste ordonnée des PDF disponibles : recueil complet puis documents par thème."""
    docs = [{
        "slug": "frython-documents-legaux",
        "title": "Recueil complet des documents légaux",
        "desc": "Tous les documents légaux, de sécurité et d'accessibilité réunis dans un seul PDF.",
        "theme": "Recueil",
    }]
    for page in PAGES:
        slug = page["path"].rstrip("/").split("/")[-1]
        docs.append({
            "slug": slug,
            "title": page["title"],
            "desc": page["desc"],
            "theme": "Sécurité" if not page["path"].startswith("legal/") else "Légal",
        })
    dossier_pdf = DOCS / "legal" / "pdf"
    existants = {p.stem for p in dossier_pdf.glob("*.pdf")} if dossier_pdf.is_dir() else set()
    if existants:
        docs = [d for d in docs if d["slug"] in existants]
    return docs


def build_legal():
    for page in PAGES:
        path = page["path"]
        depth = path.count("/")
        rel = "../" * depth
        title = page["title"]
        slug = path.rstrip("/").split("/")[-1]
        pdf_href = rel + "legal/pdf/" + slug + ".pdf"
        combined_pdf_href = rel + "legal/pdf/frython-documents-legaux.pdf"
        is_legal = path.startswith("legal/")
        crumbs = [("Accueil", ""), ("Légal", "legal/notice/"), (title, None)] if is_legal else [("Accueil", ""), ("Sécurité", None)]
        hero = page_hero(
            e(title) if not is_legal else title,
            e(page["desc"]),
            crumbs,
            meta_html=(
                f'<span class="badge badge-muted">Dernière mise à jour : {DATE_FR}</span>'
                '<span class="badge">Version 2.0</span>'
                + ('<span class="badge">FR</span>' if is_legal else '<span class="badge badge-success">Divulgation responsable</span>')
            ),
            rel=rel,
        )
        sections_html = "".join(
            '<h2 id="%s">%s</h2>%s' % (s["id"], e(s["title"]), s["html"]) for s in page["sections"]
        )
        summary_html = ""
        if page["summary"]:
            summary_html = '<div class="legal-summary">%s</div>' % page["summary"]
        toc = toc_nav([(s["id"], s["title"]) for s in page["sections"]])
        disclaimer_html = callout(
            "info",
            "<p><strong>Information juridique.</strong> Ce document est fourni à titre d'information juridique générale et ne constitue pas un avis juridique individualisé. Pour une situation particulière, consultez un avocat membre du Barreau du Québec ou un notaire membre de la Chambre des notaires du Québec. Les textes de loi cités prévalent sur tout résumé.</p>",
        )
        reader_href = rel + "legal/pdf/?doc=" + slug
        combined_reader_href = rel + "legal/pdf/?doc=frython-documents-legaux"
        body = hero + f"""
<div class="legal-shell">
  <div class="legal-layout">
    <div>
      <div class="legal-meta">
        <span>Dernière mise à jour : {DATE_FR}</span><span>·</span><span>Version 2.0</span>
        <a class="btn btn-primary btn-xs" href="{reader_href}">{icon('eye', 13)} Lire en PDF</a>
        <a class="btn btn-ghost btn-xs" href="{pdf_href}" download>{icon('download', 13)} Télécharger</a>
        <button class="btn btn-ghost btn-xs" type="button" data-print>{icon('print', 13)} Imprimer</button>
      </div>
      {summary_html}
      <div class="legal-content">{sections_html}</div>
      <div class="mt-4">{disclaimer_html}</div>
    </div>
    <aside class="docs-toc" aria-label="Sur cette page">
      <h3>Sur cette page</h3>
      {toc}
      <a class="edit-link" href="{reader_href}">{icon('eye', 13)} Lire ce document (PDF)</a>
      <a class="edit-link" href="{combined_reader_href}">{icon('book', 13)} Lire le recueil complet (PDF)</a>
      <a class="edit-link" href="{pdf_href}" download>{icon('download', 13)} Télécharger ce document (PDF)</a>
      <a class="edit-link" href="{ISSUES}" target="_blank" rel="noopener">{icon('message', 13)} Une question ? Ouvrir une issue</a>
    </aside>
  </div>
</div>"""
        jsonld = {
            "@context": "https://schema.org",
            "@type": "WebPage",
            "name": title,
            "description": page["desc"],
            "url": SITE + path,
            "inLanguage": "fr-FR",
            "dateModified": "2026-12-21",
            "isPartOf": {"@type": "WebSite", "name": "Frython", "url": SITE},
        }
        html_page = layout(
            title=title + " — Frython™",
            desc=page["desc"],
            path=path, rel=rel, active=page["active"], body=body, jsonld=jsonld,
        )
        write(path + "index.html", html_page)

        group = "legal"
        page_label = ("Sécurité" if not is_legal else "Légal")
        add(group, page_label, title, page["desc"], path, body=(strip_html(page["summary"] or "") + " " + strip_html(sections_html)), tags="légal legal " + title)
        for s in page["sections"]:
            add(group, page_label + " › " + title, s["title"], strip_html(s["html"])[:150], path + "#" + s["id"], body=strip_html(s["html"]), tags="légal legal " + title)

    build_pdf_reader()


def build_pdf_reader():
    """Page de lecture des PDF dans le navigateur (iframe), sans téléchargement."""
    docs = _pdf_documents()
    rel = "../../"
    url_map = {d["slug"]: {"titre": d["title"], "url": d["slug"] + ".pdf"} for d in docs}
    default = docs[0]
    items = []
    for theme in ("Recueil", "Légal", "Sécurité"):
        groupe = [d for d in docs if d["theme"] == theme]
        if not groupe:
            continue
        items.append('<li class="pdf-group-label">%s</li>' % e(theme))
        for d in groupe:
            active = ' is-active' if d["slug"] == default["slug"] else ""
            items.append(
                '<li><button class="pdf-doc-btn%s" type="button" data-pdf-doc="%s" data-pdf-title="%s"%s>'
                '<span class="pdf-doc-name">%s</span><span class="pdf-doc-desc">%s</span></button></li>'
                % (
                    active, e(d["slug"]), e(d["title"]),
                    ' aria-current="true"' if active else "",
                    e(d["title"]), e(d["desc"]),
                )
            )
    hero = page_hero(
        "Documents légaux en PDF",
        "Lisez chaque document directement dans votre navigateur, sans le télécharger. Le téléchargement reste disponible si vous souhaitez conserver une copie.",
        [("Accueil", ""), ("Légal", "legal/notice/"), ("Documents PDF", None)],
        meta_html=f'<span class="badge">{len(docs)} PDF</span><span class="badge badge-success">Lecture en ligne</span><span class="badge badge-muted">Mise à jour : {DATE_FR}</span>',
        rel=rel,
    )
    body = hero + f"""
<div class="container pdf-page">
  <div class="pdf-layout">
    <aside class="pdf-sidebar" aria-label="Choisir un document PDF">
      <h2 class="pdf-sidebar-title">Documents</h2>
      <ul class="pdf-doc-list">{''.join(items)}</ul>
      <p class="small muted">La lecture utilise le lecteur PDF intégré à votre navigateur. Aucun fichier n'est téléchargé automatiquement.</p>
    </aside>
    <section class="pdf-main" aria-label="Lecteur PDF">
      <div class="pdf-toolbar">
        <div>
          <span class="eyebrow">Lecture PDF</span>
          <h2 id="pdf-title">{e(default['title'])}</h2>
        </div>
        <div class="pdf-actions">
          <a class="btn btn-ghost btn-xs" id="pdf-open" href="{e(default['slug'])}.pdf" target="_blank" rel="noopener">{icon('arrow-up-right', 13)} Ouvrir dans un onglet</a>
          <a class="btn btn-primary btn-xs" id="pdf-download" href="{e(default['slug'])}.pdf" download>{icon('download', 13)} Télécharger</a>
        </div>
      </div>
      <div class="pdf-frame-wrap">
        <iframe class="pdf-frame" id="pdf-frame" src="{e(default['slug'])}.pdf" title="Lecture PDF : {e(default['title'])}" loading="lazy"></iframe>
      </div>
      <p class="small muted pdf-note">Le PDF s'affiche dans le lecteur intégré de votre navigateur. Sur mobile, utilisez « Ouvrir dans un onglet » si le lecteur intégré n'est pas disponible. <a href="{e(default['slug'])}.pdf" target="_blank" rel="noopener">Ouvrir le PDF directement</a>.</p>
      <noscript><p class="callout callout-warning">JavaScript est désactivé : utilisez les liens ci-contre pour ouvrir chaque PDF dans votre navigateur. Ils s'affichent en ligne sans téléchargement.</p></noscript>
    </section>
  </div>
</div>"""
    script = """<script>
(function () {
  var docs = %s;
  var defaut = %s;
  var params = new URLSearchParams(window.location.search);
  var slug = params.get("doc");
  if (!slug || !docs[slug]) { slug = defaut; }
  var frame = document.getElementById("pdf-frame");
  var titre = document.getElementById("pdf-title");
  var ouvrir = document.getElementById("pdf-open");
  var telecharger = document.getElementById("pdf-download");
  var boutons = Array.prototype.slice.call(document.querySelectorAll("[data-pdf-doc]"));
  function afficher(id, majUrl) {
    var d = docs[id];
    if (!d) { return; }
    frame.src = d.url;
    frame.title = "Lecture PDF : " + d.titre;
    titre.textContent = d.titre;
    ouvrir.href = d.url;
    telecharger.href = d.url;
    boutons.forEach(function (b) {
      var actif = b.getAttribute("data-pdf-doc") === id;
      b.classList.toggle("is-active", actif);
      if (actif) { b.setAttribute("aria-current", "true"); } else { b.removeAttribute("aria-current"); }
    });
    if (majUrl && window.history && window.history.replaceState) {
      window.history.replaceState(null, "", "?doc=" + encodeURIComponent(id));
    }
  }
  boutons.forEach(function (b) {
    b.addEventListener("click", function () { afficher(b.getAttribute("data-pdf-doc"), true); });
  });
  afficher(slug, false);
})();
</script>""" % (
        json.dumps(url_map, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/"),
        json.dumps(default["slug"]),
    )
    jsonld = {
        "@context": "https://schema.org",
        "@type": "CollectionPage",
        "name": "Documents légaux Frython en PDF",
        "description": "Lecture en ligne des documents légaux, de sécurité et d'accessibilité de Frython.",
        "url": SITE + "legal/pdf/",
        "inLanguage": "fr-FR",
        "dateModified": "2026-12-21",
        "isPartOf": {"@type": "WebSite", "name": "Frython", "url": SITE},
    }
    html_page = layout(
        title="Documents légaux en PDF — lecture en ligne — Frython™",
        desc="Lisez directement dans votre navigateur les documents légaux, la politique de sécurité, la licence et le recueil complet de Frython, sans téléchargement.",
        path="legal/pdf/", rel=rel, active="legal", body=body, jsonld=jsonld, page_js=script,
    )
    write("legal/pdf/index.html", html_page)
    add("legal", "Légal › PDF", "Lire les documents légaux en PDF", "Lecteur PDF intégré au site : recueil complet, mentions légales, confidentialité, sécurité, licence, marques et accessibilité.", "legal/pdf/", body="pdf lire lecture documents légaux sécurité licence recueil", tags="légal legal pdf lecture")
    for d in docs:
        add("legal", "Légal › PDF", d["title"], d["desc"], "legal/pdf/?doc=" + d["slug"], body=d["title"] + " " + d["desc"] + " pdf lire", tags="légal legal pdf " + d["slug"])


def build_404_and_redirects():
    rel = "./"
    head_start = """<script>
(function () {
  var p = location.pathname;
  var root = (p === "/frython" || p.indexOf("/frython/") === 0) ? "/frython/" : "/";
  if (p.slice(0, p.lastIndexOf("/") + 1) !== root) {
    var b = document.createElement("base");
    b.href = root;
    document.head.appendChild(b);
  }
})();
</script>
"""
    body = f"""
<section class="page-hero" style="padding-bottom:70px">
  <div class="page-hero-bg" aria-hidden="true"></div>
  <div class="ambient-grid" aria-hidden="true"></div>
  <div class="container">
    <nav class="breadcrumbs" aria-label="Fil d'Ariane"><a href="./">Accueil</a><span aria-hidden="true">/</span><span aria-current="page">404</span></nav>
    <div class="eyebrow">Erreur 404</div>
    <h1>Cette page a quitté le script.</h1>
    <p class="lead">L'adresse demandée n'existe pas ou a été déplacée. Voici les chemins les plus utiles pour reprendre la lecture.</p>
    <div class="hero-ctas">
      <a class="btn btn-primary magnetic" href="./">{icon('arrow-left', 15)} Retour à l'accueil</a>
      <a class="btn btn-secondary" href="docs/">{icon('book', 15)} Documentation</a>
      <a class="btn btn-ghost" href="playground/">{icon('play', 14)} Playground</a>
      <a class="btn btn-ghost" href="download/">{icon('download', 14)} Télécharger</a>
    </div>
  </div>
</section>
<section class="section">
  <div class="container">
    <div class="feature-grid">
      <a class="spotlight-card" href="docs/" style="text-decoration:none"><div class="feature-icon">{icon('book', 20)}</div><h3>Documentation</h3><p>Toute la référence Frython {VERSION} : syntaxe, modules natifs, paquets, CLI et architecture.</p></a>
      <a class="spotlight-card" href="blog/" style="text-decoration:none"><div class="feature-icon">{icon('file', 20)}</div><h3>Blog &amp; changelog</h3><p>Notes de version, articles d'ingénierie et tutoriels pour prendre Frython en main.</p></a>
      <a class="spotlight-card" href="community/" style="text-decoration:none"><div class="feature-icon">{icon('users', 20)}</div><h3>Communauté</h3><p>Issues et Discussions GitHub, contribution, gouvernance et GitHub Sponsors.</p></a>
    </div>
  </div>
</section>"""
    html_page = layout(
        title="Page introuvable (404) — Frython™",
        desc="La page demandée est introuvable. Retrouvez la documentation, le Playground, les téléchargements et le blog du langage Frython.",
        path="404.html", rel=rel, active="", body=body, noindex=True, head_start=head_start,
    )
    write("404.html", html_page)

    def redirect(target, canonical, label):
        return f"""<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Redirection — {e(label)}</title>
<link rel="canonical" href="{canonical}">
<meta name="robots" content="noindex, follow">
<meta http-equiv="refresh" content="0; url={target}">
<script>window.location.replace("{target}");</script>
</head>
<body style="background:#101622;color:#f3f4f6;font-family:system-ui,sans-serif;padding:48px;line-height:1.6">
<p>Cette page a déménagé. Redirection vers <a style="color:#d4be8a" href="{target}">{e(label)}</a>…</p>
</body>
</html>
"""
    write("telecharger.html", redirect("download/", SITE + "download/", "la page Téléchargements"))
    write("documentation.html", redirect("docs/", SITE + "docs/", "la documentation Frython"))
