# -*- coding: utf-8 -*-
"""Registre des entrées de recherche globale du site."""
import html
import re

SEARCH = []


def strip_html(s):
    s = re.sub(r"<script.*?</script>", " ", s or "", flags=re.S)
    s = re.sub(r"<style.*?</style>", " ", s, flags=re.S)
    s = re.sub(r"<[^>]+>", " ", s)
    s = html.unescape(s)
    return re.sub(r"\s+", " ", s).strip()


def excerpt(s, n=150):
    t = strip_html(s)
    if len(t) <= n:
        return t
    cut = t[:n].rsplit(" ", 1)[0]
    return cut + "…"


def add(group, page, title, desc, url, body="", tags=""):
    SEARCH.append({
        "group": group,
        "page": page,
        "title": title,
        "desc": desc,
        "url": url,
        "body": strip_html(body)[:1400],
        "tags": tags,
    })


def as_json():
    import json
    return json.dumps(SEARCH, ensure_ascii=False, separators=(",", ":"))
