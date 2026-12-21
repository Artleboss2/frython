# -*- coding: utf-8 -*-
"""Socle du générateur de site Frython : mise en page, icônes, coloration, composants."""
import hashlib
import html
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"

SITE = "https://frython.vercel.app/"
VERSION = "3.4.0"
REPO = "https://github.com/Artleboss2/frython"
ISSUES = REPO + "/issues"
DISCUSSIONS = REPO + "/discussions"
SPONSORS = "https://github.com/sponsors/Artleboss2"
SPONSOR_BUTTON = '<iframe src="https://github.com/sponsors/Artleboss2/button" title="Sponsor Artleboss2" height="32" width="114" style="border: 0; border-radius: 6px;"></iframe>'
EMAIL_CONTACT = "contact@frython.dev"
EMAIL_SUPPORT = "support@frython.dev"
EMAIL_SECURITY = "security@frython.dev"
RELEASES = REPO + "/releases"
RELEASE_TAG = REPO + "/releases/tag/v" + VERSION
DL_SETUP = RELEASE_TAG.replace("/tag/", "/download/") + "/Frython-Setup-" + VERSION + ".exe"
DL_EXE = RELEASE_TAG.replace("/tag/", "/download/") + "/frython.exe"
DL_FRIFRI = RELEASE_TAG.replace("/tag/", "/download/") + "/fryfri.exe"
DL_SUMS = RELEASE_TAG.replace("/tag/", "/download/") + "/SHA256SUMS.txt"
SHA_SETUP = "81c5cfd50dcbd56d88500bc9d840c146a3b55f193ad4a243d46f7369157ed7ba"
SHA_EXE = "a7e6957e4ccdd31ce0ffc2dfd8e6e67eed44dd52db5b35321e3e0ca25c9d57f7"
SHA_FRIFRI = "8a70ccf6441c6e3cfbdced79df02f20b2ba46060b41b8377d1752699d5c8cf9d"
SIZE_SETUP = "3,36 Mo (3 361 486 octets)"
SIZE_EXE = "1,51 Mo (1 506 304 octets)"
SIZE_FRIFRI = "0,42 Mo (423 936 octets)"
SIZE_SETUP_COURT = "3,36 Mo"
SIZE_EXE_COURT = "1,51 Mo"
SIZE_FRIFRI_COURT = "0,42 Mo"
DATE_FR = "21 décembre 2026"
LASTMOD = "2026-12-21"

esc = html.escape


def asset_rev(relpath):
    """Empreinte courte d'un asset pour le cache-busting (repli : VERSION)."""
    p = DOCS / relpath
    return hashlib.md5(p.read_bytes()).hexdigest()[:8] if p.exists() else VERSION


def e(text):
    """Échappe un texte simple."""
    return html.escape(str(text), quote=True)


