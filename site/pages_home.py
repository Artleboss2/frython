# -*- coding: utf-8 -*-
"""Page d'accueil."""
import json
from site_core import (
    SITE, VERSION, DATE_FR, REPO, ISSUES, RELEASES, RELEASE_TAG, DL_SETUP, DL_EXE, DL_SUMS,
    SHA_SETUP, SHA_EXE, SIZE_EXE_COURT, SPONSOR_BUTTON, code_block, callout, table, icon, e, layout, shared_tabs, tab_panel,
    highlight, esc,
)
from contenu_docs import FAQ
from search_index import add, strip_html, excerpt

HERO = {
    "order": ["hello", "fibonacci", "journal"],
    "examples": {
        "hello": {
            "label": "Bonjour",
            "file": "bonjour.fy",
            "code": """# bonjour.fy
prenom = "le monde"
afficher(f"Bonjour {prenom} ! 🐓")

langages = ["français", "natif", "rapide"]
pour mot dans langages:
    afficher("- " + mot)""",
            "output": "Bonjour le monde ! 🐓\n- français\n- natif\n- rapide",
            "meta": "0,01 s · <strong>natif</strong> · aucun Python à l'exécution",
        },
        "fibonacci": {
            "label": "Fibonacci",
            "file": "fibonacci.fy",
            "code": """déf fibonacci(n):
    si n <= 1:
        retourner n
    retourner fibonacci(n - 1) + fibonacci(n - 2)

afficher(fibonacci(35))   # 9227465""",
            "output": "9227465",
            "meta": "0,015 s · <strong>178×</strong> plus rapide que CPython 3.14 (palier entier mémoïsé)",
        },
        "journal": {
            "label": "Journal",
            "file": "journal.fy",
            "code": """importer fichiers
importer parallelisme

tmp = fichiers.dossier_temporaire()
chemin = fichiers.joindre(fichiers.joindre(tmp, "frython_bench"), "journal.log")
motif = "^(\\\\d+\\\\.\\\\d+\\\\.\\\\d+\\\\.\\\\d+) - - \\\\[[^\\\\]]+\\\\] \\"(?:GET|POST) [^\\"]*\\" (\\\\d{3})"

resultat = parallelisme.analyser_journal(chemin, motif, 1, 2, 404)
afficher(resultat["lignes"], resultat["erreurs"], longueur(resultat["top"]))""",
            "output": "2000000 239346 10",
            "meta": "0,34 s · <strong>10,8×</strong> plus rapide · threads natifs",
        },
    },
}


def fr(x, d=1):
    s = ("%." + str(d) + "f") % x
    return s.replace(".", ",")


RUNTIME_ROWS = [
    ("boucle", "10 000 000 d'itérations", 0.4142, 3.6596, "8,8× plus rapide", False),
    ("crible", "Ératosthène, n = 6 000 000", 0.6683, 4.1178, "6,2× plus rapide", False),
    ("comprehension", "36 M d'itérations + tri de 1,2 M", 0.3725, 4.2177, "11,3× plus rapide", False),
    ("matrices", "Multiplication 260 × 260", 0.7273, 5.0168, "6,9× plus rapide", False),
    ("fibonacci", "Récursif naïf fib(35), mémoïsé côté Frython", 0.0151, 2.6920, "178× plus rapide", False),
    ("journal", "2 M de lignes, regex + threads", 0.3391, 3.6589, "10,8× plus rapide", False),
    ("images", "20 images 640×480, niveaux de gris", 0.1175, 5.5444, "47× plus rapide", False),
    ("empreintes", "SHA-256 de 50 000 fichiers + doublons", 2.8551, 10.9079, "3,8× plus rapide", False),
]

