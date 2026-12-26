# -*- coding: utf-8 -*-
"""Articles du blog Frython et notes de version (changelog)."""
from site_core import code_block, callout, table, icon, REPO, ISSUES, DISCUSSIONS, RELEASES, DL_SETUP, DL_EXE, DL_SUMS, VERSION, SHA_SETUP, SHA_EXE, SHA_FRIFRI, SIZE_SETUP_COURT, SIZE_EXE_COURT, SIZE_FRIFRI_COURT

CATEGORIES = [
    ("release", "Release"),
    ("ingenierie", "Ingénierie"),
    ("tutoriel", "Tutoriel"),
    ("securite", "Sécurité"),
    ("communaute", "Communauté"),
]


def S(anchor, title, html):
    return {"id": anchor, "title": title, "html": html}


def A(slug, title, category, date_iso, date_fr, read_time, excerpt, lead, sections, featured=False):
    cat_label = dict(CATEGORIES)[category]
    return {
        "slug": slug, "title": title, "category": category, "category_label": cat_label,
        "date_iso": date_iso, "date_fr": date_fr, "read_time": read_time, "excerpt": excerpt,
        "lead": lead, "sections": sections, "featured": featured,
        "path": "blog/%s/" % slug,
    }


ARTICLES = []

ARTICLES.append(A(
    "frython-3-5-1-telechargement-natif",
    "Frython 3.5.1 : téléchargement natif, reprise et paquets plus rapides",
    "release",
    "2026-12-26", "26 décembre 2026", "4 min",
    "Frython 3.5.1 remplace curl par un téléchargeur natif WinHTTP : flux sur disque, reprise Range, réessais et segments parallèles au-delà de 16 Mio. La mise à jour installe frython.exe et fryfri.exe, et --install télécharge fryfri.exe s'il manque.",
    "Frython 3.5.1 corrige la mise à jour de la 3.5.0 et accélère les téléchargements. Les paquets ne lancent plus de processus curl : un module Rust commun écrit directement sur le disque, reprend après une coupure et découpe les gros fichiers en segments parallèles. Sur la machine de test, avec DNS chaud, un paquet de 16,7 Ko passe de 0,8 s à 86–97 ms ; selon les essais, le temps observé va de 0,4 à 1,5 s.",
    [
        S("winhttp", "Fini curl, place à WinHTTP", """
<p>Sous Windows, <code>frython --update</code> et <code>fryfri</code> lançaient un processus <code>curl</code> pour chaque téléchargement. La 3.5.1 utilise un module Rust commun, <code>natif/src/telechargement.rs</code>, qui appelle WinHTTP directement : DNS et TLS du système, redirections automatiques et aucune dépendance externe.</p>
<p>Les petits paquets sont surtout limités par le DNS et la poignée de main TLS, pas par leurs octets. En gardant la connexion dans le processus, <code>fryfri --installer encodage_texte</code> télécharge 16,7 Ko en <strong>86 à 97 ms</strong> (172 à 193 Ko/s) avec DNS chaud, contre 0,8 s avec l'ancien téléchargeur <code>curl</code> ; selon la charge du réseau et du DNS, le temps observé va de 0,4 à 1,5 s.</p>
"""),
        S("reprise", "Reprise, réessais et segments parallèles", """
<p>Le fichier est écrit en flux avec un tampon de 256 Kio, sans jamais être chargé entier en mémoire. Si la connexion coupe, le téléchargement reprend à l'octet suivant avec l'en-tête <code>Range</code>. Les erreurs temporaires (429, 500, 502, 503, 504) sont réessayées 4 fois avec une attente croissante (250, 500, 750 ms) ; un 404 échoue tout de suite et un 416 « déjà complet » est accepté.</p>
<p>Au-delà de <strong>16 Mio</strong>, si le serveur annonce <code>Accept-Ranges: bytes</code>, le fichier est découpé en 4 à 8 segments téléchargés en parallèle sur plusieurs connexions. Chaque segment écrit directement à sa position dans le fichier. Le premier échec annule les autres segments, puis le téléchargeur revient à un flux unique. Pour un fichier de plusieurs Go, la mémoire reste donc constante : seuls les tampons des connexions sont en RAM.</p>
<p><code>fryfri</code> affiche maintenant la taille, la durée et le débit réels du transfert (par exemple « 16,7 Ko en 90 ms — 187 Ko/s »), et <code>frython --update</code> montre une ligne de progression dans un terminal.</p>
"""),
        S("mise-a-jour", "Mise à jour et install sans fryfri cassé", """
<p>La 3.5.0 avait retiré la copie intégrée de <code>fryfri</code> de <code>frython.exe</code>, mais <code>frython --update</code> ne remplaçait que <code>frython.exe</code>. Un utilisateur qui venait d'une version antérieure se retrouvait donc sans <code>fryfri.exe</code> : <code>frython --install cache_lru</code> échouait avec « fryfri.exe est introuvable ».</p>
<p>La 3.5.1 règle le problème des deux côtés. <code>frython --update</code> télécharge et installe <code>frython.exe</code> et <code>fryfri.exe</code> ensemble, avec vérification SHA-256 des deux fichiers et test <code>--version</code> avant remplacement. Et si <code>frython --install NOM</code> ne trouve pas <code>fryfri.exe</code> à côté de lui ni dans le <code>PATH</code>, il télécharge le binaire compagnon depuis la release de sa version, vérifie son SHA-256 et sa version, puis l'installe.</p>
<p>Le message de préparation de <code>fryfri</code> dit désormais « Frython prêt » au lieu de « Frython et curl prêts ».</p>
""" + callout("info", "<p><strong>Déjà en 3.5.0 :</strong> lancez <code>frython --update</code> une fois. Le nouveau <code>frython.exe</code> installe <code>fryfri.exe</code> au premier <code>frython --install</code>.</p>")),
        S("tests", "Tests", """
<p>Le module de téléchargement ajoute 14 tests exécutés pour chaque binaire : flux et reprise après coupure, téléchargement de 17 Mio en 8 segments avec contenu identique, annulation des autres segments sur un 403, repli sans <code>Range</code>, 416 déjà complet, réessai après 503, 404 immédiat, redirection 302 avec conservation de la plage de reprise, réponse 200 vide rejetée, lecture de texte, formats lisibles et vitesse calculée sur les seuls octets transférés.</p>
<p>La suite Rust passe à 31 tests pour <code>fryfri</code> et 42 tests pour <code>frython</code>. Les tests de mise à jour vérifient aussi le remplacement des deux binaires et l'annulation complète si l'empreinte de <code>frython.exe</code> ou de <code>fryfri.exe</code> est fausse.</p>
"""),
        S("telecharger", "Télécharger Frython 3.5.1", f"""
<p>La 3.5.1 ne change pas la syntaxe : remplacez le binaire ou relancez l'installateur Windows, ou tapez <code>frython --update</code>. Les paquets installés dans <code>~/.frython/paquets</code> sont conservés.</p>
{table(["Fichier", "Taille", "SHA-256"], [
    [f"<code>Frython-Setup-{VERSION}.exe</code>", SIZE_SETUP_COURT, f'<span class="small"><code>{SHA_SETUP}</code></span>'],
    ["<code>frython.exe</code>", SIZE_EXE_COURT, f'<span class="small"><code>{SHA_EXE}</code></span>'],
    ["<code>fryfri.exe</code>", SIZE_FRIFRI_COURT, f'<span class="small"><code>{SHA_FRIFRI}</code></span>'],
])}
<p>Les fichiers sont disponibles sur la <a href="{RELEASES}/tag/v{VERSION}" target="_blank" rel="noopener">page de la version {VERSION}</a> et sur la page <a href="../../download/">Téléchargements</a>, avec <code>SHA256SUMS.txt</code>. Sous PowerShell :</p>
{code_block('''Get-FileHash frython.exe -Algorithm SHA256
frython --version
# Frython 3.5.1 — Python en français 🐓 (natif, sans Python)''', "powershell", "PowerShell")}
"""),
    ],
    featured=True,
))

