# -*- coding: utf-8 -*-
"""Générateur du site officiel Frython.

Usage : python site/build_site.py
Sortie : docs/ (servi sur https://frython.vercel.app/ et en miroir sur GitHub Pages)
"""
import json
import shutil
import sys
from datetime import datetime, timezone
from email.utils import format_datetime
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from site_core import ROOT, DOCS, SITE, VERSION, REPO
import site_core
from search_index import SEARCH, as_json
from contenu_blog import ARTICLES, CHANGELOG
from contenu_legal import PAGES as LEGAL_PAGES, LICENSE_TEXT
from contenu_docs import SECTIONS as DOC_SECTIONS

import pages_home
import pages_tools
import pages_download
import pages_eco
import pages_legal


def build_search_index():
    data = as_json()
    content = "/* Index de recherche global Frython — généré par site/build_site.py */\nwindow.FRYTHON_SEARCH = " + data + ";\n"
    site_core.write("assets/js/search-index.js", content)


def build_sitemap():
    urls = [
        ("", "1.0"), ("docs/", "0.9"), ("playground/", "0.8"), ("download/", "0.9"),
        ("packages/", "0.7"), ("community/", "0.7"), ("blog/", "0.8"),
    ]
    urls += [(a["path"], "0.7") for a in ARTICLES]
    urls += [(p["path"], "0.4") for p in LEGAL_PAGES]
    urls += [("legal/pdf/", "0.5")]
    urls += [("llms.txt", "0.6"), ("llms-full.txt", "0.6"), ("documentation.md", "0.6"), ("feed.xml", "0.5"), ("NOTICE.txt", "0.2")]
    items = []
    for path, prio in urls:
        loc = SITE + path
        items.append(
            "  <url>\n    <loc>%s</loc>\n    <lastmod>%s</lastmod>\n    <changefreq>weekly</changefreq>\n    <priority>%s</priority>\n  </url>"
            % (loc, site_core.LASTMOD, prio)
        )
    xml = '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n' + "\n".join(items) + "\n</urlset>\n"
    site_core.write("sitemap.xml", xml)


def build_robots():
    robots = f"""# Frython — robots.txt
# Site ouvert à l'indexation et aux robots des moteurs de recherche et des IA.

User-agent: *
Allow: /

# Moteurs de recherche
User-agent: Googlebot
Allow: /
User-agent: Bingbot
Allow: /
User-agent: DuckDuckBot
Allow: /
User-agent: Applebot
Allow: /

# Robots IA / LLM
User-agent: GPTBot
Allow: /
User-agent: OAI-SearchBot
Allow: /
User-agent: ChatGPT-User
Allow: /
User-agent: ClaudeBot
Allow: /
User-agent: Claude-User
Allow: /
User-agent: anthropic-ai
Allow: /
User-agent: PerplexityBot
Allow: /
User-agent: Perplexity-User
Allow: /
User-agent: Google-Extended
Allow: /
User-agent: Applebot-Extended
Allow: /
User-agent: CCBot
Allow: /
User-agent: cohere-ai
Allow: /
User-agent: Meta-ExternalAgent
Allow: /
User-agent: Amazonbot
Allow: /
User-agent: Bytespider
Allow: /
User-agent: cohere-training-data-crawler
Allow: /

Sitemap: {SITE}sitemap.xml
"""
    site_core.write("robots.txt", robots)


def _rfc822(date_iso):
    dt = datetime.strptime(date_iso, "%Y-%m-%d").replace(hour=12, tzinfo=timezone.utc)
    return format_datetime(dt)


def build_feed():
    from xml.sax.saxutils import escape
    items = []
    for a in ARTICLES:
        link = SITE + a["path"]
        items.append(
            "    <item>\n"
            "      <title>%s</title>\n"
            "      <link>%s</link>\n"
            "      <guid isPermaLink=\"true\">%s</guid>\n"
            "      <pubDate>%s</pubDate>\n"
            "      <category>%s</category>\n"
            "      <description>%s</description>\n"
            "    </item>" % (escape(a["title"]), link, link, _rfc822(a["date_iso"]), escape(a["category_label"]), escape(a["excerpt"]))
        )
    build_date = _rfc822("2026-12-20")
    xml = f"""<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom">
  <channel>
    <title>Blog Frython</title>
    <link>{SITE}blog/</link>
    <atom:link href="{SITE}feed.xml" rel="self" type="application/rss+xml" />
    <description>Notes de version, ingénierie, tutoriels et sécurité autour du langage de programmation français Frython.</description>
    <language>fr-FR</language>
    <lastBuildDate>{build_date}</lastBuildDate>
    <image>
      <url>{SITE}assets/img/icone-512.png</url>
      <title>Blog Frython</title>
      <link>{SITE}blog/</link>
    </image>
{chr(10).join(items)}
  </channel>
</rss>
"""
    site_core.write("feed.xml", xml)