# ---------------------------------------------------------------------------
# Icônes (SVG en ligne, trait fin, dessin original)
# ---------------------------------------------------------------------------
_ICONS = {
    "search": '<circle cx="11" cy="11" r="7"/><path d="m20.5 20.5-4.2-4.2"/>',
    "github": '<path d="M9 19c-5 1.5-5-2.5-7-3m14 6v-3.9a3.4 3.4 0 0 0-.9-2.6c3.1-.4 6.4-1.5 6.4-7A5.4 5.4 0 0 0 20 4.8 5.1 5.1 0 0 0 19.9 1S18.7.7 16 2.5a13.4 13.4 0 0 0-7 0C6.3.7 5.1 1 5.1 1A5.1 5.1 0 0 0 5 4.8 5.4 5.4 0 0 0 3.5 8.6c0 5.4 3.3 6.6 6.4 7A3.4 3.4 0 0 0 9 18.1V22"/>',
    "star": '<path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1 6.2L12 17.3 6.5 20.2l1-6.2L3 9.6l6.2-.9z"/>',
    "download": '<path d="M12 3v12m-5-5 5 5 5-5M4 20h16"/>',
    "arrow-right": '<path d="M4 12h16m-6-6 6 6-6 6"/>',
    "arrow-left": '<path d="M20 12H4m6-6-6 6 6 6"/>',
    "arrow-up-right": '<path d="M7 17 17 7M8 7h9v9"/>',
    "check": '<path d="m4 12.5 5 5L20 6.5"/>',
    "copy": '<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15V5a2 2 0 0 1 2-2h10"/>',
    "chevron-down": '<path d="m6 9 6 6 6-6"/>',
    "x": '<path d="M6 6l12 12M18 6 6 18"/>',
    "info": '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>',
    "alert": '<path d="M12 3.5 2.8 19.5h18.4z"/><path d="M12 10v4.5M12 17h.01"/>',
    "zap": '<path d="M13 2 4 14h7l-1 8 9-12h-7z"/>',
    "shield": '<path d="M12 3 20 6v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="m9 12 2 2 4-4"/>',
    "cpu": '<rect x="6" y="6" width="12" height="12" rx="2"/><path d="M9 2v4m6-4v4M9 18v4m6-4v4M2 9h4m-4 6h4m12-6h4m-4 6h4"/><rect x="9.5" y="9.5" width="5" height="5" rx="1"/>',
    "terminal": '<path d="m4 17 6-5-6-5M12 19h8"/>',
    "package": '<path d="m12 3 8 4.5v9L12 21l-8-4.5v-9z"/><path d="m4.3 7.6 7.7 4.4 7.7-4.4M12 12v9"/>',
    "layers": '<path d="m12 3 9 5-9 5-9-5z"/><path d="m3 13 9 5 9-5M3 17l9 4 9-4" opacity=".55"/>',
    "book": '<path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H12v17H6.5A2.5 2.5 0 0 0 4 22z"/><path d="M20 5.5A2.5 2.5 0 0 0 17.5 3H12v17h5.5A2.5 2.5 0 0 1 20 22z"/>',
    "users": '<circle cx="9" cy="8" r="3.2"/><path d="M2.5 20a6.5 6.5 0 0 1 13 0"/><path d="M16 5.2a3.2 3.2 0 0 1 0 5.6M18 14.3a6.5 6.5 0 0 1 3.5 5.7"/>',
    "message": '<path d="M4 5h16v11H9l-5 4z"/>',
    "rss": '<path d="M5 11a8 8 0 0 1 8 8M5 5a14 14 0 0 1 14 14"/><circle cx="6" cy="18" r="1.2"/>',
    "mail": '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="m4 7 8 6 8-6"/>',
    "calendar": '<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M8 3v4m8-4v4M3 10h18"/>',
    "lock": '<rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>',
    "file": '<path d="M6 3h8l4 4v14H6z"/><path d="M14 3v4h4M9 13h6m-6 4h6"/>',
    "play": '<path d="m8 5 11 7-11 7z"/>',
    "refresh": '<path d="M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7"/>',
    "branch": '<circle cx="6" cy="5" r="2"/><circle cx="6" cy="19" r="2"/><circle cx="18" cy="8" r="2"/><path d="M6 7v10M18 10c0 4-12 2-12 7"/>',
    "database": '<ellipse cx="12" cy="6" rx="8" ry="3"/><path d="M4 6v6c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12v6c0 1.7 3.6 3 8 3s8-1.3 8-3v-6"/>',
    "image": '<rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="8.5" cy="9.5" r="1.6"/><path d="m4 17 5-4 4 3 3-2 4 3"/>',
    "clock": '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3.2 2"/>',
    "scale": '<path d="M12 4v16M7 20h10M5 8h14M5 8l-3 6h6zM19 8l-3 6h6z"/>',
    "bug": '<rect x="7" y="8" width="10" height="12" rx="5"/><path d="M9 8V6a3 3 0 0 1 6 0v2M3 11h4m10 0h4M3 17h4m10 0h4M12 8v12"/>',
    "flag": '<path d="M5 21V4m0 0c5-2.5 9 2.5 14 0v9c-5 2.5-9-2.5-14 0"/>',
    "print": '<path d="M7 8V3h10v5M7 17H4V9h16v8h-3"/><rect x="7" y="14" width="10" height="7" rx="1"/>',
    "sparkles": '<path d="m12 3 1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/><path d="m19 16 .7 2.3L22 19l-2.3.7L19 22l-.7-2.3L16 19l2.3-.7z"/>',
    "globe": '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3.2 4.4 6.2 4.4 9S15 17.8 12 21c-3-3.2-4.4-6.2-4.4-9S9 6.2 12 3z"/>',
    "code": '<path d="m8 6-6 6 6 6M16 6l6 6-6 6"/>',
    "wrench": '<path d="M14.5 6.5a4 4 0 0 0-5.3 5.3L3 18l3 3 6.2-6.2a4 4 0 0 0 5.3-5.3l-2.6 2.6-2.4-2.4z"/>',
    "server": '<rect x="3" y="4" width="18" height="7" rx="2"/><rect x="3" y="13" width="18" height="7" rx="2"/><path d="M7 7.5h.01M7 16.5h.01M11 7.5h5M11 16.5h5"/>',
    "award": '<circle cx="12" cy="9" r="5"/><path d="m8.5 13.5-1.5 7 5-2.5 5 2.5-1.5-7"/>',
    "send": '<path d="M21 3 3 10.5l7 2.5 2.5 7z"/><path d="m10 13 5.5-5.5"/>',
    "eye": '<path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.7"/>',
    "compass": '<circle cx="12" cy="12" r="9"/><path d="m15.5 8.5-2 5-5 2 2-5z"/>',
    "heart": '<path d="M12 20s-8-4.6-8-10.5A4.5 4.5 0 0 1 12 6.7 4.5 4.5 0 0 1 20 9.5C20 15.4 12 20 12 20z"/>',
}