ARTICLES.append(A(
    "frython-3-5-0-memoire-affinee",
    "Frython 3.5.0 : des textes plus légers et un binaire allégé",
    "release",
    "2026-12-26", "26 décembre 2026", "6 min",
    "Frython 3.5.0 affine la mémoire des textes avec Rc<Box<str>>, unifie les listes compactes, ajoute le 9e benchmark texte et retire la copie intégrée de fryfri de frython.exe.",
    "Frython 3.5.0 est la version de l'audit 3.4.0 : elle s'attaque à un poste resté en retrait, les chaînes de caractères, et range la mécanique interne sans changer la syntaxe. Le pic de mémoire du nouveau benchmark texte descend de 62,7 à 57,4 Mo, et frython.exe perd 116 224 octets.",
    [
        S("chaines", "Chaînes plus légères : Rc<Box<str>>", f"""
<p>En 3.4.0, les listes d'entiers et de booléens étaient déjà compactes, mais chaque texte portait encore un emballage plus large que nécessaire. La 3.5.0 remplace <code>Rc&lt;String&gt;</code> par <code>Rc&lt;Box&lt;str&gt;&gt;</code> : <code>Value</code> garde un pointeur de 8 octets et l'en-tête de chaque texte perd 8 octets. Sur un programme qui stocke des centaines de milliers de chaînes, la différence se voit directement sur le pic de mémoire de travail.</p>
{code_block('''mots = [f"chaîne-numéro-{i}" pour i dans intervalle(300000)]
dictionnaire = ensemble()
pour i dans intervalle(60000):
    dictionnaire.ajouter(f"chaîne-numéro-{i}")
afficher(longueur(mots), longueur(dictionnaire))''', "frython", "texte.fy")}
<p>Ce programme est le cœur du nouveau 9e benchmark <code>benchmarks/texte.fy</code> : il construit 300 000 chaînes uniques, un dictionnaire de 60 000 mots et lance des recherches. Son pic de mémoire de travail passe de <strong>62,7 Mo en 3.4.0 à 57,4 Mo en 3.5.0</strong>, soit 5,3 Mo de moins. Le script <code>benchmarks/mesurer_memoire.py</code> mesure ce pic et accepte un binaire de référence pour comparer deux versions côte à côte.</p>
"""),
        S("listes", "Un seul chef pour les listes compactes", """
<p>Les listes d'entiers, de booléens et de valeurs savaient déjà devenir compactes, mais la règle était recopiée à plusieurs endroits avec un seuil de 64 parfois inclus, parfois exclu. La 3.5.0 regroupe la décision dans une seule fonction <code>compact()</code> et une seule constante <code>SEUIL_COMPACTAGE = 64</code>. Le comportement devient prévisible, et les conversions ne divergent plus d'un chemin de code à l'autre.</p>
"""),
        S("binaire", "frython.exe perd sa copie de fryfri", """
<p>Jusqu'à la 3.4.0, <code>frython.exe</code> embarquait une copie complète du code de <code>fryfri</code> pour la commande <code>frython --install</code>. La 3.5.0 retire cette copie : <code>frython --install</code> délègue à <code>fryfri.exe</code>, placé à côté de <code>frython.exe</code> ou dans le <code>PATH</code>. L'installateur Windows installe déjà les deux binaires.</p>
""" + table(["Binaire", "3.4.0", "3.5.0", "Écart"], [
    ["<code>frython.exe</code>", "1 506 304 octets", "1 390 080 octets", "−116 224 octets (−7,7 %)"],
]) + callout("info", "<p><strong>Mise à jour depuis une archive portable :</strong> si vous remplacez seulement <code>frython.exe</code>, ajoutez aussi <code>fryfri.exe</code> dans le même dossier pour continuer à utiliser <code>frython --install</code>. L'installateur et la page Téléchargements fournissent les deux fichiers.</p>")),
        S("memoire", "Les huit benchmarks mémoire restent devant CPython", f"""
<p>Le travail sur les textes ne touche pas l'avantage mémoire des listes compactes : sur les huit benchmarks historiques, Frython 3.5 consomme moins de mémoire que CPython 3.14.3. Pic de mémoire de travail mesuré :</p>
{table(["Benchmark", "Frython 3.5", "CPython 3.14.3"], [
    ["<code>boucle</code>", "3,8 Mo", "10,1 Mo"],
    ["<code>crible</code>", "9,4 Mo", "55,8 Mo"],
    ["<code>comprehension</code>", "104,5 Mo", "524 Mo"],
    ["<code>matrices</code>", "7,1 Mo", "14,2 Mo"],
    ["<code>fibonacci</code>", "3,8 Mo", "10,1 Mo"],
    ["<code>journal</code>", "5,1 Mo", "13,2 Mo"],
    ["<code>images</code>", "7,6 Mo", "17,2 Mo"],
    ["<code>empreintes</code>", "24,6 Mo", "28,7 Mo"],
])}
<p>Le pic du benchmark <code>texte</code> s'ajoute à cette liste : 57,4 Mo en 3.5.0 contre 62,7 Mo en 3.4.0. La mesure est reproductible avec <code>python benchmarks/mesurer_memoire.py --reference &lt;frython-3.4.0.exe&gt;</code>.</p>
"""),
        S("tests", "Tests et garde-fous", """
<p>La version ajoute des tests unitaires Rust pour les listes compactes : promotion au 64e élément, copie indépendante, tri en place, taille de <code>Value</code> de 16 octets et de <code>StrRc</code> de 8 octets. Un test d'intégration couvre aussi <code>frython --update</code> de bout en bout : téléchargement simulé, vérification SHA-256, remplacement du binaire et retour arrière en cas d'échec.</p>
<p>Le workflow GitHub Actions sert de garde-fou : tests Rust, 60 tests Python, 6 suites <code>.fy</code>, 49 exemples et vérification de cohérence des tailles et des empreintes. Le code mort, les paramètres ignorés et les branches dupliquées ont aussi été retirés.</p>
"""),
        S("telecharger", "Télécharger Frython 3.5.0", f"""
<p>La 3.5.0 ne change pas la syntaxe : remplacez le binaire ou relancez l'installateur Windows. Les paquets installés dans <code>~/.frython/paquets</code> sont conservés.</p>
{table(["Fichier", "Taille", "SHA-256"], [
    ["<code>Frython-Setup-3.5.0.exe</code>", "3,37 Mo", '<span class="small"><code>98c67a21e564e1c624aaa33839dba8b88b6e9a188d88aae8c3934daf2a03c0be</code></span>'],
    ["<code>frython.exe</code>", "1,39 Mo", '<span class="small"><code>35606e2fa67e27eb4ab73d4c925c6796c403c55f9ad8a8bf8c95f0be44025f65</code></span>'],
    ["<code>fryfri.exe</code>", "0,52 Mo", '<span class="small"><code>c3a0420579f7d9e0e0c5abe47b3dbf4fae98f1684d1ac863b1bbb050d3eccd68</code></span>'],
])}
<p>Les fichiers sont disponibles sur la <a href="https://github.com/Artleboss2/frython/releases/tag/v3.5.0" target="_blank" rel="noopener">page de la version 3.5.0</a> et sur la page <a href="../../download/">Téléchargements</a>, avec <code>SHA256SUMS.txt</code>. Sous PowerShell :</p>
{code_block('''Get-FileHash frython.exe -Algorithm SHA256
frython --version
# Frython 3.5.0 — Python en français 🐓 (natif, sans Python)''', "powershell", "PowerShell")}
"""),
    ],
    featured=False,
))

ARTICLES.append(A(
    "frython-3-4-0-listes-compactes",
    "Frython 3.4.0 : listes compactes et valeurs de 16 octets",
    "release",
    "2026-12-21", "21 décembre 2026", "6 min",
    "Les listes d'entiers et de booléens passent en stockage compact, les valeurs tiennent en 16 octets et le tri comme les recherches s'effectuent en place. Pic de mémoire de comprehension : 360,9 Mo → 104,5 Mo.",
    "Frython 3.4.0 est une version de mémoire. Elle change la façon dont les listes et les valeurs sont rangées en mémoire, sans modifier la syntaxe ni les fonctionnalités du langage. Le résultat est visible sur les huit benchmarks : Frython consomme désormais moins de mémoire que CPython 3.14.3 sur chacun d'eux.",
    [
        S("listes", "Des listes vraiment compactes", f"""
<p>Jusqu'à la version précédente, une liste d'entiers rangeait des <code>Value</code> de 24 octets. La 3.4.0 stocke les listes d'entiers dans un <code>Vec&lt;i64&gt;</code> compact — 8 octets par élément — et les listes de booléens dans un octet par élément. Les créations en série comme <code>[1] * n</code> et les compréhensions d'entiers en profitent directement.</p>
{code_block('''nombres = [i * i pour i dans intervalle(1_000_000)]
afficher(nombres[999_999], longueur(nombres))''', "frython", "listes_compactes.fy")}
<p>La conversion est déclenchée au-delà du seuil de 64 éléments ; une liste qui mélange plusieurs types reste une liste de valeurs classique. Les tests ajoutés en 3.5.0 protègent cette promotion, la copie indépendante et le tri en place.</p>
"""),
        S("valeurs", "Valeurs de 16 octets et tri en place", """
<p>Les variantes chaîne, module, type et nombre complexe n'élargissent plus <code>Value</code> à 24 octets : une assertion vérifiée à la compilation garantit la taille de 16 octets. Le tri simple des listes d'entiers, de chaînes et de booléens, sans argument <code>key</code>, s'effectue désormais en place. Les opérations <code>retirer</code>, <code>compter</code>, <code>indice</code>, <code>dans</code> et les comparaisons de listes évitent aussi la copie complète de la liste.</p>
""" + code_block('''nombres = [3, 1, 2]
nombres.trier()
afficher(nombres)          # [1, 2, 3]''', "frython", "tri_en_place.fy") + """
<p>Le résultat est le même qu'avant, mais sans allocer une seconde liste pour trier.</p>
"""),
        S("memoire", "Ce que la mémoire montre", f"""
<p>Le pic de mémoire de travail baisse sur quatre benchmarks :</p>
{table(["Benchmark", "Mesure précédente", "Frython 3.4.0", "CPython 3.14.3"], [
    ["<code>comprehension</code>", "360,9 Mo", "104,5 Mo", "524 Mo"],
    ["<code>matrices</code>", "10,2 Mo", "7,1 Mo", "14,2 Mo"],
    ["<code>images</code>", "9,3 Mo", "7,6 Mo", "17,2 Mo"],
    ["<code>empreintes</code>", "26,1 Mo", "24,6 Mo", "28,7 Mo"],
])}
<p>Sur les huit benchmarks, Frython 3.4.0 passe sous CPython 3.14.3 en mémoire : <code>boucle</code> 3,8 Mo contre 10,1 Mo, <code>crible</code> 9,4 Mo contre 55,8 Mo, <code>fibonacci</code> 3,8 Mo contre 10,1 Mo et <code>journal</code> 5,1 Mo contre 13,2 Mo. Les temps d'exécution des huit benchmarks comparés restent mesurés à l'avantage de Frython, avec <code>fib(35)</code> en 0,014 s grâce au palier entier mémoïsé.</p>
{callout("info", "<p><strong>Note de mesure.</strong> Pour <code>journal</code>, <code>images</code> et <code>empreintes</code>, les scripts Frython utilisent les modules natifs Rust et leurs threads, alors que les scripts Python s'appuient sur la bibliothèque standard sans extension C. La mémoire est le pic de mémoire de travail relevé pendant l'exécution du même script dans les deux langages.</p>")}
"""),
        S("mettre-a-jour", "Mettre à jour vers 3.4.0", f"""
<p>La 3.4.0 est compatible avec le code écrit pour la 2.4.0 : aucune syntaxe ne change. Remplacez <code>frython.exe</code> ou relancez l'installateur Windows ; les paquets de <code>~/.frython/paquets</code> sont conservés. La release publie <code>frython.exe</code>, <code>fryfri.exe</code>, <code>Frython-Setup-3.4.0.exe</code> et <code>SHA256SUMS.txt</code>.</p>
<p>Fichiers et notes d'origine : <a href="{RELEASES}/tag/v3.4.0" target="_blank" rel="noopener">page GitHub de la version 3.4.0</a>.</p>
"""),
    ],
))