MEMORY_ROWS = [
    ("boucle", "Pic de mémoire de travail", 3.8, 10.1, None, False),
    ("crible", "Pic de mémoire de travail", 9.4, 55.8, None, False),
    ("comprehension", "Pic de mémoire de travail", 104.5, 524.0, None, False),
    ("matrices", "Pic de mémoire de travail", 7.1, 14.2, None, False),
    ("fibonacci", "Pic de mémoire de travail", 3.8, 10.1, None, False),
    ("journal", "Pic de mémoire de travail", 5.1, 13.2, None, False),
    ("images", "Pic de mémoire de travail", 7.6, 17.2, None, False),
    ("empreintes", "Pic de mémoire de travail", 24.6, 28.7, None, False),
]


def bench_rows(rows, unit, decimals):
    html = []
    for name, desc, fy, py, gain, neutral in rows:
        mx = max(fy, py)
        wfy = fy / mx * 100
        wpy = py / mx * 100
        if gain is None:
            if fy < py:
                gain = fr(py / fy, 1) + "× moins de mémoire"
                neutral = False
            else:
                gain = fr(fy / py, 1) + "× plus de mémoire"
                neutral = True
        html.append(
            f"""<div class="bench-row">
  <div class="bench-name"><strong>{e(name)}</strong><small>{e(desc)}</small></div>
  <div class="bench-bars">
    <div class="bar-line is-fy"><span class="bar-tag" title="Frython">FY</span><div class="bar-track"><span class="bar-fill fy" style="--w:{wfy:.1f}%"></span></div><span class="bar-value">{fr(fy, decimals)} {unit}</span></div>
    <div class="bar-line"><span class="bar-tag" title="CPython 3.14.3">PY</span><div class="bar-track"><span class="bar-fill py" style="--w:{wpy:.1f}%"></span></div><span class="bar-value">{fr(py, decimals)} {unit}</span></div>
  </div>
  <span class="bench-gain{' neutral' if neutral else ''}">{e(gain)}</span>
</div>"""
        )
    return "".join(html)


def command_row(cmd, prompt="PS>"):
    return (
        '<div class="command-row"><code><span class="cmd-prompt">%s</span>%s</code>'
        '<button class="copy-btn" type="button" data-copy aria-label="Copier la commande">%s Copier</button></div>'
        % (e(prompt), e(cmd), icon("copy", 13))
    )