def icon(name, size=16, cls=""):
    body = _ICONS.get(name, _ICONS["info"])
    c = ' class="%s"' % e(cls) if cls else ""
    return (
        '<svg%s width="%d" height="%d" viewBox="0 0 24 24" fill="none" stroke="currentColor" '
        'stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">%s</svg>'
        % (c, size, size, body)
    )


# ---------------------------------------------------------------------------
# Coloration syntaxique
# ---------------------------------------------------------------------------
FR_KEYWORDS = {
    "si", "sinonsi", "sinon", "tantque", "pour", "dans", "casser", "continuer", "passer",
    "déf", "def", "retourner", "return", "classe", "class", "soi", "self", "lambda", "essayer",
    "try", "sauf", "except", "enfin", "finalement", "finally", "lever", "raise", "affirmer",
    "assert", "importer", "import", "de", "depuis", "from", "comme", "as", "et", "ou", "non",
    "and", "or", "not", "est", "is", "in", "if", "elif", "else", "while", "for", "break",
    "continue", "pass", "global", "nonlocal", "supprimer", "del", "avec", "with", "rendement",
    "yield", "asynchrone", "async", "attendre", "await", "nonlocalise",
}
FR_BUILTINS = {
    "afficher", "print", "saisir", "input", "longueur", "len", "intervalle", "range", "liste",
    "list", "tuple", "dictionnaire", "dict", "ensemble", "set", "chaine", "str", "repr",
    "entier", "int", "decimal", "float", "booleen", "bool", "type", "enumerer", "enumerate",
    "zipper", "zip", "mapper", "map", "filtrer", "filter", "trier", "sorted", "inverser",
    "reversed", "somme", "sum", "maximum", "max", "minimum", "min", "absolu", "abs", "arrondir",
    "round", "puissance", "pow", "tous", "all", "certains", "any", "aucun", "suivant", "next",
    "iter", "iterer", "divmod", "caractere", "chr", "ordinal", "ord", "ouvrir", "open", "super",
    "estinstance", "isinstance", "aide", "help", "sortir", "exit", "quitter",
}
FR_CONSTANTS = {"Vrai", "Faux", "Rien", "True", "False", "None"}
FR_TYPES = {
    "Erreur", "Exception", "ErreurValeur", "ValueError", "ErreurType", "TypeError", "ErreurNom",
    "NameError", "ErreurIndex", "IndexError", "ErreurCle", "KeyError", "ErreurDivisionZero",
    "ZeroDivisionError", "ErreurFichier", "FileNotFoundError", "ErreurPermission",
    "PermissionError", "ErreurAttribut", "AttributeError", "ErreurRecursion", "RecursionError",
    "ErreurSyntaxe", "SyntaxError", "ErreurAssertion", "AssertionError", "ErreurImport",
    "ImportError", "ModuleNotFoundError", "ErreurDebordement", "OverflowError", "ErreurArret",
    "StopIteration", "ErreurFinFichier", "EOFError", "InterruptionClavier", "KeyboardInterrupt",
    "ErreurOS", "OSError", "ErreurRuntime", "RuntimeError", "ErreurTimeout", "TimeoutError",
    "ErreurUnicode", "UnicodeError", "ModuleNotFoundError",
}
_TOKEN_RE = re.compile(
    r'(?P<com>#[^\n]*)'
    r'|(?P<str>[fFrRbB]{0,2}"(?:\\.|[^"\\\n])*"|[fFrRbB]{0,2}\'(?:\\.|[^\'\\\n])*\')'
    r'|(?P<num>\b\d[\d_]*(?:\.\d[\d_]*)?\b)'
    r'|(?P<name>[A-Za-zÀ-ÖØ-öø-ÿ_][\wÀ-ÖØ-öø-ÿ]*)'
    r'|(?P<op>[+\-*/%<>=!&|^~]+)'
    r'|(?P<ws>\s+)'
    r'|(?P<other>.)',
    re.S,
)