ARTICLES.append(A(
    "frython-2-4-0-install-et-paquets",
    "Frython 2.4.0 : frython --install NOM et dix paquets 100 % Frython",
    "release",
    "2026-12-21", "21 décembre 2026", "6 min",
    "La commande frython --install attend maintenant seulement le nom du paquet, sans .fy. Dix nouveaux paquets Frython rejoignent le dépôt fryfri, et fryfri.exe entre dans la release et l'installateur.",
    "Frython 2.4.0 simplifie l'installation des paquets et étoffe le catalogue. Le binaire compagnon fryfri.exe devient un composant officiel de la release, et dix paquets écrits en Frython pur — sans aucun appel Python — arrivent dans le dépôt Artleboss2/fryfri.",
    [
        S("install", "frython --install NOM, sans .fy", f"""
<p>Avec la 2.4.0, <code>frython --install geometrie</code> suffit : le nom se donne seul, sans extension ni chemin. La commande, qui s'appuie encore sur le code <code>fryfri</code> intégré au binaire, récupère le fichier <code>paquets/geometrie/geometrie.fy</code> du dépôt <code>Artleboss2/fryfri</code>, vérifie sa structure, lance son script d'installation et l'installe dans <code>~/.frython/paquets/geometrie/</code>.</p>
{code_block('''frython --install geometrie          # nom du paquet seulement, sans .fy
frython --install donnees_json        # autre paquet du dépôt fryfri
frython --ajouter-paquet mon_paquet   # paquet local : dossier ou fichier .fy
frython --install mon_paquet.fy       # refusé : renvoie vers --ajouter-paquet''', "powershell", "PowerShell")}
<p>Un argument terminé par <code>.fy</code> ou contenant un chemin est refusé avec un message explicite qui renvoie vers <code>frython --ajouter-paquet</code>, réservé aux paquets locaux. Les alias <code>frython --installer NOM</code>, <code>frython -i NOM</code> et <code>fryfri --installer NOM</code> restent acceptés.</p>
<p>Chaque fichier <code>paquets/&lt;nom&gt;/&lt;nom&gt;.fy</code> est un paquet autonome généré automatiquement par GitHub Actions à partir du dossier <code>source/</code> du paquet. Le dépôt contient, à la sortie de la 2.4.0, 24 paquets : les 13 paquets officiels, <code>exemple</code> et les 10 nouveaux paquets 100 % Frython.</p>
"""),
        S("paquets", "Dix nouveaux paquets 100 % Frython", f"""
<p>Les dix paquets ajoutés en 2.4.0 fonctionnent tous sur des chaînes ou des structures Frython, sans appel Python et sans dépendance externe :</p>
{table(["Paquet", "Inspiré de", "Ce qu'il fait"], [
    ["<code>donnees_json</code>", "json", "Analyse et génère du JSON (objets, tableaux, chaînes, nombres, booléens, Rien)."],
    ["<code>texte_yaml</code>", "PyYAML", "Analyse et génère un sous-ensemble courant de YAML."],
    ["<code>chemins</code>", "pathlib, os.path", "Normalise, joint et analyse des chemins de fichiers sur chaînes."],
    ["<code>couleurs_terminal</code>", "colorama", "Produit des séquences ANSI : couleurs, styles et bandeaux."],
    ["<code>barre_progression</code>", "tqdm", "Formate barres de progression, débits, durées et temps restant."],
    ["<code>tableau_texte</code>", "tabulate", "Aligne des tableaux en texte (Unicode, ASCII, Markdown)."],
    ["<code>analyseur_html</code>", "BeautifulSoup", "Extrait balises, attributs, liens, images, tableaux et texte brut."],
    ["<code>videos</code>", "yt-dlp", "Analyse adresses vidéo, identifiants YouTube et manifestes M3U8."],
    ["<code>texte_emballage</code>", "textwrap", "Emballage, indentation, troncature, centrage et colonnes."],
    ["<code>configuration</code>", "configparser", "Lit et écrit des fichiers INI : sections, clés typées, fusion."],
])}
{code_block('''frython --install donnees_json
importer donnees_json

donnees = donnees_json.analyser('{"nom": "Frython", "version": 2}')
afficher(donnees["nom"])''', "frython", "essai_json.fy")}
<p>Le paquet <code>videos</code> illustre le choix du dépôt : il reconnaît les adresses <code>youtube.com/watch?v=ID</code>, <code>youtu.be/ID</code>, shorts, embed et live, analyse un manifeste HLS M3U8 et prépare un nom de fichier sûr, sans ouvrir de connexion réseau. Les neuf autres paquets suivent la même règle : des fonctions pures, testables, qui renvoient du texte ou des structures Frython.</p>
"""),
        S("fryfri-exe", "fryfri.exe dans la release et dans l'installateur", """
<p>La 2.4.0 publie pour la première fois <code>fryfri.exe</code> à côté de <code>frython.exe</code>, dans l'archive de release comme dans l'installateur Windows. L'installateur ajoute les deux binaires au <code>PATH</code>. <code>fryfri.exe</code> sert aussi hors de <code>frython --install</code> :</p>
""" + code_block('''fryfri --installer geometrie     # installer un paquet du dépôt
fryfri --desinstaller geometrie   # retirer un paquet installé
fryfri --paquets                    # lister les paquets installés''', "powershell", "PowerShell") + """
"""),
        S("benchmarks", "Performances et release", f"""
<p>Les performances restent celles de la 2.3.0 : sur les huit benchmarks comparés à CPython 3.14.3, Frython mène sur les huit, avec par exemple <code>boucle</code> en 0,47 s contre 4,05 s, <code>comprehension</code> en 0,46 s contre 5,25 s et <code>fib(35)</code> en 0,014 s contre 2,61 s. La note de mesure reste la même : <code>journal</code>, <code>images</code> et <code>empreintes</code> utilisent les modules natifs Rust et leurs threads côté Frython, et <code>fibonacci</code> bénéficie de la mémoïsation automatique du palier entier.</p>
<p>La release 2.4.0 publie <code>frython.exe</code>, <code>fryfri.exe</code>, <code>Frython-Setup-2.4.0.exe</code> et <code>SHA256SUMS.txt</code> : <a href="{RELEASES}/tag/v2.4.0" target="_blank" rel="noopener">page GitHub de la version 2.4.0</a>.</p>
"""),
    ],
))