def build():
    hello = HERO["examples"]["hello"]
    hero_tabs = "".join(
        '<button type="button" role="tab" class="%s" aria-selected="%s" data-hero-tab="%s">%s</button>'
        % ("is-active" if k == "hello" else "", "true" if k == "hello" else "false", k, e(HERO["examples"][k]["label"]))
        for k in HERO["order"]
    )
    hero_json = json.dumps(HERO, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")

    hero = f"""
<section class="hero" id="accueil">
  <div class="hero-bg" aria-hidden="true"><div class="ambient-grid"></div></div>
  <div class="container hero-grid">
    <div class="hero-copy reveal">
      <div class="hero-badge"><span class="badge badge-solid badge-new">Nouveau</span><span>Frython™ {VERSION} · stable · {DATE_FR}</span></div>
      <h1>Le code parle français.<span class="line gradient-text">Nativement.</span></h1>
      <p class="hero-sub">Frython™ est un langage de programmation <strong>autonome, écrit en Rust</strong> : une syntaxe Python claire, des mots-clés français, une vraie machine virtuelle et des modules natifs — <strong>sans Python à l'exécution</strong>.</p>
      <div class="hero-ctas">
        <a class="btn btn-primary btn-lg magnetic" href="docs/#demarrage-rapide">{icon('zap', 17)}<span>Commencer en 2 minutes</span></a>
        <a class="btn btn-secondary btn-lg" href="playground/">{icon('play', 15)}<span>Essayer dans le navigateur</span></a>
      </div>
      <ul class="hero-meta">
        <li>{icon('check', 14)} Licence MIT</li>
        <li>{icon('check', 14)} Windows · Linux · macOS (sources)</li>
        <li>{icon('check', 14)} Binaire autonome {SIZE_EXE_COURT}</li>
      </ul>
      <div class="hero-stats">
        <div class="hero-stat"><strong>178×</strong><span>plus rapide que CPython sur fib(35)</span></div>
        <div class="hero-stat"><strong>47×</strong><span>sur les filtres d'images en niveaux de gris</span></div>
        <div class="hero-stat"><strong>8 / 8</strong><span>benchmarks devant CPython 3.14.3</span></div>
        <div class="hero-stat"><strong>0</strong><span>dépendance externe à l'exécution</span></div>
      </div>
    </div>
    <div class="hero-demo reveal" data-hero-demo aria-label="Démonstration animée de Frython">
      <div class="demo-top">
        <span class="demo-dots" aria-hidden="true"><span></span><span></span><span></span></span>
        <div class="demo-tabs" role="tablist" aria-label="Exemples Frython">{hero_tabs}</div>
        <span class="demo-status"><span class="dot"></span> session locale</span>
      </div>
      <div class="demo-editor">
        <div class="demo-gutter" id="hero-gutter" aria-hidden="true">{''.join(str(i) + '\n' for i in range(1, len(hello['code'].split('\n')) + 1))}</div>
        <pre class="demo-code"><code id="hero-code">{highlight(hello['code'], 'frython')}</code><span class="type-cursor" id="hero-cursor" style="display:none"></span></pre>
      </div>
      <div class="demo-terminal" id="hero-terminal">
        <div class="terminal-head"><span>terminal</span><span><span id="hero-run-file">bonjour.fy</span> · sortie du programme</span></div>
        <pre><span class="term-prompt">$ </span>frython <span id="hero-command-file">bonjour.fy</span>
<span id="hero-output">{e(hello['output'])}</span></pre>
      </div>
      <div class="demo-foot">
        <span class="demo-meta" id="hero-meta">{hello['meta']}</span>
        <button class="btn btn-ghost btn-xs" type="button" id="hero-replay">{icon('refresh', 13)} Relancer</button>
      </div>
    </div>
  </div>
</section>"""

    pillars_data = [
        ("terminal", "Automatisation &amp; scripts", "Remplacez les scripts jetables par du Frython lisible : boucles, compréhensions, fichiers, exceptions et f-strings, exécutés sans Python."),
        ("database", "Données &amp; journaux", "Regex natif, SHA-256 en flux et analyse de millions de lignes de journal sur tous les cœurs, sans bibliothèque externe."),
        ("image", "Images &amp; calcul parallèle", "Lecture PPM, niveaux de gris, flou et contours pixel par pixel, répartis sur de vrais threads natifs sans GIL."),
        ("cpu", "Outils CLI haute performance", f"Un binaire Rust de {SIZE_EXE_COURT}, un démarrage en 13 ms, un REPL, des paquets .fy et des messages d'erreur en français."),
    ]
    pillars = f"""
<section class="section pillars" id="cas-usage">
  <div class="container">
    <div class="section-head centered reveal">
      <div class="eyebrow">Cas d'usage</div>
      <h2>Un langage pour les scripts qui comptent vraiment.</h2>
      <p>Frython {VERSION} affine la mémoire des textes et des listes, et se concentre sur ce qu'il fait bien : le calcul, les fichiers, les journaux, les images et l'automatisation native. Pas de promesses en l'air.</p>
    </div>
    <div class="pillars-grid" data-reveal-group>
      {''.join(f'<article class="pillar reveal"><div class="pillar-icon">{icon(ic, 19)}</div><div class="pillar-body"><h3>{title}</h3><p>{desc}</p></div></article>' for ic, title, desc in pillars_data)}
    </div>
    <p class="small muted center mt-3">Web &amp; API, <code>async/await</code>, IA intégrée et interopérabilité C/Python ne sont pas dans la version {VERSION} : elles restent hors périmètre tant qu'elles ne sont pas réellement disponibles.</p>
  </div>
</section>"""

    features = [
        ("zap", "Vitesse native", "Machine virtuelle à super-instructions, palier entier 64 bits et mémoïsation automatique de la récursion numérique : <code>fib(35)</code> en 0,015 s, huit benchmarks devant CPython 3.14.3.", "Performance"),
        ("sparkles", "Syntaxe française, zéro friction", "Mots-clés (<code>si</code>, <code>tantque</code>, <code>pour</code>, <code>déf</code>), fonctions, méthodes, modules et erreurs en français. Les alias anglais restent acceptés.", "Langage"),
        ("shield", "Mémoire déterministe, sans GIL", "Valeurs compactes de 16 octets, textes allégés (<code>Rc&lt;Box&lt;str&gt;&gt;</code>), listes d'entiers et de booléens compactes, libération déterministe, pas de ramasse-miettes. Les threads natifs <code>std::thread::scope</code> travaillent sur tous les cœurs sans verrou global.", "Système"),
        ("layers", "Tooling tout-en-un", "Un <code>frython.exe</code> allégé : REPL multi-lignes, <code>--mots-cles</code>, <code>frython --install NOM</code> (sans <code>.fy</code>, via <code>fryfri.exe</code>), <code>--ajouter-paquet</code>, installateur Windows et association des fichiers <code>.fy</code>.", "Outils"),
        ("cpu", "Modules natifs en Rust", "Regex UTF-8, SHA-256, fichiers, images PPM et parallélisme intégrés au binaire, sans crate externe ni dépendance à l'exécution.", "Bibliothèque"),
        ("compass", "Zéro configuration", "Installez, écrivez un fichier <code>.fy</code>, exécutez. Les paquets sont de simples dossiers avec <code>__init__.fy</code> et les IA disposent de <code>llms.txt</code>.", "Démarrage"),
    ]
    features_html = f"""
<section class="section section-alt" id="fonctionnalites">
  <div class="container">
    <div class="section-head centered reveal">
      <div class="eyebrow">Avantages techniques</div>
      <h2>La rigueur d'un langage natif,<br>la clarté du français.</h2>
      <p>Six choix d'ingénierie qui définissent Frython {VERSION}, sans maquillage : ce qui est décrit ici est livré dans le binaire.</p>
    </div>
    <div class="feature-grid" data-reveal-group>
      {''.join(f'<article class="spotlight-card reveal"><div class="feature-icon">{icon(ic, 20)}</div><h3>{t}</h3><p>{p}</p><span class="feature-tag">{tag}</span></article>' for ic, t, p, tag in features)}
    </div>
  </div>
</section>"""

    # Comparatif de syntaxe
    cmp_journal_fy = '''importer fichiers
importer parallelisme

tmp = fichiers.dossier_temporaire()
chemin = fichiers.joindre(fichiers.joindre(tmp, "frython_bench"), "journal.log")
motif = "^(\\\\d+\\\\.\\\\d+\\\\.\\\\d+\\\\.\\\\d+) - - \\\\[[^\\\\]]+\\\\] \\"(?:GET|POST) [^\\"]*\\" (\\\\d{3})"
r = parallelisme.analyser_journal(chemin, motif, 1, 2, 404)
afficher(r["lignes"], r["erreurs"], longueur(r["top"]))'''
    cmp_journal_py = '''import os, re, tempfile

base = os.path.join(tempfile.gettempdir(), "frython_bench")
chemin = os.path.join(base, "journal.log")
motif = re.compile(r'^(\\d+\\.\\d+\\.\\d+\\.\\d+) - - \\[[^\\]]+\\] '
                   r'"(?:GET|POST) [^"]*" (\\d{3})')

lignes = erreurs = 0
comptes = {}
with open(chemin, "r", encoding="utf-8", errors="replace") as f:
    for ligne in f:
        lignes += 1
        m = motif.match(ligne)
        if m is None:
            continue
        if m.group(2) == "404":
            erreurs += 1
        comptes[m.group(1)] = comptes.get(m.group(1), 0) + 1
top = sorted(comptes.items(), key=lambda kv: (-kv[1], kv[0]))[:10]
print(lignes, erreurs, len(top))'''
    cmp_crible_fy = '''déf crible(n):
    drapeaux = [Vrai] * (n + 1)
    drapeaux[0] = Faux
    drapeaux[1] = Faux
    p = 2
    tantque p * p <= n:
        si drapeaux[p]:
            j = p * p
            tantque j <= n:
                drapeaux[j] = Faux
                j += p
        p += 1
    premiers = []
    pour i dans intervalle(2, n + 1):
        si drapeaux[i]:
            premiers.ajouter(i)
    retourner premiers

afficher(crible(50))'''
    cmp_crible_py = '''def crible(n):
    drapeaux = [True] * (n + 1)
    drapeaux[0] = False
    drapeaux[1] = False
    p = 2
    while p * p <= n:
        if drapeaux[p]:
            j = p * p
            while j <= n:
                drapeaux[j] = False
                j += p
        p += 1
    premiers = []
    for i in range(2, n + 1):
        if drapeaux[i]:
            premiers.append(i)
    return premiers

print(crible(50))'''
    cmp_classe_fy = '''classe Compteur:
    déf __init__(soi, depart=0):
        soi.valeur = depart
    déf ajouter(soi, x):
        soi.valeur += x
        retourner soi.valeur

c = Compteur()
afficher(c.ajouter(5))
essayer:
    x = 1 // 0
sauf ErreurDivisionZero:
    afficher("Division par zéro évitée")'''
    cmp_classe_py = '''class Compteur:
    def __init__(self, depart=0):
        self.valeur = depart
    def ajouter(self, x):
        self.valeur += x
        return self.valeur

c = Compteur()
print(c.ajouter(5))
try:
    x = 1 // 0
except ZeroDivisionError:
    print("Division par zéro évitée")'''

    def compare_pane(title, sub, code, file, lang, is_fy=False):
        return (
            '<div class="compare-pane"><div class="pane-label%s"><span>%s</span><small>%s</small></div>%s</div>'
            % (" is-fy" if is_fy else "", title, sub, code_block(code, lang, file, compact=True))
        )

    compare_panels = [
        ("journal", "Analyse de journal", compare_pane("Frython", "regex + threads natifs", cmp_journal_fy, "journal.fy", "frython", True) + compare_pane("Python 3", "stdlib, un cœur", cmp_journal_py, "journal.py", "python")),
        ("crible", "Crible d'Ératosthène", compare_pane("Frython", "mots-clés français", cmp_crible_fy, "crible.fy", "frython", True) + compare_pane("Python 3", "même algorithme", cmp_crible_py, "crible.py", "python")),
        ("classes", "Classes & exceptions", compare_pane("Frython", "classe, soi, essayer/sauf", cmp_classe_fy, "compteur.fy", "frython", True) + compare_pane("Python 3", "class, self, try/except", cmp_classe_py, "compteur.py", "python")),
    ]
    compare_section = f"""
<section class="section" id="comparatif">
  <div class="container" data-tabs-scope>
    <div class="section-head centered reveal">
      <div class="eyebrow">Comparatif de syntaxe</div>
      <h2>Familier pour qui connaît Python.<br>Lisible pour tout francophone.</h2>
      <p>Trois programmes réels, côte à côte. La logique est identique ; seuls les mots changent. Les extraits sont issus des benchmarks et de la documentation.</p>
    </div>
    <div class="compare-toolbar reveal" style="justify-content:center">
      {shared_tabs("cmp", [("journal", "Analyse de journal"), ("crible", "Crible d'Ératosthène"), ("classes", "Classes &amp; exceptions")], "Cas de comparaison")}
    </div>
    <div class="reveal">
      {''.join(tab_panel("cmp", k, f'<div class="compare-grid">{content}</div>', active=(i == 0)) for i, (k, label, content) in enumerate(compare_panels))}
    </div>
    <p class="small muted center mt-3">Note : l'analyse de journal Frython utilise <code>parallelisme.analyser_journal</code> (threads natifs) face à un programme Python sur bibliothèque standard ; le crible et les classes comparent du code équivalent.</p>
  </div>
</section>"""

    bench_panel_runtime = bench_rows(RUNTIME_ROWS, "s", 2)
    bench_panel_memory = bench_rows(MEMORY_ROWS, "Mo", 1)
    bench_panel_startup = """<div class="startup-grid">
  <div class="startup-card is-fy"><span class="badge">Frython {VERSION}</span><strong>13,0 ms</strong><span>Médiane sur 5 exécutions</span><p><code>frython.exe -c "passer"</code></p></div>
  <div class="startup-card"><span class="badge badge-muted">CPython 3.14.3</span><strong>60,9 ms</strong><span>Médiane sur 5 exécutions</span><p><code>python -c pass</code></p></div>
</div>
<p class="small muted mt-3">Soit un démarrage <strong>4,7× plus rapide</strong> pour un programme vide. Échantillons Frython : 16,8 · 12,9 · 13,1 · 11,5 · 13,0 ms ; CPython : 62,2 · 57,7 · 58,1 · 63,8 · 60,9 ms.</p>"""
    bench_section = f"""
<section class="section section-alt" id="benchmarks">
  <div class="container" data-tabs-scope>
    <div class="section-head centered reveal">
      <div class="eyebrow">Benchmarks transparents</div>
      <h2>Mesuré, pas promis.</h2>
      <p>Huit programmes comparés à CPython 3.14.3 sur la même machine Windows (4 cœurs). Temps d'exécution : meilleur de 3 exécutions. Mémoire : pic de mémoire de travail. Démarrage : médiane de 5 exécutions.</p>
    </div>
    <div class="bench-shell reveal">
      <div class="bench-top">
        {shared_tabs("bench", [("runtime", "Temps d'exécution"), ("memoire", "Mémoire"), ("demarrage", "Démarrage")], "Type de mesure")}
        <span class="bench-top-note">CPython 3.14.3 · Windows · 4 cœurs</span>
      </div>
      <div class="bench-body">
        {tab_panel("bench", "runtime", '<div class="bench-row bench-head" style="display:none"></div>' + bench_panel_runtime, active=True)}
        {tab_panel("bench", "memoire", bench_panel_memory)}
        {tab_panel("bench", "demarrage", bench_panel_startup)}
      </div>
      <div class="bench-foot">
        <span>{icon('github', 14)} Scripts reproductibles : <a href="{REPO}/tree/main/benchmarks" target="_blank" rel="noopener">benchmarks/ sur GitHub</a></span>
        <span><a href="docs/#benchmarks">Méthodologie complète</a></span>
      </div>
      <div class="bench-note"><strong>Note de mesure.</strong> Pour <code>journal</code>, <code>images</code> et <code>empreintes</code>, les scripts Frython utilisent les modules natifs Rust et leurs threads (<code>parallelisme.*</code>), tandis que les scripts Python s'appuient sur la bibliothèque standard (regex, <code>hashlib</code>, boucles Python) sans extension C. Ce sont des comparaisons de programmes complets, chacun avec ses outils intégrés ; les cinq autres benchmarks comparent du code de langage pur. Frython consomme aussi moins de mémoire que CPython sur les huit benchmarks, notamment <code>comprehension</code> (104 Mo contre 524 Mo), <code>crible</code> (9,4 Mo contre 56 Mo) et <code>empreintes</code> (25 Mo contre 29 Mo), grâce aux listes d'entiers et de booléens compactes, aux valeurs de 16 octets et à la libération déterministe. Pour <code>fibonacci</code>, le palier entier de Frython mémoïse automatiquement les fonctions récursives pures à un argument, alors que le script Python reste naïf : le même code source est exécuté, mais pas avec le même coût algorithmique à l'exécution. Les temps varient selon la charge de la machine.</div>
    </div>
  </div>
</section>"""

    # Installation CTA
    install_win_cmd = f'irm https://github.com/Artleboss2/frython/releases/download/v{VERSION}/Frython-Setup-{VERSION}.exe -OutFile "$env:TEMP\\Frython-Setup-{VERSION}.exe"; Start-Process "$env:TEMP\\Frython-Setup-{VERSION}.exe"'
    install_unix_cmd = "git clone https://github.com/Artleboss2/frython.git && cd frython/natif && cargo build --release"
    win_panel = (
        command_row(install_win_cmd, "PS>")
        + f"""<div class="install-steps"><ol>
<li>La commande télécharge l'installateur officiel dans le dossier temporaire puis le lance.</li>
<li>L'installateur ajoute <code>frython</code> au <code>PATH</code> et associe les fichiers <code>.fy</code>, sans droits administrateur.</li>
<li>Ouvrez un nouveau terminal et vérifiez : <code>frython --version</code>.</li>
</ol></div>
<div class="install-actions">
  <a class="btn btn-primary btn-sm" href="{DL_SETUP}">{icon('download', 14)} Installateur {VERSION}</a>
  <a class="btn btn-ghost btn-sm" href="{DL_EXE}">frython.exe portable ({SIZE_EXE_COURT})</a>
  <a class="btn btn-ghost btn-sm" href="download/">Guide complet</a>
</div>"""
    )
    unix_panel = (
        command_row(install_unix_cmd, "$")
        + f"""<div class="install-steps"><ol>
<li>Prérequis : Rust stable et une chaîne de compilation C.</li>
<li>Le binaire est produit dans <code>natif/target/release/frython</code>.</li>
<li>Les binaires précompilés publiés sont Windows uniquement ; Linux et macOS compilent depuis les sources.</li>
</ol></div>
<div class="install-actions">
  <a class="btn btn-secondary btn-sm" href="{REPO}" target="_blank" rel="noopener">{icon('github', 14)} Code source</a>
  <a class="btn btn-ghost btn-sm" href="docs/#installation">Documentation</a>
</div>"""
    )
    docker_panel = f"""<div class="install-steps" style="padding-top:18px">
{callout("info", "<p><strong>Aucune image Docker officielle n'est publiée à ce jour.</strong> Frython " + VERSION + " est distribué comme installateur Windows et binaire portable ; Linux et macOS compilent depuis les sources. Aucune commande <code>docker pull</code> factice n'est affichée ici.</p>")}
<ol style="margin-top:12px"><li>Utilisez l'installateur Windows ou compilez depuis les sources.</li>
<li>Pour conteneuriser vous-même, partez d'une image Rust pour compiler <code>natif/</code> puis copiez le binaire dans une image légère.</li></ol></div>
<div class="install-actions"><a class="btn btn-secondary btn-sm" href="download/">Voir les téléchargements</a></div>"""
    install_section = f"""
<section class="install-section" id="installer">
  <div class="ambient-grid" aria-hidden="true"></div>
  <div class="container install-grid" data-tabs-scope>
    <div class="install-copy reveal">
      <div class="eyebrow">Installation rapide</div>
      <h2>Deux minutes,<br>pas une de plus.</h2>
      <p>Un installateur Windows sans droits administrateur, ou un simple <code>frython.exe</code> à poser où vous voulez. Aucun Python à installer, aucune dépendance à télécharger.</p>
      <ul class="hero-meta">
        <li>{icon('check', 14)} Licence MIT</li>
        <li>{icon('check', 14)} SHA-256 publié</li>
        <li>{icon('check', 14)} Désinstallation propre</li>
      </ul>
      <div class="hero-ctas">
        <a class="btn btn-primary magnetic" href="download/">{icon('download', 15)} Toutes les options</a>
        <a class="btn btn-ghost" href="{RELEASE_TAG}" target="_blank" rel="noopener">Notes de version {VERSION}</a>
      </div>
      <div class="install-sponsor">
        <span class="sponsor-embed">{SPONSOR_BUTTON}</span>
      </div>
    </div>
    <div class="install-box reveal">
      <div class="install-tabs">{shared_tabs("install", [("windows", "Windows"), ("unix", "macOS &amp; Linux"), ("docker", "Docker")], "Système d'installation")}</div>
      {tab_panel("install", "windows", win_panel, active=True)}
      {tab_panel("install", "unix", unix_panel)}
      {tab_panel("install", "docker", docker_panel)}
    </div>
  </div>
</section>"""

    faq_jsonld = {
        "@type": "FAQPage",
        "mainEntity": [
            {"@type": "Question", "name": strip_html(q), "acceptedAnswer": {"@type": "Answer", "text": strip_html(a)}}
            for q, a in FAQ[:6]
        ],
    }
    jsonld = {
        "@context": "https://schema.org",
        "@graph": [
            {"@type": "WebSite", "name": "Frython™", "url": SITE, "inLanguage": "fr-FR", "description": "Site officiel du langage de programmation français Frython™."},
            {
                "@type": "SoftwareApplication", "name": "Frython™", "softwareVersion": VERSION,
                "applicationCategory": "DeveloperApplication", "operatingSystem": "Windows 10, Windows 11",
                "downloadUrl": DL_SETUP, "url": SITE + "download/", "license": SITE + "legal/license/",
                "offers": {"@type": "Offer", "price": "0", "priceCurrency": "EUR"},
                "author": {"@type": "Person", "name": "Arthur Godart"},
            },
            faq_jsonld,
        ],
    }

    body = hero + pillars + features_html + compare_section + bench_section + install_section
    html_page = layout(
        title="Frython™ — le langage de programmation français, natif et rapide",
        desc="Frython™ est un langage de programmation français écrit en Rust : syntaxe Python, mots-clés français, modules natifs, sans Python à l'exécution. Téléchargez Frython 3.5.0 ou essayez le Playground.",
        path="", rel="", active="", body=body,
        extra_head='<script>window.FRYTHON_HERO = ' + hero_json + ';</script>',
        jsonld=jsonld,
    )
    (__import__("site_core").DOCS / "index.html").write_text(html_page, encoding="utf-8", newline="\n")

    # Index de recherche — accueil
    add("home", "Accueil", "Frython — langage de programmation français natif", "Présentation, démo animée, cas d'usage, avantages, comparatif de syntaxe, benchmarks et installation rapide.", "", body="Frython Rust français natif Python modules natifs benchmarks installation", tags="accueil home langage rust")
    add("home", "Accueil · Démo", "Démo animée : bonjour, fibonacci, journal", "Trois exemples de code Frython avec sortie terminal : Bonjour, Fibonacci récursif fib(35), analyse de 2 millions de lignes de journal.", "#accueil", body="démo exemple fibonacci bonjour journal terminal")
    add("home", "Accueil · Cas d'usage", "Cas d'usage : automatisation, journaux, images, outils CLI", "Les quatre piliers d'utilisation de Frython 3.5.0 et ce qui reste hors périmètre (Web, API, IA).", "#cas-usage", body="cas usage automatisation scripts journaux données images calcul parallèle outils CLI")
    add("home", "Accueil · Avantages", "Six avantages techniques", "Vitesse native, syntaxe française, mémoire déterministe sans GIL, tooling tout-en-un, modules natifs Rust, zéro configuration.", "#fonctionnalites", body="avantages fonctionnalités vitesse native syntaxe française mémoire déterministe tooling modules natifs zéro configuration")
    add("home", "Accueil · Comparatif", "Comparatif de syntaxe Frython / Python", "Analyse de journal, crible d'Ératosthène, classes et exceptions : les mêmes programmes en Frython et en Python.", "#comparatif", body="comparatif syntaxe python crible classes exceptions journal")
    add("home", "Accueil · Benchmarks", "Benchmarks transparents : temps, mémoire, démarrage", "Graphiques animés des 8 benchmarks face à CPython 3.14.3, mémoire de travail et démarrage médian.", "#benchmarks", body="benchmarks performance temps exécution mémoire démarrage cpythons fib images journal")
    add("home", "Accueil · Installation", "Installation rapide : Windows, macOS & Linux, Docker", "Commandes d'installation pour Windows (PowerShell), compilation depuis les sources et état de Docker.", "#installer", body="installation installer windows macos linux docker powershell cargo")


if __name__ == "__main__":
    build()