def highlight_frython(code):
    out = []
    prev_kw = None
    tokens = []
    for m in _TOKEN_RE.finditer(code):
        kind = m.lastgroup
        tok = m.group(0)
        if kind == "ws":
            if "\n" in tok:
                prev_kw = None
            tokens.append((kind, tok))
        else:
            tokens.append((kind, tok))
    for idx, (kind, tok) in enumerate(tokens):
        if kind == "ws":
            out.append(tok)
            continue
        if kind == "com":
            out.append('<span class="tok-com">%s</span>' % esc(tok))
            prev_kw = None
        elif kind == "str":
            out.append('<span class="tok-str">%s</span>' % esc(tok))
            prev_kw = None
        elif kind == "num":
            out.append('<span class="tok-num">%s</span>' % esc(tok))
            prev_kw = None
        elif kind == "op":
            out.append('<span class="tok-op">%s</span>' % esc(tok))
            if tok not in ("(", ")", "[", "]", "{", "}", ",", ":"):
                prev_kw = None
        elif kind == "name":
            if prev_kw == "def":
                cls = "tok-fn"
            elif prev_kw == "class":
                cls = "tok-type"
            elif tok in FR_CONSTANTS:
                cls = "tok-num"
            elif tok in FR_KEYWORDS:
                cls = "tok-kw"
            elif tok in FR_TYPES:
                cls = "tok-type"
            elif tok in FR_BUILTINS:
                cls = "tok-bi"
            else:
                # appel de fonction ? prochain jeton non blanc = "("
                j = idx + 1
                while j < len(tokens) and tokens[j][0] == "ws" and "\n" not in tokens[j][1]:
                    j += 1
                if j < len(tokens) and tokens[j][0] == "op" and tokens[j][1] == "(":
                    cls = "tok-fn"
                else:
                    cls = None
            out.append('<span class="%s">%s</span>' % (cls, esc(tok)) if cls else esc(tok))
            if tok in FR_KEYWORDS and tok not in ("de", "depuis", "from", "comme", "as", "non", "not"):
                prev_kw = {"déf": "def", "classe": "class"}.get(tok, tok if tok not in ("def", "class") else tok)
                if tok in ("déf", "def"):
                    prev_kw = "def"
                elif tok in ("classe", "class"):
                    prev_kw = "class"
                else:
                    prev_kw = "other"
            else:
                prev_kw = None
        else:
            out.append(esc(tok))
            prev_kw = None
    return "".join(out)


_SHELL_RE = re.compile(
    r'(?P<com>#[^\n]*)'
    r'|(?P<str>"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\')'
    r'|(?P<var>\$[A-Za-z_][\w]*|\$\{[^}]+\})'
    r'|(?P<flag>(?<![\w-])--?[A-Za-z][\w-]*)'
    r'|(?P<word>[^\s#"\']+)'
    r'|(?P<ws>\s+)'
    r'|(?P<other>.)',
    re.S,
)


def highlight_shell(code):
    out = []
    at_cmd = True
    for m in _SHELL_RE.finditer(code):
        kind, tok = m.lastgroup, m.group(0)
        if kind == "ws":
            out.append(tok)
            if "\n" in tok:
                at_cmd = True
            continue
        if kind == "com":
            out.append('<span class="tok-com">%s</span>' % esc(tok))
        elif kind == "str":
            out.append('<span class="tok-str">%s</span>' % esc(tok))
        elif kind == "var":
            out.append('<span class="tok-type">%s</span>' % esc(tok))
        elif kind == "flag":
            out.append('<span class="tok-num">%s</span>' % esc(tok))
            at_cmd = False
        elif kind == "word":
            if at_cmd:
                out.append('<span class="tok-fn">%s</span>' % esc(tok))
                at_cmd = False
            elif tok in ("|", "||", "&&", ";", ">", ">>", "2>&1"):
                out.append('<span class="tok-op">%s</span>' % esc(tok))
            elif tok in FR_KEYWORDS:
                out.append('<span class="tok-kw">%s</span>' % esc(tok))
            else:
                out.append(esc(tok))
        else:
            out.append(esc(tok))
            if tok in (";", "|"):
                at_cmd = True
    return "".join(out)


def highlight(code, lang="frython"):
    code = code.replace("\r\n", "\n").strip("\n")
    if lang in ("frython", "python", "py", "fy"):
        return highlight_frython(code)
    if lang in ("shell", "bash", "powershell", "ps", "sh", "docker"):
        return highlight_shell(code)
    return esc(code)