ARTICLES.append(A(
    "frython-2-3-0-generateurs-et-coroutines",
    "Frython 2.3.0 : générateurs, coroutines et imports Python",
    "release",
    "2026-12-20", "20 décembre 2026", "7 min",
    "Générateurs avec rendement, blocs avec, coroutines asynchrone/attendre, .format(), modules .py et packages namespace : Frython 2.3.0 comble les grands écarts avec Python et accélère les compréhensions, SHA-256 et le multithread.",
    "Frython 2.3.0 est la version de compatibilité : elle ajoute les constructions Python qui manquaient encore et optimise plusieurs chemins internes. Les coroutines restent séquentielles, sans boucle d'événements intégrée, mais le langage couvre désormais générateurs, contextes, imports .py et paquets namespace.",
    [
        S("generateurs", "Générateurs paresseux avec rendement", f"""
<p>La 2.3.0 introduit les fonctions génératrices : elles produisent leurs valeurs une par une avec <code>rendement</code> (ou <code>yield</code>). L'objet générateur se parcourt avec <code>pour</code>, se convertit avec <code>liste()</code> et accepte <code>envoyer()</code> pour transmettre une valeur au code suspendu. La syntaxe <code>(x pour x dans ...)</code> reste acceptée et évaluée comme une liste, par souci de simplicité.</p>
{code_block('''déf compter_jusqua(n):
    pour i dans intervalle(n):
        rendement i

afficher(liste(compter_jusqua(4)))   # [0, 1, 2, 3]''', "frython", "generateur.fy")}
"""),
        S("avec", "Blocs avec et coroutines", f"""
<p>Le bloc <code>avec</code> (alias <code>with</code>) appelle les méthodes <code>__enter__</code>/<code>__exit__</code> d'un objet — ou <code>__entrer__</code>/<code>__sortir__</code> — et ferme automatiquement les fichiers. C'est le compagnon naturel des générateurs et des ressources à libérer.</p>
{code_block('''classe Zone:
    déf __init__(soi, nom):
        soi.nom = nom
    déf __enter__(soi):
        afficher("entrée", soi.nom)
        retourner soi
    déf __exit__(soi, type_erreur, erreur, trace):
        afficher("sortie", soi.nom)

avec Zone("demo") comme z:
    afficher("dans", z.nom)''', "frython", "bloc_avec.fy")}
<p>Les coroutines utilisent <code>asynchrone</code> et <code>attendre</code>. Elles s'exécutent séquentiellement : <code>attendre</code> lance la coroutine appelée et rend son résultat, sans boucle d'événements intégrée. Le langage ne prétend pas remplacer un moteur asynchrone complet ; il rend la syntaxe et l'exécution de base disponibles.</p>
{code_block('''asynchrone déf charger(nom):
    retourner "contenu:" + nom

asynchrone déf principal():
    texte = attendre charger("config")
    afficher(texte)

attendre principal()''', "frython", "coroutine.fy")}
"""),
        S("python", "format, eval/exec, imports .py et packages namespace", f"""
<p>La méthode <code>.format()</code> et son alias <code>.formater()</code> complètent les f-strings : <code>"{{}} et {{}}".format("un", "deux")</code> renvoie <code>un et deux</code>. Les fonctions intégrées <code>eval</code> et <code>exec</code> (alias <code>evaluer</code>/<code>executer</code>) sont disponibles pour les scripts qui en ont besoin.</p>
<p>Le chargeur de modules accepte maintenant les modules <code>.py</code> compatibles avec la syntaxe Frython (alias français ou anglais) et les packages namespace, c'est-à-dire les dossiers sans <code>__init__.fy</code> ni <code>__init__.py</code>. Les imports <code>de … importer</code> et <code>from … import *</code> suivent le comportement de Python. Les paquets Python externes qui exigent CPython ou une extension C ne sont toujours pas chargeables.</p>
{code_block('''afficher("{} et {}".format("un", "deux"))
afficher("{} et {}".formater("un", "deux"))''', "frython", "format.fy")}
"""),
        S("optimisations", "Optimisations : compréhensions, SHA-256 et threads", f"""
<p>La 2.3.0 ne fait pas que compléter le langage. Les compréhensions d'entiers passent par un chemin rapide, le calcul SHA-256 des gros fichiers utilise <code>mmap</code>, et le module <code>parallelisme</code> distribue le travail avec une file dynamique et un nombre de threads adapté aux cœurs disponibles. Les tests couvrent les générateurs, les blocs <code>avec</code>, les coroutines, <code>eval</code>, <code>.format()</code>, les modules <code>.py</code> et les packages namespace.</p>
{table(["Script", "Frython 2.3", "CPython 3.14.3", "Écart"], [
    ["<code>boucle</code> (10 M d'itérations)", "0,47 s", "4,05 s", "8,6×"],
    ["<code>crible</code> (n = 6 000 000)", "0,64 s", "4,12 s", "6,4×"],
    ["<code>comprehension</code> (36 M + tri 1,2 M)", "0,46 s", "5,25 s", "11,3×"],
    ["<code>matrices</code> (260 × 260)", "0,73 s", "6,18 s", "8,5×"],
    ["<code>fibonacci</code> (fib(35) récursif)", "0,014 s", "2,61 s", "186×"],
    ["<code>journal</code> (2 M de lignes, regex + threads)", "0,35 s", "3,92 s", "11,3×"],
    ["<code>images</code> (20 images 640 × 480, gris)", "0,14 s", "5,60 s", "40×"],
    ["<code>empreintes</code> (SHA-256 de 50 000 fichiers)", "3,11 s", "13,85 s", "4,5×"],
])}
{callout("warning", "<p><strong>Note de mesure.</strong> Pour <code>journal</code>, <code>images</code> et <code>empreintes</code>, Frython utilise ses modules natifs Rust et leurs threads, alors que les scripts Python s'appuient sur la bibliothèque standard sans extension C. Pour <code>fibonacci</code>, le palier entier mémoïse automatiquement les fonctions récursives pures à un argument, alors que le script Python reste naïf. Les cinq autres benchmarks comparent du code de langage pur.</p>")}
"""),
        S("mettre-a-jour", "Mettre à jour vers 2.3.0", f"""
<p>La 2.3.0 conserve la syntaxe et les paquets de la 2.2.x. Remplacez <code>frython.exe</code> ou relancez l'installateur Windows ; la release publie <code>frython.exe</code>, <code>Frython-Setup-2.3.0.exe</code> et <code>SHA256SUMS.txt</code>.</p>
<p>Fichiers et notes d'origine : <a href="{RELEASES}/tag/v2.3.0" target="_blank" rel="noopener">page GitHub de la version 2.3.0</a>.</p>
"""),
    ],
))

ARTICLES.append(A(
    "frython-2-2-1",
    "Frython 2.2.1 : regex UTF-8, paquets plus sûrs et VM affinée",
    "release",
    "2026-12-20", "20 décembre 2026", "5 min",
    "La version corrective de Frython 2.2 corrige le moteur regex sur les accents, sécurise la désinstallation des paquets et aligne le palier entier sur ses promesses.",
    "Quelques heures après Frython 2.2, un audit du nouveau code natif a relevé plusieurs défauts précis. La version 2.2.1 les corrige, sans changer la syntaxe ni les performances d'ensemble. Voici ce qui évolue concrètement pour les développeurs.",
    [
        S("corrections", "Ce qui change dans cette version", """
<p>Frython 2.2.1 a remplacé Frython 2.2 sans changer la syntaxe : elle conserve le palier entier, les modules natifs Rust, les paquets <code>.fy</code> et les huit benchmarks publiés avec la 2.2. Les correctifs portent sur quatre zones :</p>
<ul>
  <li><strong>Regex UTF-8</strong> : le point <code>.</code>, les classes de caractères et <code>\\b</code> fonctionnent désormais sur les caractères accentués. <code>regex.chercher(".", "é")</code> renvoie <code>"é"</code>, sans panique dans <code>remplacer</code>.</li>
  <li><strong>Remplacements</strong> : les références multi-chiffres comme <code>$10</code> sont prises en charge, en plus de <code>$0</code>, <code>$1</code>, <code>$2</code>… et de <code>$$</code> pour un dollar littéral.</li>
  <li><strong>Désinstallation des paquets</strong> : <code>frython --retirer-paquet</code> refuse <code>.</code>, <code>..</code>, les chemins et les lecteurs Windows ; seul un enfant direct de <code>~/.frython/paquets</code> peut être supprimé.</li>
  <li><strong>Palier entier et imports</strong> : un appel récursif avec un mauvais nombre d'arguments lève <code>ErreurType</code> au lieu de faire planter le processus ; <code>de paquet importer sous_module</code> charge automatiquement le sous-module si <code>__init__.fy</code> ne l'a pas déjà fait.</li>
  <li><strong>API</strong> : <code>.motif</code> et <code>.groupes</code> sont de vraies propriétés des objets regex ; <code>lire_lignes</code> est disponible sur les fichiers ; les images PPM P6 avec en-tête CRLF sont lues correctement.</li>
</ul>
"""),
        S("regex", "Regex : le détail UTF-8", code_block('''importer regex

afficher(regex.chercher(".", "é"))            # é
afficher(regex.trouver_tous("\\\\w+", "été déjà"))   # ['été', 'déjà']
afficher(regex.remplacer("(\\\\w+)@(\\\\w+)", "alice@test", "$2/$1"))
# test/alice''', "frython", "regex_utf8.fy") + """
<p>Le moteur conserve un chemin rapide sur octets pour le texte ASCII et bascule sur un traitement par caractères dès qu'un caractère non ASCII est rencontré. Les performances sur les journaux ASCII ne régressent donc pas, tandis que les accents, les classes et les frontières de mots deviennent fiables.</p>
""" + callout("tip", "<p>Un objet regex expose toujours ses méthodes <code>chercher</code>, <code>correspond</code>, <code>trouver_tous</code>, <code>remplacer</code> et <code>diviser</code>. Ses propriétés <code>.motif</code> (chaîne source) et <code>.groupes</code> (nombre de groupes de capture) sont désormais accessibles directement.</p>")),
        S("paquets", "Paquets : une désinstallation plus sûre", """
<p>La commande <code>--retirer-paquet</code> copie et supprime des dossiers dans <code>~/.frython/paquets</code>. Un nom comme <code>.</code>, <code>..</code> ou un chemin absolu pouvait viser le dossier parent ou un lecteur entier. Désormais, la commande vérifie que la cible est un enfant direct du dossier des paquets et refuse tout le reste.</p>
""" + code_block('''frython --ajouter-paquet .\\mon_paquet   # installe le paquet
frython --paquets                       # liste les paquets installés
frython --retirer-paquet mon_paquet     # retire uniquement mon_paquet
frython --retirer-paquet ..             # refusé''', "powershell", "PowerShell") + """
<p>Le chargement des sous-modules suit par ailleurs le comportement de Python : <code>de paquet importer sous_module</code> charge <code>paquet/sous_module.fy</code> même si <code>__init__.fy</code> ne l'importe pas explicitement. Les sous-modules restent attachés au paquet parent.</p>
"""),
        S("mise-a-jour", "Mettre à jour depuis la 2.2.0", f"""
<p>La 2.2.1 remplace la 2.2 sans changement de syntaxe. Les fichiers publiés le 20 décembre 2026 sont <code>Frython-Setup-2.2.1.exe</code>, <code>frython.exe</code> et <code>SHA256SUMS.txt</code> ; ils restent disponibles sur la <a href="{RELEASES}/tag/v2.2.1" target="_blank" rel="noopener">page de la version 2.2.1</a> et sur la page <a href="../../download/">Téléchargements</a>.</p>
{code_block('''frython --version
# Frython 2.2.1 — Python en français 🐓 (natif, sans Python)''', "powershell", "PowerShell")}
{callout("info", "<p>La note de mesure des benchmarks rappelle que <code>journal</code>, <code>images</code> et <code>empreintes</code> utilisent les modules natifs Rust et leurs threads côté Frython, face à la bibliothèque standard pure Python côté CPython ; les cinq autres benchmarks comparent du code de langage pur. Les limites des paquets (pas de packages namespace sans <code>__init__.fy</code>, pas d'API <code>Thread</code> générique, paquets Python externes non chargeables) sont désormais explicitées dans la documentation.</p>")}
"""),
    ],
))

