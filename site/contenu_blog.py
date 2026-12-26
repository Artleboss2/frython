# -*- coding: utf-8 -*-
"""Articles du blog Frython et notes de version (changelog)."""
from site_core import code_block, callout, table, icon, REPO, ISSUES, DISCUSSIONS, RELEASES, DL_SETUP, DL_EXE, DL_SUMS, VERSION, SHA_SETUP, SHA_EXE, SIZE_SETUP_COURT, SIZE_EXE_COURT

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
    "frython-2-2-1",
    "Frython 2.2.1 : regex UTF-8, paquets plus sûrs et VM affinée",
    "release",
    "2026-12-20", "20 décembre 2026", "5 min",
    "La version corrective de Frython 2.2 corrige le moteur regex sur les accents, sécurise la désinstallation des paquets et aligne le palier entier sur ses promesses.",
    "Quelques heures après Frython 2.2, un audit du nouveau code natif a relevé plusieurs défauts précis. La version 2.2.1 les corrige, sans changer la syntaxe ni les performances d'ensemble. Voici ce qui évolue concrètement pour les développeurs.",
    [
        S("corrections", "Ce qui change dans cette version", """
<p>Frython 2.2.1 reste la version stable recommandée : elle conserve le palier entier, les modules natifs Rust, les paquets <code>.fy</code> et les huit benchmarks publiés avec la 2.2. Les correctifs portent sur quatre zones :</p>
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
        S("mise-a-jour", "Mettre à jour et vérifier l'intégrité", f"""
<p>Remplacez simplement votre binaire ou relancez l'installateur Windows :</p>
{table(["Fichier", "Taille", "SHA-256"], [
    [f"<code>Frython-Setup-{VERSION}.exe</code>", SIZE_SETUP_COURT, f"<span class=\"small\"><code>{SHA_SETUP}</code></span>"],
    [f"<code>frython.exe</code>", SIZE_EXE_COURT, f"<span class=\"small\"><code>{SHA_EXE}</code></span>"],
])}
<p>Les fichiers sont disponibles sur la <a href="{RELEASES}/tag/v{VERSION}" target="_blank" rel="noopener">page de la version {VERSION}</a> et sur la page <a href="../../download/">Téléchargements</a>, avec le fichier <code>SHA256SUMS.txt</code>. Sous PowerShell :</p>
{code_block('''Get-FileHash .\\frython.exe -Algorithm SHA256
frython --version
# Frython 2.2.1 — Python en français 🐓 (natif, sans Python)''', "powershell", "PowerShell")}
{callout("info", "<p>La note de mesure des benchmarks rappelle que <code>journal</code>, <code>images</code> et <code>empreintes</code> utilisent les modules natifs Rust et leurs threads côté Frython, face à la bibliothèque standard pure Python côté CPython ; les cinq autres benchmarks comparent du code de langage pur. Les limites des paquets (pas de packages namespace sans <code>__init__.fy</code>, pas d'API <code>Thread</code> générique, paquets Python externes non chargeables) sont désormais explicitées dans la documentation.</p>")}
"""),
    ],
    featured=True,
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