def code_block(code, lang="frython", file=None, compact=False, copy=True):
    cls = "code-block compact" if compact else "code-block"
    label = {"frython": "frython", "fy": "frython", "python": "python", "py": "python", "shell": "shell", "bash": "bash", "powershell": "powershell", "docker": "docker", "text": "texte"}.get(lang, lang)
    file_html = '<span class="code-file">%s</span>' % e(file) if file else ""
    copy_html = (
        '<button class="copy-btn" type="button" data-copy aria-label="Copier le code">%s Copier</button>' % icon("copy", 13)
        if copy else ""
    )
    return (
        '<div class="%s"><div class="code-head"><span class="code-dots"><i></i><i></i><i></i></span>'
        '<span class="code-lang">%s</span>%s%s</div>'
        '<pre tabindex="0"><code class="language-%s">%s</code></pre></div>'
        % (cls, e(label), file_html, copy_html, e(lang), highlight(code, lang))
    )


def callout(kind, html_body, title=None):
    icons = {"info": "info", "tip": "sparkles", "warning": "alert", "deprecated": "alert"}
    labels = {"info": "Info", "tip": "Astuce", "warning": "Attention", "deprecated": "Déprécié / non pris en charge"}
    t = title or labels.get(kind, "Info")
    return (
        '<div class="callout callout-%s">%s<div><strong>%s</strong>%s</div></div>'
        % (kind, icon(icons.get(kind, "info"), 17), e(t), html_body)
    )


def table(headers, rows, cls="data"):
    th = "".join("<th>%s</th>" % h for h in headers)
    body = "".join("<tr>%s</tr>" % "".join("<td>%s</td>" % c for c in row) for row in rows)
    return '<div class="table-wrap"><table class="%s"><thead><tr>%s</tr></thead><tbody>%s</tbody></table></div>' % (cls, th, body)


# ---------------------------------------------------------------------------
# Navigation, pied de page, modales
# ---------------------------------------------------------------------------
NAV_LINKS = [
    ("docs", "Docs", "docs/"),
    ("playground", "Playground", "playground/"),
    ("packages", "Packages", "packages/"),
    ("blog", "Blog", "blog/"),
    ("community", "Communauté", "community/"),
]

PREF_ICON_LABELS = ""


def header(rel, active=""):
    links = []
    for key, label, path in NAV_LINKS:
        cur = ' class="is-current" aria-current="page"' if key == active else ""
        links.append('<a href="%s%s"%s>%s</a>' % (rel, path, cur, e(label)))
    return f"""
<header class="site-header" id="site-header">
  <div class="container nav-wrap">
    <a class="brand" href="{rel}" aria-label="Frython™ — accueil">
      <img src="{rel}assets/img/logo-mark.png" alt="" width="61" height="56">
      <span class="brand-text">Frython™<small>langage natif</small></span>
    </a>
    <nav class="main-nav" id="main-nav" aria-label="Navigation principale">
      {''.join(links)}
    </nav>
    <div class="nav-actions">
      <details class="version-menu">
        <summary aria-label="Choisir la version">v{VERSION} {icon('chevron-down', 12)}</summary>
        <div class="menu-panel">
          <a href="{rel}download/"><span>v{VERSION} <span class="badge badge-success">Stable</span></span><small>actuelle</small></a>
          <a href="{RELEASE_TAG}" target="_blank" rel="noopener"><span>Notes de version</span>{icon('arrow-up-right', 13)}</a>
          <a href="{RELEASES}" target="_blank" rel="noopener"><span>Toutes les versions</span>{icon('arrow-up-right', 13)}</a>
        </div>
      </details>
      <button class="search-trigger" type="button" data-search-open aria-label="Rechercher sur le site (Ctrl+K)">
        {icon('search', 15)}<span>Rechercher</span><kbd>Ctrl K</kbd>
      </button>
      <a class="icon-btn" href="{REPO}" target="_blank" rel="noopener" aria-label="Dépôt GitHub de Frython™">
        {icon('github', 16)}<span class="gh-stars" data-gh-stars>0</span>
      </a>
      <a class="btn btn-primary btn-sm magnetic" href="{rel}download/">{icon('download', 15)}<span>Télécharger</span></a>
      <button class="mobile-toggle" type="button" aria-controls="main-nav" aria-expanded="false" aria-label="Ouvrir le menu">
        <span></span><span></span><span></span>
      </button>
    </div>
  </div>
</header>"""