ARTICLES.append(A(
    "frython-2-2-palier-entier-et-gros-travaux",
    "Frython 2.2 : palier entier, modules natifs et gros travaux",
    "release",
    "2026-12-19", "19 décembre 2026", "6 min",
    "Comment Frython 2.2 passe devant CPython 3.14.3 sur huit benchmarks, ajoute le multithread natif sans GIL et ouvre les paquets .fy.",
    "Frython 2.2 est la version qui installe le langage dans une nouvelle catégorie : un exécutable Rust de moins d'un mégaoctet, un palier entier 64 bits pour la récursion numérique, des modules natifs pour les gros travaux et un système de paquets maison. Tour d'horizon de ce qui a réellement changé.",
    [
        S("palier-entier", "Le palier entier : fib(35) en 0,54 s", """
<p>En 2.1, Frython était plus rapide que CPython sur les boucles, le crible, les compréhensions et les matrices — mais le fibonacci récursif naïf restait à parité. La 2.2 introduit <code>natif/src/intvm.rs</code>, un palier entier 64 bits réservé aux fonctions numériques pures composées de <code>si</code>/<code>sinon</code>, <code>retourner</code>, d'opérations entières, de comparaisons et d'appels récursifs à elles-mêmes.</p>
""" + code_block('''déf fibonacci(n):
    si n <= 1:
        retourner n
    retourner fibonacci(n - 1) + fibonacci(n - 2)

afficher(fibonacci(35))   # 9227465, en 0,54 s''', "frython", "fibonacci.fy") + """
<p>Plus de <code>Value</code> encapsulée, plus de compteur de références, des trames sur pile et des instructions entières fusionnées : <code>fib(35)</code> passe de la parité à <strong>0,54 s contre 2,55 s</strong> pour CPython 3.14.3, soit 4,7× plus rapide. Les débordements et divisions par zéro restent détectés, et la 2.2.1 vérifie l'arité des appels fusionnés.</p>
"""),
        S("benchmarks", "Huit benchmarks, tous devant CPython", """
<p>Les huit scripts comparés s'exécutent sur la même machine Windows (4 cœurs), avec le même algorithme dans les deux langages. Meilleur temps sur trois exécutions :</p>
""" + table(["Script", "Frython 2.2", "CPython 3.14.3", "Écart"], [
            ["<code>boucle</code> (10 M d'itérations)", "1,14 s", "3,54 s", "3,1×"],
            ["<code>crible</code> (n = 6 000 000)", "1,97 s", "3,73 s", "1,9×"],
            ["<code>comprehension</code> (36 M + tri 1,2 M)", "2,72 s", "4,38 s", "1,6×"],
            ["<code>matrices</code> (260 × 260)", "2,76 s", "4,69 s", "1,7×"],
            ["<code>fibonacci</code> (fib(35) récursif)", "0,54 s", "2,55 s", "4,7×"],
            ["<code>journal</code> (2 M de lignes, regex + threads)", "2,20 s", "3,77 s", "1,7×"],
            ["<code>images</code> (20 images 640 × 480, gris)", "0,20 s", "5,66 s", "29×"],
            ["<code>empreintes</code> (SHA-256 de 50 000 fichiers + doublons)", "3,85 s", "10,82 s", "2,8×"],
        ]) + callout("warning", "<p><strong>Transparence.</strong> Pour <code>journal</code>, <code>images</code> et <code>empreintes</code>, les scripts Frython utilisent les modules natifs Rust et leurs threads (<code>parallelisme.*</code>), tandis que les scripts Python s'appuient sur la bibliothèque standard sans extension C. Ce sont des comparaisons de programmes complets, chacun avec ses outils intégrés ; les cinq autres benchmarks comparent du code de langage pur.</p>")),
        S("modules-natifs", "Des modules natifs pour les gros travaux", code_block('''importer parallelisme

resultat = parallelisme.analyser_journal(
    "acces.log",
    "^(\\\\d+\\\\.\\\\d+\\\\.\\\\d+\\\\.\\\\d+) - - \\\\[[^\\\\]]+\\\\] \\"(?:GET|POST) [^\\"]*\\" (\\\\d{3})",
    1, 2, 404)
afficher(resultat["lignes"], resultat["erreurs"], longueur(resultat["top"]))''', "frython", "journal.fy") + """
<p>Le module <code>parallelisme</code> répartit le travail sur de vrais threads du système d'exploitation avec <code>std::thread::scope</code>, sans GIL. Il expose <code>nb_coeurs()</code>, <code>empreintes_fichiers(chemins)</code>, <code>analyser_journal(...)</code> et <code>traiter_images(chemins, filtre, dossier_sortie)</code>. Autour de lui, quatre modules natifs complètent la boîte à outils : <code>regex</code> (moteur bytecode UTF-8), <code>empreintes</code> (SHA-256 en flux), <code>fichiers</code> et <code>image</code> (PPM P3/P6, niveaux de gris, flou 3 × 3, contours de Sobel).</p>
<p>À cela s'ajoutent les paquets <code>.fy</code> : un dossier avec <code>__init__.fy</code>, des sous-modules imbriqués, un cache de modules, <code>FRYTHONPATH</code> et les commandes <code>--ajouter-paquet</code>, <code>--paquets</code>, <code>--retirer-paquet</code>. Le paquet d'exemple <code>statistiques</code> est livré avec l'installateur.</p>
"""),
        S("limites", "Ce que la 2.2 ne fait toujours pas", """
<p>Frython reste un langage natif en français avec ses limites assumées : pas de générateurs (<code>rendement</code>/<code>yield</code>), pas de bloc <code>avec</code>/<code>with</code>, pas d'<code>asynchrone</code>/<code>attendre</code>, pas de <code>eval</code>/<code>exec</code>, pas de méthode <code>.format()</code> (utilisez les f-strings), pas de paquets Python externes (pip) ni de packages namespace sans <code>__init__.fy</code>, et pas d'API <code>Thread</code> générique. Les serveurs HTTP, l'interopérabilité C/Python et l'IA intégrée ne font pas partie de cette version.</p>
<p>Les binaires publiés sont Windows (installateur ou <code>frython.exe</code>) ; le code Rust se compile avec Cargo pour Linux et macOS, sans binaire précompilé publié à ce jour. La licence MIT s'applique à l'ensemble du code et de la documentation.</p>
"""),
    ],
))