def build_notice():
    notice = f"""FRYTHON — NOTICE ET ATTRIBUTIONS
================================

Frython™ {VERSION} — {SITE}
Dépôt : {REPO}
Licence du code et de la documentation : MIT (voir LICENSE et legal/license/).
Marque : « Frython™ » et le logo sont des signes distinctifs réservés ; la licence
MIT ne concède aucun droit sur le nom ou le logo. Voir TRADEMARK.md et legal/trademarks/.

1. POLICES DE CARACTÈRES AUTO-HÉBERGÉES
---------------------------------------
Les polices suivantes sont distribuées sous SIL Open Font License, Version 1.1
(https://openfontlicense.org) et auto-hébergées dans docs/assets/fonts/ :

- Space Grotesk (graisses 600, 700) — Copyright 2020 The Space Grotesk Project Authors
  (https://github.com/floriankarsten/space-grotesk)
- Inter (graisses 400, 500, 600) — Copyright 2020 The Inter Project Authors
  (https://github.com/rsms/inter)
- JetBrains Mono (graisses 400, 500) — Copyright 2020 The JetBrains Mono Project Authors
  (https://github.com/JetBrains/JetBrainsMono)

2. OUTILS DE CONSTRUCTION
-------------------------
- Rust (bibliothèque standard) — Copyright The Rust Project Developers,
  licence MIT ou Apache-2.0 (https://www.rust-lang.org).
- Inno Setup 6 — Copyright Jordan Russell, Inno Setup License
  (https://jrsoftware.org/isinfo.php). Utilisé pour construire l'installateur Windows.

3. SITE WEB
-----------
- Pages statiques générées par site/build_site.py (Python, bibliothèque standard).
- Aucune bibliothèque JavaScript ou CSS tierce n'est chargée à l'exécution.
- Icônes SVG originales intégrées dans le HTML.
- Hébergement : Vercel, Inc. (site principal, https://frython.vercel.app/) et GitHub Pages (GitHub, Inc., miroir).
- Les marques GitHub, Rust, Python, CPython, Inno Setup et autres marques citées
  appartiennent à leurs propriétaires respectifs.

4. LICENCE MIT DU PROJET
------------------------
{LICENSE_TEXT}

5. SIGNALER UNE OMISSION
------------------------
{REPO}/issues
"""
    site_core.write("NOTICE.txt", notice)


def copy_reference_files():
    for name in ("llms.txt", "llms-full.txt", "documentation.md", "TRADEMARK.md", "TRADEMARK-EVIDENCE.md"):
        src = ROOT / name
        dst = DOCS / name
        if src.exists():
            shutil.copyfile(src, dst)
            print("copié :", name)
    ev = ROOT / "trademark-evidence"
    if ev.is_dir():
        shutil.copytree(ev, DOCS / "trademark-evidence", dirs_exist_ok=True)
        print("copié : trademark-evidence/")


def main():
    SEARCH.clear()
    pages_home.build()
    pages_tools.build_docs()
    pages_tools.build_playground()
    pages_download.build_download()
    pages_eco.build_packages()
    pages_eco.build_community()
    pages_eco.build_blog()
    try:
        from generer_pdf_legaux import build_pdfs
        pdfs = build_pdfs()
    except ImportError as exc:
        print("PDF légaux non régénérés (reportlab/pypdf manquant) :", exc)
    else:
        print("PDF légaux générés :", len(pdfs))
    pages_legal.build_legal()
    pages_legal.build_404_and_redirects()
    build_search_index()
    build_sitemap()
    build_robots()
    build_feed()
    build_notice()
    copy_reference_files()
    print("Pages générées dans", DOCS)
    print("Entrées de recherche :", len(SEARCH))
    html_files = sorted(DOCS.rglob("index.html"))
    print("Pages HTML :", len(html_files))
    for h in html_files:
        print(" -", h.relative_to(DOCS).as_posix())


if __name__ == "__main__":
    main()