def search_modal():
    filters = [("all", "Tout"), ("home", "Accueil"), ("docs", "Docs"), ("playground", "Playground"), ("download", "Télécharger"), ("packages", "Packages"), ("blog", "Blog"), ("community", "Communauté"), ("legal", "Légal")]
    pills = "".join(
        '<button class="filter-pill%s" type="button" data-search-filter="%s">%s</button>'
        % (" is-active" if key == "all" else "", key, e(label))
        for key, label in filters
    )
    return f"""
<div class="modal-overlay" id="search-modal" hidden>
  <div class="search-dialog" role="dialog" aria-modal="true" aria-label="Recherche globale">
    <div class="search-head">
      {icon('search', 17)}
      <input id="search-input" type="search" placeholder="Rechercher dans la docs, le blog, les paquets…" autocomplete="off" spellcheck="false" aria-label="Rechercher sur le site">
      <button class="icon-btn" type="button" data-search-close aria-label="Fermer la recherche">{icon('x', 15)}</button>
    </div>
    <div class="search-filters" role="group" aria-label="Filtrer par section">{pills}</div>
    <div class="search-results" id="search-results" role="listbox" aria-label="Résultats de recherche"></div>
    <div class="search-foot">
      <span><kbd>↑</kbd> <kbd>↓</kbd> parcourir</span>
      <span><kbd>Entrée</kbd> ouvrir</span>
      <span><kbd>Échap</kbd> fermer</span>
    </div>
  </div>
</div>"""


def prefs_modal(rel):
    return f"""
<div class="modal-overlay" id="prefs-modal" hidden>
  <div class="prefs-dialog" role="dialog" aria-modal="true" aria-labelledby="prefs-title">
    <div class="eyebrow">Confidentialité</div>
    <h2 id="prefs-title">Préférences de cookies</h2>
    <p class="small muted">Ce site n'utilise aucun cookie publicitaire ni traceur tiers. Vous choisissez ce qui peut rester dans votre navigateur.</p>
    <div class="prefs-row">
      <div><strong>Préférences locales</strong><span>Mémorise le code du Playground, le système choisi et vos préférences dans le stockage local de ce navigateur. Rien n'est envoyé à un serveur.</span></div>
      <label class="switch"><input type="checkbox" id="pref-preferences" checked aria-label="Activer les préférences locales"><span></span></label>
    </div>
    <div class="prefs-row">
      <div><strong>Mesure d'audience</strong><span>Aucun outil de mesure n'est installé sur ce site. Option inactive par défaut et sans effet à ce jour.</span></div>
      <label class="switch"><input type="checkbox" id="pref-analytics" disabled aria-label="Mesure d'audience (non disponible)"><span></span></label>
    </div>
    <div class="prefs-row">
      <div><strong>Cookies publicitaires</strong><span>Aucun cookie publicitaire ou tiers n'est déposé, par conception.</span></div>
      <span class="badge badge-muted">Jamais</span>
    </div>
    <p class="small muted">En savoir plus : <a href="{rel}legal/cookies/">politique de cookies</a> et <a href="{rel}legal/privacy/">confidentialité</a>.</p>
    <div class="prefs-actions">
      <button type="button" class="btn btn-ghost btn-sm" id="prefs-clear">Effacer mes données locales</button>
      <span style="flex:1"></span>
      <button type="button" class="btn btn-ghost btn-sm" data-prefs-close>Fermer</button>
      <button type="button" class="btn btn-primary btn-sm" id="prefs-save">Enregistrer</button>
    </div>
  </div>
</div>"""