ARTICLES.append(A(
    "anatomie-vm-frython",
    "Anatomie de la VM Frython : super-instructions et palier entier",
    "ingenierie",
    "2026-12-18", "18 décembre 2026", "7 min",
    "Du lexeur Rust au palier entier 64 bits : comment Frython exécute du code français sans Python, et pourquoi certains modules restent en mode arbre.",
    "Sous la syntaxe française de Frython se cache une chaîne de compilation classique, écrite en Rust sans dépendance externe : lexeur, parseur, résolveur, compilateur bytecode, machine virtuelle à pile et interpréteur d'arbre. Comprendre cette architecture aide à écrire du code rapide et à savoir où se trouvent les limites.",
    [
        S("pipeline", "Du fichier .fy au résultat", code_block('''Code Frython (.fy)
       ↓
  [LEXEUR]       natif/src/lexer.rs     mots-clés FR/EN, indentation, chaînes, nombres, f-strings
       ↓
  [PARSEUR]      natif/src/parser.rs    descente récursive → AST (natif/src/ast.rs)
       ↓
  [RÉSOLVEUR]    natif/src/resolver.rs  mode rapide : variables → emplacements numérotés
       ↓
  [COMPILATEUR]  natif/src/vm.rs        AST → bytecode (super-instructions) ou arbre
       ↓
  [VM / INTERP]  natif/src/vm.rs + interp.rs   exécution, appels, exceptions, classes, modules
       ↓
     Résultat''', "text", "architecture") + """
<p>Le lexeur reconnaît les mots-clés français et leurs alias anglais, ainsi que l'indentation significative. Le parseur construit un AST en descente récursive : blocs, compréhensions, f-strings, classes, exceptions. Le résolveur décide ensuite du mode d'exécution : s'il n'y a ni classe, ni closure, ni <code>lambda</code>, ni <code>global</code>/<code>nonlocal</code>, ni décorateur, le module part en bytecode ; sinon, il reste en mode arbre.</p>
"""),
        S("mode-rapide", "Le mode rapide : petites valeurs, grandes économies", """
<p>Le mode bytecode (<code>vm.rs</code>) repose sur quelques choix simples mais cumulatifs :</p>
<ul>
  <li><strong>Emplacements numérotés</strong> : les variables locales et globales ne sont plus cherchées par nom à l'exécution.</li>
  <li><strong>Valeurs compactes de 16 octets</strong> : entiers <code>i64</code> non encapsulés, type stocké dans l'énumération.</li>
  <li><strong>Trames sur la pile</strong> : un appel simple n'alloue pas de trame sur le tas.</li>
  <li><strong>Super-instructions</strong> : test et saut fusionnés, <code>x % c</code>, <code>x * x</code>, <code>x += 1</code>, appels récursifs fusionnés, accès par indice en ligne.</li>
  <li><strong>Tri natif</strong> : les listes d'entiers et de chaînes sont triées par les tranches Rust.</li>
</ul>
""" + code_block('''déf somme_carres(n):
    total = 0
    pour i dans intervalle(1, n + 1):
        total += i * i
    retourner total

afficher(somme_carres(1_000_000))''', "frython", "somme_carres.fy") + """
<p>Ce type de fonction pure est exactement ce que le mode rapide compile le mieux : boucle <code>pour</code> sur un <code>intervalle</code>, addition et multiplication entières, retour direct.</p>
"""),
        S("palier-entier", "Le palier entier : une VM dans la VM", """
<p>Certaines fonctions numériques récursives méritent un traitement à part : <code>fibonacci</code>, factorielle, PGCD. Le palier entier (<code>intvm.rs</code>) les compile en instructions 64 bits dédiées, avec trames sur pile, sans <code>Value</code> ni compteur de références. Il ne s'active que pour des fonctions composées de <code>si</code>/<code>sinon</code>, <code>retourner</code>, d'opérations entières, de comparaisons et d'appels récursifs à elles-mêmes.</p>
<p>Résultat mesuré : <code>fib(35)</code> s'exécute en 0,54 s contre 2,55 s pour CPython 3.14.3. La 2.2.1 a corrigé un cas limite : un appel récursif avec un mauvais nombre d'arguments lève désormais <code>ErreurType</code> au lieu de provoquer un plantage.</p>
"""),
        S("mode-arbre", "Le mode arbre : la compatibilité avant la vitesse", """
<p>Les modules qui utilisent des classes, des fermetures, <code>lambda</code>, <code>global</code>/<code>nonlocal</code> ou des décorateurs restent exécutés par l'interpréteur d'arbre (<code>interp.rs</code>). Toutes les fonctionnalités du langage y sont disponibles — héritage multiple, <code>super()</code>, méthodes spéciales, générateurs syntaxiques évalués comme listes, modules et paquets — mais l'exécution est plus lente que le mode bytecode.</p>
<p>Pour la bibliothèque standard, Frython n'utilise aucun crate externe : le moteur regex, le SHA-256, le lecteur d'images PPM, la gestion des fichiers et les threads natifs (<code>std::thread::scope</code>) sont écrits directement en Rust. C'est ce qui permet à <code>frython.exe</code> de tenir sous le mégaoctet, sans Python ni ramasse-miettes.</p>
""" + callout("tip", "<p>Pour en savoir plus sur chaque fichier, consultez la section <a href=\"../../docs/#architecture\">Compilateur &amp; architecture</a> de la documentation, ou explorez le dossier <code>natif/src</code> sur GitHub.</p>")),
    ],
))

ARTICLES.append(A(
    "analyser-journal-2-millions-lignes",
    "Analyser 2 millions de lignes de journal avec regex et threads natifs",
    "tutoriel",
    "2026-12-17", "17 décembre 2026", "6 min",
    "Un script Frython complet pour compter les erreurs 404 et classer les IP sur un journal volumineux, avec parallelisme.analyser_journal et le moteur regex natif.",
    "Le benchmark journal de Frython analyse deux millions de lignes en 2,20 s. Derrière ce chiffre, un seul appel à parallelisme.analyser_journal et une expression régulière. Voici comment reproduire l'expérience, lire le résultat et adapter le motif à vos propres journaux.",
    [
        S("script", "Le script complet", code_block('''importer fichiers
importer parallelisme

tmp = fichiers.dossier_temporaire()
chemin = fichiers.joindre(fichiers.joindre(tmp, "frython_bench"), "journal.log")

# IP en groupe 1, statut HTTP en groupe 2 (quotidiens de type serveur web)
motif = "^(\\\\d+\\\\.\\\\d+\\\\.\\\\d+\\\\.\\\\d+) - - \\\\[[^\\\\]]+\\\\] \\"(?:GET|POST) [^\\"]*\\" (\\\\d{3})"

resultat = parallelisme.analyser_journal(chemin, motif, 1, 2, 404)
afficher(resultat["lignes"], resultat["erreurs"], longueur(resultat["top"]))''', "frython", "journal.fy") + """
<p>Les données du benchmark sont générées dans le dossier temporaire par <code>python benchmarks/preparer_donnees.py</code> (dossier <code>frython_bench</code>). Le script ci-dessus est celui de <code>benchmarks/journal.fy</code>. Sur les données de référence, il affiche :</p>
""" + code_block("2000000 239346 10", "text", "sortie") + """
<p>Deux millions de lignes lues, 239 346 réponses 404, et les dix IP les plus actives dans <code>top</code>.</p>
"""),
        S("signature", "Comprendre analyser_journal", """
<p>La signature complète est <code>parallelisme.analyser_journal(chemin, motif, groupe_ip=1, groupe_statut=4, statut_cible=404)</code>. Le motif est compilé par le moteur regex natif puis appliqué en parallèle sur le fichier par plusieurs threads natifs Rust (sans GIL). Le dictionnaire retourné contient cinq clés :</p>
""" + table(["Clé", "Contenu"], [
            ["<code>lignes</code>", "Nombre total de lignes analysées"],
            ["<code>erreurs</code>", "Nombre de lignes dont le groupe de statut vaut <code>statut_cible</code>"],
            ["<code>ips</code>", "Comptage par adresse IP (dictionnaire)"],
            ["<code>top</code>", "Liste de tuples <code>(ip, nombre)</code> triée par nombre décroissant puis IP"],
            ["<code>threads</code>", "Nombre de threads natifs utilisés"],
        ]) + callout("warning", "<p>Les groupes de capture sont numérotés à partir de 1. Si votre motif place l'IP dans le groupe 1 et le statut dans le groupe 4, utilisez les valeurs par défaut ; pour le motif ci-dessus, le statut est en groupe 2, d'où l'appel <code>analyser_journal(chemin, motif, 1, 2, 404)</code>. Le moteur accepte jusqu'à 15 groupes capturants.</p>")),
        S("regex", "Le motif, expliqué morceau par morceau", """
<ul>
  <li><code>^(\\d+\\.\\d+\\.\\d+\\.\\d+)</code> — capture l'adresse IP en début de ligne (groupe 1).</li>
  <li><code> - - \\[[^\\]]+\\]</code> — saute l'identité et l'horodatage entre crochets.</li>
  <li><code>"(?:GET|POST) [^"]*"</code> — accepte une requête GET ou POST et son chemin, sans capturer le groupe.</li>
  <li><code>(\\d{3})</code> — capture le code de statut HTTP à trois chiffres (groupe 2).</li>
</ul>
<p>Le moteur natif gère les littéraux, <code>.</code>, les classes <code>[a-z]</code>/<code>[^…]</code>, <code>\\d \\w \\s \\b</code>, les ancres <code>^ $</code>, les groupes <code>(…)</code> et <code>(?:…)</code>, l'alternative <code>|</code> et les quantificateurs <code>* + ? {m,n}</code> gourmands ou paresseux. Depuis la 2.2.1, le texte non ASCII est traité par caractères (accents, classes, <code>.</code> et <code>\\b</code>).</p>
"""),
        S("variantes", "Adapter à vos journaux", """
<p>Pour un journal au format différent, ajustez le motif et les indices de groupes. Testez d'abord le motif seul avant de lancer l'analyse : utilisez des groupes numérotés <code>(…)</code> (le moteur ne prend pas en charge les groupes nommés de type <code>(?P&lt;nom&gt;…)</code>).</p>
""" + code_block('''importer regex

ligne = '203.0.113.7 - - [20/Dec/2026:10:00:00] "GET /accueil" 404'
motif = "^(\\\\d+\\\\.\\\\d+\\\\.\\\\d+\\\\.\\\\d+) - - \\\\[[^\\\\]]+\\\\] \\"(?:GET|POST) [^\\"]*\\" (\\\\d{3})"

m = regex.compiler(motif)
afficher(m.groupes)              # 2
afficher(regex.correspond(motif, ligne))   # Vrai
afficher(regex.remplacer("(\\\\d{3})$", ligne, "$1!"))''', "frython", "test_motif.fy") + """
<p>Pour des fichiers plus petits, <code>f = ouvrir("acces.log")</code> puis <code>pour ligne dans f:</code> permet aussi de parcourir le fichier ligne par ligne, avec le moteur regex ou les méthodes de chaînes (<code>diviser</code>, <code>commencer_par</code>…). Pour des volumes importants, <code>parallelisme.analyser_journal</code> reste la voie la plus rapide.</p>
""" + callout("info", "<p><strong>Note de mesure.</strong> Le benchmark journal 2,20 s (Frython) contre 3,77 s (CPython 3.14.3) compare le programme Frython utilisant <code>parallelisme.analyser_journal</code> à un programme Python sur la bibliothèque standard, sans extension C. Pour un même algorithme en code de langage pur, les cinq autres benchmarks de Frython comparent des programmes équivalents.</p>")),
    ],
))

