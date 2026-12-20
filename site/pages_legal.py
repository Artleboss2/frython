# -*- coding: utf-8 -*-
"""Pages légales, sécurité, 404 et redirections."""
from site_core import (
    SITE, VERSION, DATE_FR, REPO, ISSUES, icon, e, layout, page_hero, toc_nav, write, callout,
)
from contenu_legal import PAGES
from search_index import add, strip_html


def build_legal():
    for page in PAGES:
        path = page["path"]
        depth = path.count("/")
        rel = "../" * depth
        title = page["title"]
        is_legal = path.startswith("legal/")
        crumbs = [("Accueil", ""), ("Légal", "legal/notice/"), (title, None)] if is_legal else [("Accueil", ""), ("Sécurité", None)]
        hero = page_hero(
            e(title) if not is_legal else title,
            e(page["desc"]),
            crumbs,
            meta_html=(
                f'<span class="badge badge-muted">Dernière mise à jour : {DATE_FR}</span>'
                '<span class="badge">Version 1.0</span>'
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
        body = hero + f"""
<div class="legal-shell">
  <div class="legal-layout">
    <div>
      <div class="legal-meta">
        <span>Dernière mise à jour : {DATE_FR}</span><span>·</span><span>Version 1.0</span>
        <button class="btn btn-ghost btn-xs" type="button" data-print>{icon('print', 13)} Imprimer / PDF</button>
      </div>
      {summary_html}
      <div class="legal-content">{sections_html}</div>
    </div>
    <aside class="docs-toc" aria-label="Sur cette page">
      <h3>Sur cette page</h3>
      {toc}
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
            "dateModified": "2026-12-20",
            "isPartOf": {"@type": "WebSite", "name": "Frython", "url": SITE},
        }
        html_page = layout(
            title=title + " — Frython",
            desc=page["desc"],
            path=path, rel=rel, active=page["active"], body=body, jsonld=jsonld,
        )
        write(path + "index.html", html_page)

        group = "legal"
        page_label = ("Sécurité" if not is_legal else "Légal")
        add(group, page_label, title, page["desc"], path, body=(strip_html(page["summary"] or "") + " " + strip_html(sections_html)), tags="légal legal " + title)
        for s in page["sections"]:
            add(group, page_label + " › " + title, s["title"], strip_html(s["html"])[:150], path + "#" + s["id"], body=strip_html(s["html"]), tags="légal legal " + title)


def make_404_root_aware(html_page):
    """Rend la 404 indépendante de la racine : /frython/ (Pages) ou / (Vercel)."""
    import json
    import re

    prefix = "/frython/"
    css = re.search(r'<link rel="stylesheet" href="/frython/(assets/css/site\.css\?v=[^"]+)">', html_page)
    js = re.findall(r'<script src="/frython/(assets/js/[^"]+)" defer></script>', html_page)
    if not css or len(js) != 2:
        return html_page
    head_script = '''<script>
(function () {
  var base = (location.pathname === "/frython" || location.pathname.indexOf("/frython/") === 0) ? "/frython/" : "/";
  window.FRYTHON_ROOT = base;
  document.write('<link rel="stylesheet" href="' + base + %s + '">');
  [["icon", "32x32", "favicon-32.png"], ["icon", "48x48", "favicon-48.png"], ["apple-touch-icon", "180x180", "favicon-180.png"]].forEach(function (l) {
    document.write('<link rel="' + l[0] + '" type="image/png" sizes="' + l[1] + '" href="' + base + 'assets/img/' + l[2] + '">');
  });
  [%s].forEach(function (s) {
    document.write('<script src="' + base + s + '" defer><\\/script>');
  });
})();
</script>
''' % (json.dumps(css.group(1)), ", ".join(json.dumps(x) for x in js))
    html_page = html_page.replace('<meta charset="utf-8">\n', '<meta charset="utf-8">\n' + head_script, 1)
    html_page = re.sub(r'<link rel="stylesheet" href="/frython/assets/css/site\.css\?v=[^"]+">\n', '', html_page, count=1)
    html_page = re.sub(r'<link rel="(?:icon|apple-touch-icon)"[^>]*href="/frython/assets/img/[^"]+">\n', '', html_page)
    html_page = re.sub(r'<link rel="alternate"[^>]*href="/frython/(?:feed\.xml|llms\.txt)">\n', '', html_page)
    html_page = re.sub(r'<script src="/frython/assets/js/[^"]+" defer></script>\n?', '', html_page)
    html_page = html_page.replace('<script>window.FRYTHON_ROOT = "/frython/";</script>\n', '', 1)
    rewrite = '''<script>
(function () {
  if (window.FRYTHON_ROOT === "/frython/") return;
  document.querySelectorAll('[href^="/frython/"], [src^="/frython/"]').forEach(function (el) {
    ["href", "src"].forEach(function (attr) {
      var value = el.getAttribute(attr);
      if (value && value.indexOf("/frython/") === 0) el.setAttribute(attr, window.FRYTHON_ROOT + value.slice(9));
    });
  });
})();
</script>
</body>'''
    return html_page.replace('</body>', rewrite, 1)


def build_404_and_redirects():
    rel = "/frython/"
    body = f"""
<section class="page-hero" style="padding-bottom:70px">
  <div class="page-hero-bg" aria-hidden="true"></div>
  <div class="ambient-grid" aria-hidden="true"></div>
  <div class="container">
    <nav class="breadcrumbs" aria-label="Fil d'Ariane"><a href="/frython/">Accueil</a><span aria-hidden="true">/</span><span aria-current="page">404</span></nav>
    <div class="eyebrow">Erreur 404</div>
    <h1>Cette page a quitté le script.</h1>
    <p class="lead">L'adresse demandée n'existe pas ou a été déplacée. Voici les chemins les plus utiles pour reprendre la lecture.</p>
    <div class="hero-ctas">
      <a class="btn btn-primary magnetic" href="/frython/">{icon('arrow-left', 15)} Retour à l'accueil</a>
      <a class="btn btn-secondary" href="/frython/docs/">{icon('book', 15)} Documentation</a>
      <a class="btn btn-ghost" href="/frython/playground/">{icon('play', 14)} Playground</a>
      <a class="btn btn-ghost" href="/frython/download/">{icon('download', 14)} Télécharger</a>
    </div>
  </div>
</section>
<section class="section">
  <div class="container">
    <div class="feature-grid">
      <a class="spotlight-card" href="/frython/docs/" style="text-decoration:none"><div class="feature-icon">{icon('book', 20)}</div><h3>Documentation</h3><p>Toute la référence Frython {VERSION} : syntaxe, modules natifs, paquets, CLI et architecture.</p></a>
      <a class="spotlight-card" href="/frython/blog/" style="text-decoration:none"><div class="feature-icon">{icon('file', 20)}</div><h3>Blog &amp; changelog</h3><p>Notes de version, articles d'ingénierie et tutoriels pour prendre Frython en main.</p></a>
      <a class="spotlight-card" href="/frython/community/" style="text-decoration:none"><div class="feature-icon">{icon('users', 20)}</div><h3>Communauté</h3><p>Issues GitHub, contribution, gouvernance et canaux officiels réellement disponibles.</p></a>
    </div>
  </div>
</section>"""
    html_page = layout(
        title="Page introuvable (404) — Frython",
        desc="La page demandée est introuvable. Retrouvez la documentation, le Playground, les téléchargements et le blog du langage Frython.",
        path="404.html", rel=rel, active="", body=body, noindex=True,
    )
    write("404.html", make_404_root_aware(html_page))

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