def footer(rel):
    def col(title, items):
        lis = []
        for label, href, attrs in items:
            if href == "#prefs":
                lis.append('<li><button type="button" data-prefs-open>%s</button></li>' % e(label))
            else:
                full = href if re.match(r"^(https?:|mailto:)", href) else rel + href
                ext = ' target="_blank" rel="noopener"' if href.startswith("http") else ""
                lis.append('<li><a href="%s"%s>%s</a></li>' % (e(full), ext, e(label)))
        return "<div><h3>%s</h3><ul>%s</ul></div>" % (e(title), "".join(lis))

    cols = [
        ("Produit", [
            ("Télécharger", "download/", ""),
            ("Playground", "playground/", ""),
            ("Packages", "packages/", ""),
            ("Documentation", "docs/", ""),
            ("Blog & changelog", "blog/", ""),
        ]),
        ("Développeurs", [
            ("Référence du langage", "docs/", ""),
            ("Compilateur & CLI", "docs/#cli", ""),
            ("Modules natifs", "docs/#modules-natifs", ""),
            ("Benchmarks", "docs/#benchmarks", ""),
            ("llms.txt", "llms.txt", ""),
            ("Support", "mailto:" + EMAIL_SUPPORT, ""),
            ("Flux RSS", "feed.xml", ""),
        ]),
        ("Communauté", [
            ("Rejoindre la communauté", "community/", ""),
            ("Devenir contributeur", "community/#contribuer", ""),
            ("Code de conduite", "legal/code-of-conduct/", ""),
            ("Issues GitHub", ISSUES, ' target="_blank" rel="noopener"'),
            ("Discussions GitHub", DISCUSSIONS, ' target="_blank" rel="noopener"'),
            ("Versions publiées", RELEASES, ' target="_blank" rel="noopener"'),
        ]),
        ("Organisation", [
            ("Gouvernance", "community/#gouvernance", ""),
            ("Contact", "mailto:" + EMAIL_CONTACT, ""),
            ("Sécurité", "security/", ""),
            ("Marques & logo", "legal/trademarks/", ""),
            ("Sponsors", "community/#sponsors", ""),
            ("GitHub Sponsors", SPONSORS, ' target="_blank" rel="noopener"'),
            ("Contribuer", "community/#contribuer", ""),
        ]),
        ("Légal", [
            ("Mentions légales", "legal/notice/", ""),
            ("Documents PDF", "legal/pdf/", ""),
            ("Confidentialité", "legal/privacy/", ""),
            ("Cookies", "legal/cookies/", ""),
            ("Conditions d'utilisation", "legal/terms/", ""),
            ("Licence MIT", "legal/license/", ""),
            ("Accessibilité", "legal/accessibility/", ""),
        ]),
    ]
    cols_html = "".join(col(t, items) for t, items in cols)
    legal_links = [
        ("Mentions légales", "legal/notice/"),
        ("Documents PDF", "legal/pdf/"),
        ("Confidentialité", "legal/privacy/"),
        ("Cookies", "legal/cookies/"),
        ("Conditions d'utilisation", "legal/terms/"),
        ("Licence", "legal/license/"),
        ("Marques", "legal/trademarks/"),
        ("Sécurité", "security/"),
        ("Code de conduite", "legal/code-of-conduct/"),
        ("Accessibilité", "legal/accessibility/"),
        ("DMCA", "legal/dmca/"),
    ]
    llinks = "".join('<a href="%s%s">%s</a>' % (rel, p, e(l)) for l, p in legal_links)
    llinks += '<button type="button" data-prefs-open>Préférences cookies</button>'
    return f"""
<footer class="site-footer">
  <div class="container">
    <div class="footer-grid">
      <div class="footer-brand">
        <img src="{rel}assets/img/logo.png" alt="Frython™" width="61" height="70">
        <p>Le langage de programmation français, natif et rapide. Écrit en Rust, sans Python à l'exécution.</p>
        <div class="footer-badges">
          <span class="badge">MIT</span>
          <span class="badge">Rust natif</span>
          <span class="badge">v{VERSION}</span>
        </div>
        <div class="footer-status"><span class="dot dot-pulse"></span> Vercel · en ligne</div>
        <div class="footer-sponsor">
          <span class="footer-sponsor-label">Soutenir Frython™</span>
          <span class="sponsor-embed">{SPONSOR_BUTTON}</span>
        </div>
      </div>
      {cols_html}
    </div>
    <div class="legal-bar">
      <span>© 2026 Frython™ · Code source sous <a href="{rel}legal/license/">licence MIT</a> · <a href="{rel}legal/trademarks/">marque &amp; logo</a></span>
      <div class="legal-links">{llinks}</div>
    </div>
  </div>
</footer>"""