ARTICLES.append(A(
    "securite-paquet-retirer",
    "Sécurité des paquets : pourquoi --retirer-paquet refuse désormais les chemins",
    "securite",
    "2026-12-16", "16 décembre 2026", "4 min",
    "Un nom de paquet comme « .. » pouvait viser le dossier parent. Frython 2.2.1 verrouille la désinstallation et rappelle les bonnes pratiques d'intégrité.",
    "La commande frython --retirer-paquet sert à supprimer un paquet installé dans ~/.frython/paquets. Dans Frython 2.2.0, un argument comme « . », « .. », un chemin ou une lettre de lecteur Windows pouvait faire sortir l'opération du dossier prévu. La version 2.2.1 corrige ce défaut. Explication et bonnes pratiques.",
    [
        S("probleme", "Le problème : un nom qui ressemble à un chemin", """
<p>Par conception, les paquets Frython sont des fichiers <code>.fy</code> ou des dossiers contenant <code>__init__.fy</code>, installés dans un dossier dédié (<code>~/.frython/paquets</code> sous Windows). La commande <code>--retirer-paquet NOM</code> supprime le dossier correspondant. Si aucun contrôle n'est fait sur <code>NOM</code>, une valeur comme <code>..</code> remonte d'un niveau et peut supprimer le dossier parent, un chemin absolu peut viser n'importe quel dossier accessible par l'utilisateur, et une lettre de lecteur peut cibler une racine entière.</p>
<p>Ce type de défaut relève de la classe des traversées de chemin (<em>path traversal</em>) : l'entrée utilisateur est interprétée comme une localisation dans le système de fichiers au lieu d'un simple nom logique.</p>
"""),
        S("correctif", "Le correctif de la 2.2.1", callout("tip", "<p>Depuis Frython 2.2.1, <code>--retirer-paquet</code> n'accepte qu'un <strong>enfant direct</strong> du dossier <code>~/.frython/paquets</code>. Les valeurs <code>.</code>, <code>..</code>, les chemins relatifs ou absolus, les séparateurs et les lecteurs Windows sont refusés.</p>") + """
<p>La règle est simple à retenir : l'argument est un nom de paquet, pas un chemin. Pour installer un paquet depuis un dossier local, <code>--ajouter-paquet</code> accepte un chemin (c'est son rôle) ; pour retirer un paquet déjà installé, indiquez seulement son nom.</p>
""" + code_block('''frython --ajouter-paquet .\\mon_paquet   # installe mon_paquet
frython --paquets                       # liste les paquets installés
frython --retirer-paquet mon_paquet     # retire mon_paquet
frython --retirer-paquet ..             # refusé depuis la 2.2.1''', "powershell", "PowerShell")),
        S("integrite", "Intégrité des binaires : SHA-256, pas encore de PGP", f"""
<p>La sécurité d'une chaîne d'outils ne s'arrête pas au code : il faut aussi pouvoir vérifier ce que l'on télécharge. Chaque version publiée de Frython inclut un fichier <code>SHA256SUMS.txt</code> et les empreintes sont reproduites sur la page <a href="../../download/">Téléchargements</a>. Pour la version {VERSION} :</p>
{table(["Fichier", "SHA-256"], [
    [f"<code>Frython-Setup-{VERSION}.exe</code>", f"<span class=\"small\"><code>{SHA_SETUP}</code></span>"],
    [f"<code>frython.exe</code>", f"<span class=\"small\"><code>{SHA_EXE}</code></span>"],
])}
{code_block('''Get-FileHash .\\Frython-Setup-2.2.1.exe -Algorithm SHA256
Get-FileHash .\\frython.exe -Algorithm SHA256''', "powershell", "PowerShell")}
{callout("warning", "<p><strong>Pas encore de signature PGP.</strong> Aucune clé PGP publique n'est publiée à ce jour et les binaires ne sont pas signés cryptographiquement. SHA-256 vérifie que le fichier n'a pas été altéré après la publication, mais provient du même canal HTTPS (GitHub Releases). Une signature détachée et une clé publiée sont souhaitables pour renforcer la chaîne de confiance.</p>")}
<p>Les paquets <code>.fy</code> installés localement s'exécutent avec les mêmes droits que n'importe quel script Frython : n'installez que des paquets dont vous avez lu le code ou dont vous connaissez la source. Les paquets Python externes (pip) ne sont pas chargeables par Frython.</p>
"""),
        S("signaler", "Signaler une vulnérabilité", """
<p>Frython n'a pas encore de programme de primes ni de canal privé dédié. Pour signaler une faille de manière responsable, ne publiez pas d'exploit dans une issue publique : ouvrez une issue minimale demandant un canal privé ou utilisez le formulaire de signalement d'abus de GitHub. Les délais d'engagement, le périmètre couvert et les versions maintenues sont décrits dans la <a href="../../security/">politique de sécurité</a>. La version 2.2.1 est la seule branche à recevoir des correctifs de sécurité.</p>
"""),
    ],
))

ARTICLES.append(A(
    "feuille-de-route-site-et-registre",
    "Un site officiel et un registre communautaire en préparation",
    "communaute",
    "2026-12-15", "15 décembre 2026", "4 min",
    "Nouveau site Frython, Playground exécuté dans le navigateur, documentation enrichie : ce qui est disponible aujourd'hui, ce qui reste à construire et comment contribuer.",
    "Frython a désormais son site officiel : accueil, documentation, Playground, téléchargements, catalogue de modules, blog et pages légales. C'est aussi l'occasion de clarifier ce qui existe réellement dans la version 2.2.1 — et ce qui n'existe pas encore.",
    [
        S("site", "Ce que vous trouverez sur le site", """
<ul>
  <li><strong>Documentation complète</strong> — langage, fonctions intégrées, méthodes, modules natifs, paquets, erreurs, architecture, benchmarks et FAQ, avec recherche globale instantanée (Ctrl+K) et sommaire avec suivi de lecture.</li>
  <li><strong>Playground</strong> — un éditeur en ligne avec exemples, coloration des erreurs, console et partage par lien. Il exécute un sous-ensemble du langage dans votre navigateur au moyen d'un interpréteur JavaScript : aucun code n'est envoyé à un serveur. Les modules <code>fichiers</code>, <code>image</code>, <code>parallelisme</code> et les classes n'y sont pas disponibles. Pour le vrai compilateur, installez <code>frython.exe</code>.</li>
  <li><strong>Téléchargements</strong> — installateur Windows et exécutable portable 2.2.1, empreintes SHA-256, guide de mise à jour et de désinstallation.</li>
  <li><strong>Blog et changelog</strong> — notes de version et articles techniques, avec flux RSS.</li>
  <li><strong>Pages légales et accessibilité</strong> — mentions légales, confidentialité, cookies, licence MIT, marques, sécurité, code de conduite, accessibilité et DMCA.</li>
</ul>
"""),
        S("registre", "Le registre de packages n'est pas encore ouvert", f"""
<p>La page <a href="../../packages/">Packages</a> présente un catalogue de modules natifs et du paquet officiel <code>statistiques</code> fournis avec Frython. Aucun paquet communautaire tiers n'est hébergé à ce jour, aucun compte développeur n'est ouvert et aucun compteur de téléchargements n'est affiché : nous préférons un registre honnête à des statistiques inventées.</p>
<p>Avant d'ouvrir un registre, il faudra au minimum : des conditions de publication claires, un mécanisme de signalement d'abus, une vérification des licences, et des moyens de modération. En attendant, partagez vos modules <code>.fy</code> sur GitHub ou échangez dans les <a href="{DISCUSSIONS}" target="_blank" rel="noopener">GitHub Discussions</a>. La communauté n'a pas de serveur Discord, de forum séparé, de compte Mastodon/X ni de lettre d'information actifs : ces canaux seront annoncés ici lorsqu'ils existeront réellement.</p>
"""),
        S("contribuer", "Comment contribuer dès maintenant", """
<p>Le dépôt <a href="https://github.com/Artleboss2/frython" target="_blank" rel="noopener">Artleboss2/frython</a> est ouvert aux contributions sous licence MIT. Les besoins les plus utiles aujourd'hui :</p>
<ul>
  <li>tester Frython sur vos propres scripts et signaler les écarts entre la documentation et le comportement réel ;</li>
  <li>proposer des exemples, des tutoriels et des paquets <code>.fy</code> (modules simples ou dossiers avec <code>__init__.fy</code>) ;</li>
  <li>améliorer les messages d'erreur, les tests et la documentation ;</li>
  <li>relire le code Rust de <code>natif/src</code> (regex, crypto, image, stdlib) et signaler les cas limites.</li>
</ul>
<p>Les étapes concrètes (fork, branche, tests <code>tests_natif/*.fy</code>, pull request, RFC via issue) sont décrites sur la page <a href="../../community/">Communauté</a>. Pour les assistants IA, <a href="../../llms.txt">llms.txt</a> et <a href="../../llms-full.txt">llms-full.txt</a> restent les références à jour.</p>
"""),
        S("suite", "La suite", """
<p>Les priorités annoncées sans date ferme : consolidation de la 2.2.x, meilleure couverture de tests, éventuelle signature des binaires et ouverture d'un registre communautaire. Les coroutines <code>asynchrone</code>/<code>attendre</code> sont prises en charge depuis la 2.3.0, mais sans boucle d'événements intégrée. Les fonctionnalités régulièrement demandées — serveur HTTP, interopérabilité C/Python, IA intégrée — ne sont pas dans Frython 2.3.0 et ne doivent pas être supposées disponibles. Suivez les <a href="https://github.com/Artleboss2/frython/releases" target="_blank" rel="noopener">releases GitHub</a> et le <a href="../../feed.xml">flux RSS</a> pour les annonces.</p>
"""),
    ],
))

CHANGELOG = [
    {
        "date": "26 décembre 2026", "tag": "v3.5.1", "title": "Frython 3.5.1 — téléchargement natif WinHTTP, reprise et mise à jour complète",
        "text": "Fini curl sous Windows : un module Rust commun (natif/src/telechargement.rs) écrit en flux (tampon de 256 Kio), reprend avec Range, réessaie 4 fois et découpe les fichiers de plus de 16 Mio en 4 à 8 segments parallèles ; fryfri affiche la taille, la durée et le débit réels (16,7 Ko en 86–97 ms avec DNS chaud, 0,4 à 1,5 s selon les essais, contre 0,8 s avec curl). frython --update installe frython.exe et fryfri.exe ensemble (SHA-256 et --version vérifiés) ; frython --install télécharge fryfri.exe automatiquement s'il manque. Release : frython.exe, fryfri.exe, Frython-Setup-3.5.1.exe et SHA256SUMS.txt.",
        "href": REPO + "/releases/tag/v3.5.1",
    },
    {
        "date": "26 décembre 2026", "tag": "v3.5.0", "title": "Frython 3.5 — mémoire affinée : textes plus légers et listes compactes unifiées",
        "text": "Les textes utilisent Rc<Box<str>> : 8 octets de moins par chaîne, avec un pic du benchmark texte qui passe de 62,7 Mo (3.4.0) à 57,4 Mo (3.5.0) ; la mesure est reproductible avec benchmarks/mesurer_memoire.py. Les listes partagent une seule fonction compact() et un seul seuil (64). frython.exe perd sa copie intégrée de fryfri et délègue --install à fryfri.exe. Nouveau 9e benchmark texte, tests Rust des listes compactes et de --update, CI garde-fou. Release : frython.exe, fryfri.exe, Frython-Setup-3.5.0.exe et SHA256SUMS.txt.",
        "href": REPO + "/releases/tag/v3.5.0",
    },
    {
        "date": "21 décembre 2026", "tag": "v3.4.0", "title": "Frython 3.4 — optimisations mémoire : listes compactes et valeurs 16 octets",
        "text": "Les listes d'entiers sont stockées en Vec<i64> compact (8 octets par élément) et les listes de booléens en un octet par élément ; les valeurs font réellement 16 octets, le tri simple des listes (sans clé key) et les recherches (retirer, compter, indice, dans, égalité) s'effectuent sans copie complète. Pic de mémoire de travail de comprehension : 360,9 Mo → 104,5 Mo ; matrices 10,2 → 7,1 Mo ; empreintes 26,1 → 24,6 Mo. Frython consomme moins de mémoire que CPython 3.14.3 sur les huit benchmarks. Release : frython.exe, fryfri.exe, Frython-Setup-3.4.0.exe et SHA256SUMS.txt.",
        "href": REPO + "/releases/tag/v3.4.0",
    },
    {
        "date": "21 décembre 2026", "tag": "v2.4.0", "title": "Frython 2.4 — frython --install NOM et 10 nouveaux paquets Frython",
        "text": "La commande frython --install NOM attend désormais seulement le nom du paquet, sans extension .fy : frython --install geometrie remplace l'ancien usage avec nom.fy. Un argument en .fy ou un chemin est refusé avec un message clair ; --ajouter-paquet reste réservé aux fichiers et dossiers locaux, et les alias --installer et fryfri --installer NOM restent acceptés. Dix nouveaux paquets 100 % Frython (aucun appel Python) rejoignent le dépôt fryfri : donnees_json, texte_yaml, chemins, couleurs_terminal, barre_progression, tableau_texte, analyseur_html, videos (inspiré de yt-dlp), texte_emballage et configuration. L'installateur Windows et la release incluent frython.exe, fryfri.exe, Frython-Setup-2.4.0.exe et SHA256SUMS.txt.",
        "href": REPO + "/releases/tag/v2.4.0",
    },
    {
        "date": "20 décembre 2026", "tag": "v2.3.0", "title": "Frython 2.3 — fonctionnalités Python complètes et optimisations",
        "text": "Générateurs (rendement/yield), blocs avec/with, coroutines asynchrone/attendre, eval/exec, méthode .format()/formater(), imports de modules .py compatibles et packages namespace, from ... import *. Optimisations : compréhension entière rapide, SHA-256 mmap, file de travail dynamique et threads par défaut. Installateur Windows Frython-Setup-2.3.0.exe.",
        "href": REPO + "/releases/tag/v2.3.0",
    },
    {
        "date": "20 décembre 2026", "tag": "v2.2.1", "title": "Frython 2.2.1 — corrections",
        "text": "Regex UTF-8 (accents, classes, \\b, remplacements $10), refus des chemins dans --retirer-paquet, vérification d'arité du palier entier, chargement automatique des sous-modules, propriétés .motif / .groupes, lire_lignes, PPM P6 avec en-tête CRLF. Tests Rust et suite modules ajoutés.",
        "href": REPO + "/releases/tag/v2.2.1",
    },
    {
        "date": "19 décembre 2026", "tag": "v2.2.0", "title": "Frython 2.2 — palier entier, modules natifs, paquets",
        "text": "Palier entier 64 bits (fib(35) en 0,54 s), huit benchmarks devant CPython 3.14.3, modules natifs regex, empreintes, fichiers, image et parallélisme sans GIL, paquets .fy avec __init__.fy et commandes --ajouter-paquet / --paquets / --retirer-paquet, installateur Windows personnalisé.",
        "href": REPO + "/releases/tag/v2.2.0",
    },
    {
        "date": "19 décembre 2026", "tag": "v2.1.1", "title": "Frython 2.1.1 — documentation alignée sur le langage",
        "text": "Ajout des alias anglais de mots-clés et de méthodes françaises, suppression des fausses méthodes et fonctions de module dans la documentation, exemples réparés, benchmarks courants plus rapides d'au moins une seconde que CPython.",
        "href": REPO + "/releases/tag/v2.1.1",
    },
    {
        "date": "19 décembre 2026", "tag": "v2.1.0", "title": "Frython 2.1 — machine virtuelle rapide",
        "text": "Compilateur bytecode et VM à pile, valeurs compactes, super-instructions, tri natif : boucle, crible, compréhension et matrices plus rapides que CPython 3.14.3. Documentation française, llms.txt et llms-full.txt enrichis.",
        "href": REPO + "/releases/tag/v2.1.0",
    },
    {
        "date": "19 décembre 2026", "tag": "v2.0.0", "title": "Frython 2.0 — naissance du langage natif",
        "text": "Premier interpréteur autonome en Rust, sans Python à l'exécution : syntaxe française, classes, exceptions, modules historiques, REPL, CLI, installateur Windows et exécutable autonome de 676 Ko.",
        "href": REPO + "/releases/tag/v2.0.0",
    },
]

FEATURED = next(a for a in ARTICLES if a["featured"])