def layout(*, title, desc, path, body, rel, active="", page_js="", extra_head="", jsonld=None, body_class="", noindex=False, canonical=None, og_type="website", head_start=""):
    canonical_url = canonical or (SITE + path)
    robots = "noindex, follow" if noindex else "index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1"
    og_title = title if len(title) <= 70 else title.split("—")[0].strip()
    ld = ""
    if jsonld:
        ld = '<script type="application/ld+json">%s</script>' % json.dumps(jsonld, ensure_ascii=False, separators=(",", ":"))
    js = '<script src="%sassets/js/search-index.js?v=%s" defer></script>\n<script src="%sassets/js/site.js?v=%s" defer></script>' % (rel, VERSION, rel, asset_rev("assets/js/site.js"))
    if page_js:
        js += "\n" + page_js.replace("{rel}", rel)
    return f"""<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="utf-8">
{head_start}<script>document.documentElement.classList.add("js");</script>
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{e(title)}</title>
<meta name="description" content="{e(desc)}">
<meta name="author" content="Arthur Godart">
<meta name="theme-color" content="#101622">
<meta name="color-scheme" content="dark">
<meta name="robots" content="{robots}">
<link rel="canonical" href="{e(canonical_url)}">
<link rel="icon" type="image/png" sizes="32x32" href="{rel}assets/img/favicon-32.png">
<link rel="icon" type="image/png" sizes="48x48" href="{rel}assets/img/favicon-48.png">
<link rel="apple-touch-icon" sizes="180x180" href="{rel}assets/img/favicon-180.png">
<link rel="alternate" type="application/rss+xml" title="Blog Frython" href="{rel}feed.xml">
<link rel="alternate" type="text/plain" title="Frython pour IA (llms.txt)" href="{rel}llms.txt">
<meta property="og:type" content="{og_type}">
<meta property="og:site_name" content="Frython™">
<meta property="og:locale" content="fr_FR">
<meta property="og:title" content="{e(og_title)}">
<meta property="og:description" content="{e(desc)}">
<meta property="og:url" content="{e(canonical_url)}">
<meta property="og:image" content="{SITE}assets/img/og-image.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="Frython™ — le langage de programmation français, natif et rapide">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="{e(og_title)}">
<meta name="twitter:description" content="{e(desc)}">
<meta name="twitter:image" content="{SITE}assets/img/og-image.png">
<link rel="stylesheet" href="{rel}assets/css/site.css?v={asset_rev('assets/css/site.css')}">
{extra_head}
{ld}
</head>
<body{f' class="{e(body_class)}"' if body_class else ''}>
<a class="skip-link" href="#contenu">Aller au contenu principal</a>
{header(rel, active)}
<main id="contenu">
{body}
</main>
{footer(rel)}
{search_modal()}
{prefs_modal(rel)}
<div class="toast" id="toast" role="status" aria-live="polite"></div>
<script>window.FRYTHON_ROOT = {json.dumps(rel)};</script>
{js}
</body>
</html>
"""


def page_hero(title, lead, crumbs, meta_html="", rel="../"):
    cr = []
    for i, (label, href) in enumerate(crumbs):
        if href is None:
            cr.append('<span aria-current="page">%s</span>' % e(label))
        else:
            cr.append('<a href="%s%s">%s</a>' % (rel, href, e(label)))
    crumbs_html = '<span aria-hidden="true">/</span>'.join(cr)
    meta = '<div class="page-hero-meta">%s</div>' % meta_html if meta_html else ""
    return f"""
<section class="page-hero">
  <div class="page-hero-bg" aria-hidden="true"></div>
  <div class="ambient-grid" aria-hidden="true"></div>
  <div class="container">
    <nav class="breadcrumbs" aria-label="Fil d'Ariane">{crumbs_html}</nav>
    <h1>{title}</h1>
    <p class="lead">{lead}</p>
    {meta}
  </div>
</section>"""


def shared_tabs(scope_id, items, aria_label="Onglets"):
    """items : liste de (key, label). Le premier est actif."""
    pill = '<span class="tabs-pill" aria-hidden="true"></span>'
    btns = []
    for i, (key, label) in enumerate(items):
        active = i == 0
        btns.append(
            '<button class="tab-btn%s" type="button" role="tab" id="%s-tab-%s" aria-controls="%s-panel-%s" aria-selected="%s" tabindex="%s" data-tab-panel="%s">%s</button>'
            % (" is-active" if active else "", scope_id, key, scope_id, key, "true" if active else "false", "0" if active else "-1", e(key), label)
        )
    return '<div class="tabs" role="tablist" aria-label="%s" data-tabs>%s%s</div>' % (e(aria_label), pill, "".join(btns))


def tab_panel(scope_id, key, content, active=False, extra_class=""):
    return (
        '<div class="tab-panel%s%s" id="%s-panel-%s" role="tabpanel" aria-labelledby="%s-tab-%s" data-tab-panel-id="%s">%s</div>'
        % (" is-active" if active else "", (" " + extra_class) if extra_class else "", scope_id, key, scope_id, key, e(key), content)
    )


def toc_nav(items):
    """items : liste de (id_ancre, libellé). L'indicateur coulissant est dans .toc-list."""
    links = "".join('<a href="#%s">%s</a>' % (e(i), e(l)) for i, l in items)
    return '<nav class="toc-list" aria-label="Sur cette page"><span class="toc-indicator" aria-hidden="true"></span>%s</nav>' % links


def write(path, content):
    p = DOCS / path
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(content, encoding="utf-8", newline="\n")
