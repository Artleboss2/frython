# -*- coding: utf-8 -*-
"""Contenu complet de la page Documentation (/docs/)."""
from site_core import code_block, callout, table, e, icon, REPO, ISSUES, DISCUSSIONS, SPONSORS, VERSION, DL_SETUP, DL_EXE, DL_SUMS, SIZE_SETUP_COURT, SIZE_EXE_COURT, SIZE_FRIFRI_COURT, EMAIL_CONTACT, EMAIL_SUPPORT, EMAIL_SECURITY

SIDEBAR = [
    ("Démarrage", [
        ("introduction", "Découvrir Frython"),
        ("installation", "Installation"),
        ("demarrage-rapide", "Démarrage rapide"),
        ("cli", "CLI & REPL"),
    ]),
    ("Le langage", [
        ("syntaxe", "Syntaxe & blocs"),
        ("types", "Types & littéraux"),
        ("operateurs", "Opérateurs & contrôle"),
        ("fonctions", "Fonctions"),
        ("classes", "Classes & héritage"),
        ("exceptions", "Exceptions"),
        ("comprehensions", "Compréhensions"),
    ]),
    ("Bibliothèque", [
        ("integrees", "Fonctions intégrées"),
        ("methodes", "Méthodes natives"),
        ("modules-natifs", "Modules natifs"),
        ("concurrence", "Concurrence & threads"),
    ]),
    ("Outils & référence", [
        ("paquets", "Paquets & modules"),
        ("erreurs", "Erreurs"),
        ("limites", "Limites & compatibilité"),
        ("benchmarks", "Benchmarks"),
        ("architecture", "Compilateur & architecture"),
        ("faq", "FAQ"),
        ("contribuer", "Contribuer"),
    ]),
]

_SECTIONS = []


def _sec(anchor, title, toc, html_body):
    _SECTIONS.append({"id": anchor, "num": len(_SECTIONS) + 1, "title": title, "toc": toc, "html": html_body})


# 01 -------------------------------------------------------------------------
_sec("introduction", "Découvrir Frython", "Découvrir Frython", f"""
<p><strong>Frython</strong> est un langage de programmation autonome, écrit en Rust, dont la syntaxe s'inspire de Python — mais dont les mots-clés, fonctions, méthodes, modules et messages d'erreur sont en français. Le binaire <code>frython.exe</code> lit un fichier <code>.fy</code>, le compile en octets et l'exécute dans sa propre machine virtuelle. <strong>Python n'est pas nécessaire à l'exécution.</strong></p>
{code_block('''déf bonjour(nom):
    afficher(f"Bonjour {nom} ! 🐓")

bonjour("le monde")

pour i dans intervalle(5):
    si i % 2 == 0:
        afficher(f"{i} est pair")''', "frython", "bonjour.fy")}
<p>La version documentée ici est <strong>Frython {VERSION}</strong> (canal stable, publiée le 26 décembre 2026). Les alias anglais (<code>def</code>, <code>print</code>, <code>for</code>, <code>import</code>…) restent acceptés, mais le français est la syntaxe principale.</p>
<h3>Pourquoi Frython ?</h3>
<ul>
  <li><strong>Le français dans le code</strong> — des mots-clés lisibles (<code>si</code>, <code>tantque</code>, <code>pour</code>, <code>déf</code>, <code>classe</code>) et des erreurs explicites (<code>ErreurValeur</code>, <code>ErreurType</code>…).</li>
  <li><strong>Rapide</strong> — machine virtuelle à super-instructions et palier entier 64 bits avec mémoïsation automatique de la récursion : sur les huit benchmarks comparés, Frython 3.5 devance CPython 3.14.3 d'au moins une seconde et consomme moins de mémoire.</li>
  <li><strong>Vrai multithread sans GIL</strong> — les modules natifs <code>regex</code>, <code>empreintes</code>, <code>image</code> et <code>parallélisme</code> sont écrits en Rust ; les threads natifs exploitent tous les cœurs sans ramasse-miettes.</li>
  <li><strong>Paquets .fy</strong> — modules simples, dossiers avec <code>__init__.fy</code>, paquets autonomes <code>paquets/&lt;nom&gt;/&lt;nom&gt;.fy</code>, sous-modules imbriqués, chemin <code>FRYTHONPATH</code> et dossier <code>~/.frython/paquets</code> ; 13 paquets officiels, le dépôt communautaire <a href="https://github.com/Artleboss2/fryfri">Artleboss2/fryfri</a> (79 paquets : 13 officiels, <code>exemple</code> et 65 paquets 100 % Frython, dont 49 inspirés de bibliothèques Python et 6 utilitaires, ainsi que 4 paquets non officiels) installé avec <code>frython --install &lt;nom&gt;</code> — nom sans <code>.fy</code> — et 49 exemples <code>.fy</code> sont fournis.</li>
  <li><strong>Amical avec les IA</strong> — <a href="../llms.txt">llms.txt</a> et <a href="../llms-full.txt">llms-full.txt</a> fournissent les règles de traduction Python → Frython.</li>
</ul>
{callout("info", "<p>Frython 3.5.0 affine la mémoire : les textes utilisent <code>Rc&lt;Box&lt;str&gt;&gt;</code> (8 octets de moins par chaîne : le pic du benchmark texte passe de 62,7 Mo en 3.4.0 à 57,4 Mo en 3.5.0), les listes d'entiers sont stockées en <code>Vec&lt;i64&gt;</code> compact (8 octets par élément), les listes de booléens en un octet par élément et les valeurs font 16 octets. Les listes partagent une seule fonction <code>compact()</code> et un seuil unique (<code>64</code>). Un 9e benchmark, <code>benchmarks/texte.fy</code> (300 000 chaînes uniques, dictionnaire de 60 000 mots et recherches), suit la mémoire des textes via <code>benchmarks/mesurer_memoire.py</code> ; Frython consomme moins de mémoire que CPython 3.14.3 sur les huit benchmarks de temps.</p>")}
{callout("info", "<p><strong>Frython 3.5.1</strong> — <code>curl</code> laisse la place à un téléchargeur natif WinHTTP : écriture en flux (tampon de 256 Kio), reprise <code>Range</code>, 4 réessais avec attente croissante et 4 à 8 segments parallèles au-delà de 16 Mio ; la mémoire reste constante, même pour un fichier de plusieurs Go. <code>frython --update</code> met à jour <code>frython.exe</code> et <code>fryfri.exe</code> ensemble, et <code>frython --install</code> télécharge <code>fryfri.exe</code> automatiquement (SHA-256 vérifié) s'il manque.</p>")}
<h3>Ce que Frython n'est pas (encore)</h3>
<p>Frython n'est pas un paquet Python : les paquets Python externes qui exigent CPython (pip, extensions C) ne sont pas chargeables. Les serveurs HTTP, les API web, l'IA intégrée et l'interopérabilité C/Python ne font pas partie de cette version : consultez la section <a href="#limites">Limites &amp; compatibilité</a>.</p>
""")

# 02 -------------------------------------------------------------------------
_sec("installation", "Installation", "Installation", f"""
<h3>Installateur Windows (recommandé)</h3>
<p>Téléchargez depuis la <a href="{REPO}/releases/tag/v{VERSION}" target="_blank" rel="noopener">version {VERSION} sur GitHub</a> :</p>
<ul>
  <li><code>Frython-Setup-{VERSION}.exe</code> — {SIZE_SETUP_COURT}. Installateur Windows personnalisé (Inno Setup 6) : installation pour l'utilisateur courant, sans droits administrateur. Ajoute <code>frython</code> au <code>PATH</code>, associe les fichiers <code>.fy</code> et copie exemples, documentation et les 13 paquets officiels de <code>bibliotheque/</code>.</li>
  <li><code>frython.exe</code> — {SIZE_EXE_COURT}. Exécutable natif autonome, sans installation.</li>
  <li><code>fryfri.exe</code> — {SIZE_FRIFRI_COURT}. Binaire compagnon pour installer et gérer les paquets du dépôt <code>fryfri</code> (aussi inclus dans l'installateur).</li>
  <li><code>SHA256SUMS.txt</code> — empreintes SHA-256 des fichiers publiés.</li>
</ul>
{code_block('''frython --version
# Frython 3.5.1 — Python en français 🐓 (natif, sans Python)

frython bonjour.fy
frython --aide
frython --update
frython --install geometrie       # paquet du dépôt fryfri, nom sans .fy''', "powershell", "PowerShell")}
{callout("tip", '<p>Les tailles, empreintes SHA-256 et commandes de vérification sont détaillées sur la page <a href="../download/">Téléchargements</a>.</p>')}
<h3>Depuis les sources (Rust)</h3>
<p>Prérequis : Rust stable et une chaîne de compilation C (Build Tools C++ sous Windows). Le projet n'utilise aucune dépendance externe.</p>
{code_block('''git clone https://github.com/Artleboss2/frython.git
cd frython/natif
cargo build --release
# binaires : natif/target/release/frython.exe et natif/target/release/fryfri.exe''', "bash", "terminal")}
<p>L'installateur Windows se reconstruit avec <code>powershell -ExecutionPolicy Bypass -File installer\\build_windows.ps1</code> (Inno Setup 6 requis). Les binaires précompilés publiés sont destinés à Windows ; pour Linux et macOS, la compilation depuis les sources avec Cargo est la voie prévue (aucun binaire précompilé n'est publié pour ces systèmes à ce jour).</p>
<h3>Ancien paquet Python (compatibilité 1.x)</h3>
<p>Le dossier <code>frython/</code> reste disponible pour l'ancien paquet <code>pip install frython</code> (transpileur Python, <code>python -m frython fichier.fy</code>). Le binaire natif <code>frython.exe</code> ne l'utilise pas.</p>
""")

# 03 -------------------------------------------------------------------------
_sec("demarrage-rapide", "Démarrage rapide", "Démarrage rapide", f"""
<p>Créez <code>bonjour.fy</code>, puis lancez <code>frython bonjour.fy</code>.</p>
{code_block('''afficher("Bonjour le monde ! 🐓")

prenom = "Marie"
age = 25

si age >= 18:
    afficher(f"Bienvenue, {prenom} ! Vous êtes majeur(e).")
sinon:
    afficher(f"Bonjour, {prenom} ! Vous êtes mineur(e).")''', "frython", "bonjour.fy")}
<h3>Fibonacci</h3>
{code_block('''déf fibonacci(n):
    si n <= 1:
        retourner n
    retourner fibonacci(n - 1) + fibonacci(n - 2)

pour i dans intervalle(10):
    afficher(f"F({i}) = {fibonacci(i)}")

afficher(fibonacci(35))   # 9227465, en 0,015 s (178× plus vite que CPython naïf, mémoïsation automatique)''', "frython", "fibonacci.fy")}
<h3>Classes et héritage</h3>
{code_block('''classe Animal:
    déf __init__(soi, nom):
        soi.nom = nom

    déf parler(soi):
        retourner "..."

classe Chien(Animal):
    déf parler(soi):
        retourner "Ouaf ! 🐕"

rex = Chien("Rex")
afficher(rex.nom, rex.parler())''', "frython", "classes.fy")}
<h3>Compréhensions</h3>
{code_block('''carres = [x ** 2 pour x dans intervalle(1, 11)]
pairs = [x pour x dans intervalle(20) si x % 2 == 0]
afficher(carres)
afficher(pairs)''', "frython", "comprehensions.fy")}
{callout("tip", '<p>Pour essayer sans rien installer, ouvrez le <a href="../playground/">Playground</a>. Il exécute un sous-ensemble du langage dans votre navigateur (interpréteur JavaScript) ; pour le compilateur complet, utilisez <code>frython.exe</code>.</p>')}
""")

# 04 -------------------------------------------------------------------------
_sec("cli", "Ligne de commande & REPL", "CLI & REPL", f"""
{table(["Commande", "Rôle"], [
    ["<code>frython fichier.fy</code>", "Exécuter un programme"],
    ["<code>frython -c \"afficher('Salut')\"</code>", "Exécuter du code directement"],
    ["<code>frython</code>", "Ouvrir la REPL interactive (blocs multi-lignes acceptés)"],
    ["<code>frython --version</code>", "Afficher la version"],
    ["<code>frython --mots-cles</code>", "Lister les mots-clés, fonctions intégrées et modules"],
    ["<code>frython --aide</code>", "Afficher l'aide"],
    ["<code>frython --update</code>", "Mettre à jour <code>frython.exe</code> et <code>fryfri.exe</code> depuis GitHub Releases (téléchargeur natif sans <code>curl</code>, vérification SHA-256, Windows)"],
    ["<code>frython --install NOM</code>", "Installer un paquet du dépôt <code>Artleboss2/fryfri</code> par son nom seul, sans <code>.fy</code> (ex. <code>geometrie</code>), via <code>fryfri.exe</code> placé à côté de <code>frython.exe</code> ou dans le <code>PATH</code> ; s'il manque, il est téléchargé automatiquement (SHA-256 vérifié). Un argument <code>.fy</code> ou un chemin est refusé ; alias : <code>--installer</code>, <code>-i</code>"],
    ["<code>frython --ajouter-paquet CHEMIN</code>", "Installer un paquet local : module <code>.fy</code> ou dossier avec <code>__init__.fy</code>"],
    ["<code>frython --paquets</code>", "Lister les paquets installés et les chemins de recherche"],
    ["<code>frython --retirer-paquet NOM</code>", "Désinstaller un paquet de <code>~/.frython/paquets</code>"],
    ["<code>fryfri --installer NOM</code>", "Alias de <code>frython --install NOM</code> : télécharger <code>paquets/NOM/NOM.fy</code> sur Artleboss2/fryfri, vérifier le fichier et lancer son script d'installation Frython"],
    ["<code>fryfri --desinstaller NOM</code>", "Désinstaller un paquet installé"],
    ["<code>fryfri --updater-paquets</code>", "Mettre à jour tous les paquets installés depuis le dépôt"],
    ["<code>fryfri --liste-mes-paquets</code>", "Lister les paquets installés (alias : <code>--paquets</code>)"],
    ["<code>fryfri --liste-paquets</code>", "Lister les paquets disponibles dans le dépôt"],
    ["<code>fryfri --creer-paquet CHEMIN [NOM]</code>", "Créer un paquet autonome <code>&lt;nom&gt;.fy</code> depuis un dossier (<code>__init__.fy</code>, <code>source/</code>), un paquet installé <code>&lt;nom&gt;/&lt;nom&gt;.fy</code> ou un fichier <code>.fy</code> seul"],
    ["<code>fryfri --stats</code>", "Afficher le nombre de paquets créés, installés, mis à jour et désinstallés (opérations fryfri)"],
    ["<code>fryfri --paquets</code>", "Alias de <code>--liste-mes-paquets</code> : lister les paquets installés"],
    ["<code>fryfri --version</code> / <code>--aide</code>", "Version ou aide de <code>fryfri</code>"],
])}
<p><code>frython --install geometrie</code> délègue à <code>fryfri.exe</code> (à placer à côté de <code>frython.exe</code> ou dans le <code>PATH</code> ; l'installateur Windows l'installe déjà ; s'il manque, la commande le télécharge automatiquement avec vérification SHA-256) et récupère <code>https://github.com/Artleboss2/fryfri/tree/main/paquets/geometrie/geometrie.fy</code>, vérifie sa structure, lance le script d'installation qu'il contient et installe le paquet dans <code>~/.frython/paquets/geometrie/</code>. Le nom se donne <strong>sans <code>.fy</code></strong> : un argument terminé par <code>.fy</code> ou contenant un chemin est refusé avec un message explicite qui renvoie vers <code>frython --ajouter-paquet</code>. Les alias <code>frython --installer NOM</code>, <code>frython -i NOM</code> et <code>fryfri --installer NOM</code> restent acceptés ; <code>frython --install</code> accepte plusieurs noms à la suite. Variables d'environnement : <code>FRYFRI_ANIMATION=1</code> (force les animations), <code>FRYFRI_SANS_ANIMATION=1</code> (les désactive), <code>FRYFRI_DEPOT</code> (URL du dépôt pour les tests ou un miroir), <code>FRYFRI_API</code> (URL de la liste des paquets) et <code>FRYTHON_BINAIRE</code> (chemin de <code>frython.exe</code>). <code>fryfri --creer-paquet CHEMIN [NOM]</code> crée un paquet autonome <code>&lt;nom&gt;.fy</code> depuis un dossier (<code>__init__.fy</code>, <code>source/</code>), un paquet installé <code>&lt;nom&gt;/&lt;nom&gt;.fy</code> ou un fichier <code>.fy</code> seul. <code>fryfri --updater-paquets</code> met à jour tous les paquets installés présents dans le dépôt (les paquets locaux absents sont ignorés), <code>fryfri --liste-paquets</code> liste les paquets du dépôt, <code>fryfri --liste-mes-paquets</code> liste les paquets installés et <code>fryfri --stats</code> affiche les compteurs des opérations fryfri (enregistrés dans <code>~/.frython/fryfri_stats.txt</code>).</p>
<p>Dans la REPL, <code>quitter()</code> ou <code>sortir()</code> ferme la session. Les blocs (<code>déf</code>, <code>si</code>, <code>pour</code>…) continuent tant que l'indentation ou les parenthèses ne sont pas fermées.</p>
<p>Sous Windows, <code>frython --update</code> interroge GitHub Releases, compare les versions, télécharge <code>frython.exe</code> et <code>fryfri.exe</code>, vérifie leurs empreintes SHA-256 avec <code>SHA256SUMS.txt</code> et remplace les binaires après un test <code>--version</code>. Les paquets de <code>~/.frython/paquets</code> sont conservés.</p>
<p>Le téléchargement n'utilise pas <code>curl</code> : <code>frython --update</code> et <code>fryfri</code> s'appuient sur un module Rust commun (<code>natif/src/telechargement.rs</code>) et sur WinHTTP. Le fichier est écrit en flux (tampon de 256 Kio), reprend après une coupure avec <code>Range</code>, réessaie 4 fois avec une attente croissante (429, 500, 502, 503, 504) et découpe les fichiers de plus de 16 Mio en 4 à 8 segments parallèles quand le serveur accepte <code>Accept-Ranges</code>. La mémoire reste constante, même pour un fichier de plusieurs Go ; <code>fryfri</code> affiche la taille, la durée et le débit réels.</p>
{code_block('''🐓 Frython 3.5.1 — Python en français (natif)
🐓 >>> afficher("Ça marche !")
Ça marche !
🐓 >>> quitter()
Au revoir ! 👋''', "text", "REPL")}
{callout("warning", "<p><code>--retirer-paquet</code> n'accepte qu'un <strong>nom d'enfant direct</strong> du dossier <code>~/.frython/paquets</code>. Depuis la version 2.2.1, les chemins, <code>.</code>, <code>..</code> et les lecteurs Windows sont refusés.</p>")}
""")

# 05 -------------------------------------------------------------------------
_sec("syntaxe", "Syntaxe, blocs et mots-clés", "Syntaxe & blocs", f"""
<p>Les blocs sont délimités par <code>:</code> puis une indentation de 4 espaces (comme en Python). Les commentaires commencent par <code>#</code>. Les instructions simples peuvent être séparées par <code>;</code> sur une même ligne.</p>
{table(["Frython", "Python", "Rôle"], [
    ["<code>si</code> / <code>sinonsi</code> / <code>sinon</code>", "<code>if</code> / <code>elif</code> / <code>else</code>", "Conditions"],
    ["<code>tantque</code> / <code>pour</code> / <code>dans</code>", "<code>while</code> / <code>for</code> / <code>in</code>", "Boucles et appartenance"],
    ["<code>casser</code> / <code>continuer</code> / <code>passer</code>", "<code>break</code> / <code>continue</code> / <code>pass</code>", "Contrôle de boucle"],
    ["<code>déf</code> / <code>retourner</code>", "<code>def</code> / <code>return</code>", "Fonctions"],
    ["<code>classe</code> / <code>soi</code>", "<code>class</code> / <code>self</code>", "Classes et méthodes"],
    ["<code>lambda</code>", "<code>lambda</code>", "Fonction anonyme"],
    ["<code>essayer</code> / <code>sauf</code> / <code>enfin</code> (<code>finalement</code>)", "<code>try</code> / <code>except</code> / <code>finally</code>", "Exceptions"],
    ["<code>lever</code> / <code>affirmer</code>", "<code>raise</code> / <code>assert</code>", "Lever une erreur, assertion"],
    ["<code>importer</code> / <code>de</code> (<code>depuis</code>) / <code>comme</code>", "<code>import</code> / <code>from</code> / <code>as</code>", "Modules et alias"],
    ["<code>et</code> / <code>ou</code> / <code>non</code> / <code>est</code>", "<code>and</code> / <code>or</code> / <code>not</code> / <code>is</code>", "Logique et identité"],
    ["<code>Vrai</code> / <code>Faux</code> / <code>Rien</code>", "<code>True</code> / <code>False</code> / <code>None</code>", "Valeurs spéciales"],
    ["<code>global</code> / <code>nonlocal</code> / <code>supprimer</code>", "<code>global</code> / <code>nonlocal</code> / <code>del</code>", "Portée, suppression"],
])}
<p>Les alias anglais sont acceptés (<code>if</code>, <code>for</code>, <code>while</code>, <code>def</code>, <code>return</code>, <code>class</code>, <code>self</code>, <code>True</code>, <code>False</code>, <code>None</code>…). Les générateurs (<code>rendement</code>/<code>yield</code>), blocs <code>avec</code>/<code>with</code>, coroutines <code>asynchrone</code>/<code>attendre</code> et <code>eval</code>/<code>exec</code> sont pris en charge (voir <a href="#limites">Limites &amp; compatibilité</a>).</p>
{callout("info", "<p>Un identifiant ne peut pas être un mot-clé réservé : par exemple, <code>classe</code> est réservé — utilisez <code>classe_joueur</code>.</p>")}
""")

# 06 -------------------------------------------------------------------------
_sec("types", "Types et littéraux", "Types & littéraux", f"""
{table(["Type", "Exemples", "Nom du type"], [
    ["Entier", "<code>42</code>, <code>-7</code>, <code>1_000_000</code>, <code>0xFF</code>, <code>0b1010</code>, <code>0o17</code>", "<code>entier</code>"],
    ["Décimal", "<code>3.14</code>, <code>1e-3</code>", "<code>decimal</code>"],
    ["Chaîne", "<code>\"texte\"</code>, <code>'texte'</code>, <code>\"\"\"multi-ligne\"\"\"</code>, <code>r\"brut\"</code>", "<code>chaine</code>"],
    ["Chaîne formatée", "<code>f\"Bonjour {nom}, {x:.2f}\"</code>", "<code>chaine</code>"],
    ["Booléen", "<code>Vrai</code>, <code>Faux</code>", "<code>booleen</code>"],
    ["Rien", "<code>Rien</code>", "—"],
    ["Liste", "<code>[1, 2, 3]</code>", "<code>liste</code>"],
    ["Tuple", "<code>(1, 2, 3)</code>", "<code>tuple</code>"],
    ["Dictionnaire", "<code>{\"a\": 1, \"b\": 2}</code>", "<code>dictionnaire</code>"],
    ["Ensemble", "<code>{1, 2, 3}</code>", "<code>ensemble</code>"],
    ["Intervalle", "<code>intervalle(5)</code>, <code>intervalle(1, 10)</code>, <code>intervalle(0, 10, 2)</code>", "<code>intervalle</code>"],
])}
<p>Les chaînes acceptent les séquences d'échappement (<code>\\n</code>, <code>\\t</code>, <code>\\\\</code>, <code>\\\"</code>, <code>\\u00e9</code>…). Les f-strings acceptent les formats : <code>{{x:.2f}}</code>, <code>{{n:d}}</code>, <code>{{x:&gt;10}}</code>, <code>{{x:x}}</code>… La méthode <code>.format()</code>/<code>.formater()</code> est aussi disponible ; les f-strings restent recommandées.</p>
{code_block('''nom = "Frython"
prix = 1234.5
afficher(f"{nom:>10} | {prix:.2f} € | {255:x}")
liste = [10, 20, 30, 40, 50]
afficher(liste[1:4], liste[::-1], liste[-1])
d = {"langage": "Frython", "version": "3.5.1"}
afficher(d["langage"], longueur(d))''', "frython", "types.fy")}
""")

# 07 -------------------------------------------------------------------------
_sec("operateurs", "Opérateurs et structures de contrôle", "Opérateurs & contrôle", f"""
<ul>
  <li><strong>Arithmétiques</strong> : <code>+</code>, <code>-</code>, <code>*</code>, <code>/</code>, <code>//</code>, <code>%</code>, <code>**</code></li>
  <li><strong>Comparaison</strong> : <code>==</code>, <code>!=</code>, <code>&lt;</code>, <code>&lt;=</code>, <code>&gt;</code>, <code>&gt;=</code>, <code>dans</code>, <code>non dans</code>, <code>est</code>, <code>non est</code></li>
  <li><strong>Logiques</strong> : <code>et</code>, <code>ou</code>, <code>non</code> — court-circuit et retour de l'opérande comme en Python</li>
  <li><strong>Binaires</strong> : <code>&amp;</code>, <code>|</code>, <code>^</code>, <code>~</code>, <code>&lt;&lt;</code>, <code>&gt;&gt;</code></li>
  <li><strong>Affectation augmentée</strong> : <code>+=</code>, <code>-=</code>, <code>*=</code>, <code>/=</code>, <code>//=</code>, <code>%=</code>, <code>**=</code>, <code>&amp;=</code>, <code>|=</code>, <code>^=</code>, <code>&lt;&lt;=</code>, <code>&gt;&gt;=</code></li>
  <li><strong>Ternaire</strong> : <code>a si condition sinon b</code></li>
  <li><strong>Indexation et tranches</strong> : <code>l[0]</code>, <code>l[-1]</code>, <code>l[1:5]</code>, <code>l[::-1]</code></li>
</ul>
{code_block('''si x > 0:
    afficher("positif")
sinonsi x < 0:
    afficher("négatif")
sinon:
    afficher("zéro")

tantque i < 10:
    i += 1
    si i == 5:
        continuer
    si i == 8:
        casser

pour element dans liste:
    afficher(element)

mention = "majeur" si age >= 18 sinon "mineur"
plus_grand = maximum(a, b)''', "frython", "controle.fy")}
<p>Les comparaisons peuvent être enchaînées (<code>0 &lt; x &lt; 10</code>). L'opérateur <code>dans</code> fonctionne sur les chaînes, listes, tuples, dictionnaires et ensembles ; <code>non dans</code> est son opposé.</p>
""")

# 08 -------------------------------------------------------------------------
_sec("fonctions", "Fonctions, fermetures et décorateurs", "Fonctions", f"""
{code_block('''déf saluer(nom, salutation="Bonjour", *autres, **options):
    retourner f"{salutation}, {nom}"

déf decorateur(f):
    déf enveloppe(*args, **kwargs):
        afficher("avant")
        retourner f(*args, **kwargs)
    retourner enveloppe

@decorateur
déf calcul(x):
    retourner x * 2

double = lambda x: x * 2''', "frython", "fonctions.fy")}
<p>Les fonctions acceptent les valeurs par défaut, <code>*reste</code>, <code>**options</code>, les arguments nommés, les décorateurs, les fonctions imbriquées, les fermetures (<code>nonlocal</code>, <code>global</code>) et la récursion. Les fonctions génératrices (<code>rendement</code>/<code>yield</code>) sont prises en charge.</p>
{callout("tip", "<p><strong>Palier entier.</strong> Les fonctions numériques pures composées de <code>si</code>/<code>sinon</code>, <code>retourner</code>, d'opérations entières et d'appels récursifs à elles-mêmes (comme <code>fibonacci</code>) sont compilées en instructions entières 64 bits dans <code>intvm.rs</code>, sans encapsulation <code>Value</code>. Les débordements et divisions par zéro restent détectés.</p>")}
""")

# 09 -------------------------------------------------------------------------
_sec("classes", "Classes, héritage et méthodes spéciales", "Classes & héritage", f"""
{code_block('''classe Point:
    déf __init__(soi, x, y):
        soi.x = x
        soi.y = y

    déf norme(soi):
        retourner (soi.x ** 2 + soi.y ** 2) ** 0.5

    déf __str__(soi):
        retourner f"Point({soi.x}, {soi.y})"

classe PointColore(Point):
    déf __init__(soi, x, y, couleur):
        super().__init__(x, y)
        soi.couleur = couleur

p = PointColore(3, 4, "champagne")
afficher(p, p.norme())''', "frython", "points.fy")}
<p>Sont pris en charge : l'héritage simple et multiple, <code>super()</code>, <code>__init__</code>, les attributs de classe, les méthodes, les décorateurs et les méthodes spéciales <code>__str__</code>, <code>__repr__</code>, <code>__len__</code>, <code>__getitem__</code>, <code>__setitem__</code>, <code>__contains__</code>, <code>__iter__</code>, <code>__next__</code>, <code>__call__</code>, <code>__eq__</code>, <code>__lt__</code>…</p>
{callout("info", "<p>Les modules qui utilisent des classes, fermetures, <code>lambda</code>, <code>global</code>/<code>nonlocal</code> ou des décorateurs s'exécutent dans l'interpréteur d'arbre (mode environnement), 100 % fonctionnel mais plus lent que le mode bytecode réservé au code simple.</p>")}
""")

# 10 -------------------------------------------------------------------------
_sec("exceptions", "Exceptions et erreurs", "Exceptions", f"""
{code_block('''essayer:
    x = 1 // 0
sauf ErreurDivisionZero comme e:
    afficher("Division par zéro :", e)
sauf (ErreurType, ErreurValeur):
    afficher("Autre erreur")
sinon:
    afficher("Aucune erreur")
finalement:
    afficher("Fin")

lever ErreurValeur("valeur invalide")
affirmer x > 0, "x doit être positif"''', "frython", "exceptions.fy")}
<p>Les mots-clés sont <code>essayer</code>, <code>sauf</code>, <code>sinon</code>, <code>enfin</code> (alias <code>finalement</code>), <code>lever</code> et <code>affirmer</code>. Les noms d'erreurs français et leurs alias anglais sont acceptés (voir <a href="#erreurs">Erreurs</a>). Un objet erreur expose <code>.message</code> et <code>.type</code> ; les traces d'appels s'affichent en français (« Pile d'appels (du plus ancien au plus récent) »).</p>
<p>Les erreurs prédéfinies sont de vraies classes : on peut en hériter pour créer ses propres erreurs, attrapées par leur type ou par leurs parents. Exemple : <code>classe ErreurReseau(ErreurValeur): passer</code>, puis <code>lever ErreurReseau("délai dépassé")</code> est attrapée par <code>sauf ErreurReseau</code>, <code>sauf ErreurValeur</code> ou <code>sauf Erreur</code>. Une sous-classe avec <code>__init__</code> peut construire son message ; <code>est_sous_classe</code> et <code>estinstance</code> tiennent compte de la hiérarchie.</p>
""")

# 11 -------------------------------------------------------------------------
_sec("comprehensions", "Compréhensions et syntaxes particulières", "Compréhensions", f"""
{code_block('''carres = [x * x pour x dans intervalle(10)]
pairs  = [x pour x dans intervalle(20) si x % 2 == 0]
table  = {x: x * 2 pour x dans intervalle(5)}
uniques = {x % 5 pour x dans intervalle(20)}
grille = [(x, y) pour x dans intervalle(3) pour y dans intervalle(3)]''', "frython", "comprehensions.fy")}
<ul>
  <li>Compréhensions de liste, d'ensemble et de dictionnaire ; plusieurs <code>pour</code> et filtres <code>si</code>.</li>
  <li>La syntaxe génératrice <code>(x pour x dans …)</code> et les appels <code>f(x pour x dans …)</code> sont acceptés et évalués comme des listes ; les fonctions génératrices avec <code>rendement</code> (<code>yield</code>) produisent de vrais générateurs paresseux.</li>
  <li><code>avec</code> (<code>with</code>), <code>asynchrone</code>/<code>attendre</code> (<code>async</code>/<code>await</code>, coroutines exécutées séquentiellement), <code>eval</code>/<code>exec</code> et <code>.format()</code>/<code>.formater()</code> sont pris en charge.</li>
  <li><code>certains</code> (alias <code>any</code>) est vrai si au moins un élément est vrai ; <code>aucun</code> est vrai si aucun élément n'est vrai (négation de <code>certains</code>).</li>
</ul>
""")

# 12 -------------------------------------------------------------------------
_sec("integrees", "Fonctions intégrées", "Fonctions intégrées", f"""
{table(["Frython", "Alias anglais", "Rôle"], [
    ["<code>afficher</code>", "<code>print</code>", "Afficher des valeurs (<code>sep=</code>/<code>separateur=</code>, <code>fin=</code>/<code>end=</code>)"],
    ["<code>saisir</code>", "<code>input</code>", "Lire une ligne au clavier"],
    ["<code>longueur</code>", "<code>len</code>", "Longueur d'une chaîne, liste, tuple, dictionnaire, ensemble, intervalle"],
    ["<code>intervalle</code>", "<code>range</code>", "Plage de nombres (<code>intervalle(stop)</code>, <code>(start, stop, step)</code>)"],
    ["<code>liste</code>, <code>tuple</code>, <code>dictionnaire</code>, <code>ensemble</code>", "<code>list</code>, <code>tuple</code>, <code>dict</code>, <code>set</code>", "Construire des collections"],
    ["<code>chaine</code>, <code>entier</code>, <code>decimal</code>, <code>booleen</code>", "<code>str</code>, <code>int</code>, <code>float</code>, <code>bool</code>", "Conversions"],
    ["<code>repr</code>, <code>type</code>", "<code>repr</code>", "Représentation, nom du type"],
    ["<code>enumerer</code>, <code>zipper</code>", "<code>enumerate</code>, <code>zip</code>", "Itérateurs combinés"],
    ["<code>mapper</code>, <code>filtrer</code>", "<code>map</code>, <code>filter</code>", "Transformation, filtrage"],
    ["<code>trier</code>, <code>inverser</code>", "<code>sorted</code>, <code>reversed</code>", "Tri (<code>key=</code>, <code>inverse=</code>) et inversion"],
    ["<code>somme</code>, <code>maximum</code>, <code>minimum</code>", "<code>sum</code>, <code>max</code>, <code>min</code>", "Agrégats"],
    ["<code>absolu</code>, <code>arrondir</code>, <code>puissance</code>", "<code>abs</code>, <code>round</code>, <code>pow</code>", "Maths simples"],
    ["<code>tous</code>, <code>certains</code>, <code>aucun</code>", "<code>all</code>, <code>any</code>, —", "Quantificateurs (<code>aucun</code> = <code>non certains</code>)"],
    ["<code>suivant</code>, <code>iter</code>, <code>iterer</code>", "<code>next</code>, <code>iter</code>", "Itérateurs"],
    ["<code>ouvrir</code>", "<code>open</code>", "Ouvrir un fichier (<code>\"r\"</code>, <code>\"w\"</code>, <code>\"a\"</code>)"],
    ["<code>divmod</code>, <code>caractere</code>, <code>ordinal</code>", "<code>divmod</code>, <code>chr</code>, <code>ord</code>", "Divers"],
    ["<code>super</code>, <code>estinstance</code>, <code>est_instance</code>", "<code>super</code>, <code>isinstance</code>", "Héritage, test de classe (<code>est_instance(1, entier)</code> renvoie <code>Vrai</code>)"],
    ["<code>representation</code>, <code>binaire</code>, <code>octal</code>, <code>hexadecimal</code>, <code>en_ascii</code>", "<code>repr</code>, <code>bin</code>, <code>oct</code>, <code>hex</code>, <code>ascii</code>", "Représentations"],
    ["<code>octets</code>, <code>tableau_octets</code>, <code>complexe</code>, <code>vue_memoire</code>, <code>ensemble_fige</code>, <code>tranche</code>", "<code>bytes</code>, <code>bytearray</code>, <code>complex</code>, <code>memoryview</code>, <code>frozenset</code>, <code>slice</code>", "Types natifs supplémentaires"],
    ["<code>propriete</code>, <code>methode_statique</code>, <code>methode_classe</code>, <code>objet</code>", "<code>property</code>, <code>staticmethod</code>, <code>classmethod</code>, <code>object</code>", "Descripteurs et classes"],
    ["<code>appelable</code>, <code>repertoire</code>, <code>hacher</code>, <code>identifiant</code>, <code>variables</code>", "<code>callable</code>, <code>dir</code>, <code>hash</code>, <code>id</code>, <code>vars</code>", "Introspection"],
    ["<code>a_attribut</code>, <code>obtenir_attribut</code>, <code>definir_attribut</code>, <code>supprimer_attribut</code>", "<code>hasattr</code>, <code>getattr</code>, <code>setattr</code>, <code>delattr</code>", "Attributs dynamiques"],
    ["<code>est_sous_classe</code>, <code>division_modulo</code>, <code>iterer_async</code>, <code>prochain_async</code>, <code>evaluer</code>, <code>executer</code>, <code>compiler</code>, <code>point_arret</code>", "<code>issubclass</code>, <code>divmod</code>, <code>aiter</code>, <code>anext</code>, <code>eval</code>, <code>exec</code>, <code>compile</code>, <code>breakpoint</code>", "Divers (voir la table complète)"],
    ["<code>aide</code>, <code>sortir</code>, <code>quitter</code>", "<code>help</code>, <code>exit</code>", "Aide et sortie"],
])}
<p><code>afficher(x, sep=\" \", fin=\"\\n\")</code> accepte aussi <code>separateur</code> et <code>end</code>. <code>trier(liste, inverse=Vrai, key=...)</code> accepte <code>reverse</code> et <code>cle</code>.</p>
{callout("warning", "<p><code>estinstance(1, entier)</code> renvoie <code>Faux</code> : le deuxième argument doit être une classe utilisateur (ou <code>type(x)</code>). Les modules <code>mathématiques</code> ne fournissent ni <code>factorielle</code> ni <code>pgcd</code> ni <code>arrondir</code> — utilisez <code>**</code>, <code>//</code>, le <code>arrondir</code> global ou vos propres fonctions.</p>")}
""")

# 13 -------------------------------------------------------------------------
_sec("methodes", "Méthodes des types natifs", "Méthodes natives", f"""
<h3>Listes</h3>
<p><code>ajouter</code> (<code>append</code>), <code>etendre</code> (<code>extend</code>, <code>ajouter_tout</code>), <code>inserer</code> (<code>insert</code>), <code>retirer</code> (<code>remove</code>), <code>extraire</code> (<code>pop</code>), <code>vider</code> (<code>clear</code>), <code>trier</code> (<code>sort</code>), <code>inverser</code> (<code>reverse</code>), <code>indice</code> (<code>index</code>), <code>compter</code> (<code>count</code>), <code>copier</code> (<code>copy</code>). <code>liste.trier(key=..., inverse=Vrai)</code> est pris en charge.</p>
<h3>Chaînes</h3>
<p><code>majuscule</code> (<code>upper</code>), <code>minuscule</code> (<code>lower</code>), <code>capitaliser</code> (<code>capitalize</code>), <code>titrer</code> (<code>title</code>, <code>titre</code>), <code>remplacer</code> (<code>replace</code>), <code>diviser</code> (<code>split</code>, <code>decouper</code>), <code>joindre</code> (<code>join</code>), <code>supprimer_espaces</code> (<code>strip</code>, <code>nettoyer</code>), <code>commencer_par</code> (<code>startswith</code>, <code>commence_par</code>), <code>finir_par</code> (<code>endswith</code>, <code>finit_par</code>), <code>trouver</code> (<code>find</code>), <code>compter</code> (<code>count</code>), <code>indice</code> (<code>index</code>), <code>est_alpha</code>, <code>est_digit</code>, <code>est_alphanum</code>, <code>est_espace</code>, <code>est_majuscule</code>, <code>est_minuscule</code>, <code>est_numerique</code>, <code>centrer</code> (<code>center</code>), <code>aligner_gauche</code> (<code>ljust</code>), <code>aligner_droite</code> (<code>rjust</code>), <code>encoder</code> (<code>encode</code>).</p>
{callout("deprecated", "<p>Il n'y a <strong>pas</strong> de méthode <code>formater</code>/<code>format</code>. Utilisez les f-strings : <code>f\"{x:.2f}\"</code>.</p>")}
<h3>Dictionnaires et ensembles</h3>
<p><strong>Dictionnaires</strong> : <code>obtenir</code> (<code>get</code>), <code>cles</code> (<code>keys</code>), <code>valeurs</code> (<code>values</code>), <code>elements</code> (<code>items</code>), <code>mettre_a_jour</code> (<code>update</code>), <code>extraire</code> (<code>pop</code>, <code>retirer</code>), <code>vider</code> (<code>clear</code>), <code>copier</code> (<code>copy</code>), <code>definir_defaut</code> (<code>setdefault</code>, <code>defini</code>).</p>
<p><strong>Ensembles</strong> : <code>ajouter</code> / <code>ajouter_ensemble</code> (<code>add</code>), <code>retirer</code> (<code>remove</code>), <code>ecarter</code> (<code>discard</code>), <code>union</code>, <code>intersection</code>, <code>difference</code>, <code>difference_symetrique</code>, <code>est_disjoint</code>, <code>est_sous_ensemble</code>, <code>est_sur_ensemble</code>, <code>extraire_aleatoire</code> (<code>pop</code>), <code>mettre_a_jour</code>, <code>vider</code> (<code>clear</code>), <code>copier</code> (<code>copy</code>). Appartenance : <code>x dans ensemble</code>, <code>x non dans ensemble</code>.</p>
<h3>Octets, nombres et autres types</h3>
<p><strong>Octets et tableaux d'octets</strong> : <code>decoder</code>, <code>hexadecimal</code>, <code>depuis_hexadecimal</code> (classe <code>octets</code>), <code>compter</code>, <code>trouver</code>, <code>trouver_dernier</code>, <code>indice</code>, <code>commencer_par</code>, <code>finir_par</code>, <code>diviser</code>, <code>diviser_droite</code>, <code>joindre</code>, <code>remplacer</code>, <code>supprimer_prefixe</code>, <code>supprimer_suffixe</code>, <code>supprimer_espaces</code>, <code>majuscule</code>, <code>minuscule</code>, <code>est_alpha</code>, <code>partitionner</code>, <code>traduire</code>, <code>creer_table</code>. Le <code>tableau_octets</code> ajoute <code>ajouter</code>, <code>etendre</code>, <code>inserer</code>, <code>extraire</code>, <code>retirer</code>, <code>redimensionner</code>, <code>inverser</code>.</p>
<p><strong>Vue mémoire</strong> : <code>reinterpreter</code> (<code>cast</code>), <code>compter</code>, <code>indice</code>, <code>hexadecimal</code>, <code>en_octets</code> (<code>tobytes</code>), <code>vers_liste</code> (<code>tolist</code>), <code>en_lecture_seule</code>, <code>liberer</code>.</p>
<p><strong>Nombres, complexes, tranches, type</strong> : <code>entier.depuis_octets</code>, <code>(n).vers_octets(largeur, ordre)</code>, <code>rapport_entier</code> (<code>as_integer_ratio</code>), <code>compter_bits</code> (<code>bit_count</code>), <code>longueur_bits</code> (<code>bit_length</code>), <code>conjugue</code>, <code>est_entier</code>, <code>decimal.depuis_hexadecimal</code>, <code>complexe.depuis_nombre</code>, <code>tranche(...).indices(longueur)</code>, <code>dictionnaire.depuis_cles</code>, <code>dictionnaire.extraire_dernier</code>, <code>propriete(...).accesseur</code> / <code>modificateur</code> / <code>suppresseur</code>, <code>type.ordre_resolution(cls)</code>.</p>
{callout("tip", "<p>La table complète des 379 éléments (mots-clés, opérateurs, fonctions, méthodes) avec leur nom français est dans <code>docs/fonctions-francais.md</code>.</p>")}
<h3>Fichiers</h3>
<p>Modes de <code>ouvrir</code> : <code>\"r\"</code> (lecture), <code>\"w\"</code> (écriture), <code>\"a\"</code> (ajout). Méthodes : <code>lire</code> (<code>read</code>), <code>lire_ligne</code> (<code>readline</code>), <code>lire_lignes</code> (<code>lignes</code>, <code>lines</code>), <code>ecrire</code> (<code>write</code>), <code>fermer</code> (<code>close</code>). Un fichier ouvert en lecture est itérable ligne par ligne : <code>pour ligne dans f: ...</code>.</p>
{code_block('''f = ouvrir("notes.txt", "w")
f.ecrire("Bonjour\\n")
f.fermer()

f = ouvrir("notes.txt", "r")
pour ligne dans f:
    afficher(ligne.supprimer_espaces())
f.fermer()''', "frython", "fichiers.fy")}
{callout("tip", "<p>Le bloc <code>avec</code>/<code>with</code> est pris en charge : <code>avec ouvrir(\"notes.txt\", \"r\") comme f:</code> ferme le fichier à la sortie. Vous pouvez aussi ouvrir avec <code>f = ouvrir(...)</code> puis fermer avec <code>f.fermer()</code>. <code>lire_lignes</code> est disponible depuis Frython 2.2.1.</p>")}
""")

# 14 -------------------------------------------------------------------------
_sec("modules-natifs", "Modules natifs et modules historiques", "Modules natifs", f"""
<h3>Modules historiques</h3>
{table(["Module", "Alias", "Contenu principal"], [
    ["<code>mathematiques</code> (<code>mathématiques</code>)", "<code>math</code>", "Constantes <code>pi</code>, <code>e</code>, <code>tau</code>, <code>inf</code>, <code>nan</code> ; <code>racine_carree</code> (<code>sqrt</code>), <code>cos</code>/<code>cosinus</code>, <code>sin</code>/<code>sinus</code>, <code>tan</code>, <code>acos</code>, <code>asin</code>, <code>atan</code>, <code>atan2</code>, <code>log</code> (base optionnelle), <code>log10</code>, <code>exp</code>, <code>plancher</code> (<code>floor</code>), <code>plafond</code> (<code>ceil</code>), <code>puissance</code> (<code>pow</code>), <code>hypot</code>, <code>fabs</code>"],
    ["<code>aleatoire</code> (<code>aléatoire</code>)", "<code>random</code>", "<code>graine</code> (<code>seed</code>), <code>entier</code> (<code>randint</code>, bornes incluses), <code>choisir</code> (<code>choice</code>, <code>choix</code>), <code>melanger</code> (<code>shuffle</code>), <code>aleatoire</code> (<code>random</code>), <code>uniforme</code> (<code>uniform</code>)"],
    ["<code>temps</code>", "<code>time</code>", "<code>temps</code> (<code>time</code>), <code>dormir</code> (<code>sleep</code>), <code>chrono</code> (<code>perf_counter</code>)"],
    ["<code>systeme</code> (<code>système</code>)", "<code>sys</code>", "<code>arguments</code> (<code>argv</code>), <code>sortie</code> (<code>exit</code>, <code>sortir</code>)"],
])}
<h3>Modules natifs (Rust, sans dépendance externe)</h3>
{table(["Module", "Fonctions et objets"], [
    ["<code>regex</code> (<code>re</code>, <code>expressions</code>)", "<code>compiler</code>, <code>chercher</code>, <code>correspond</code>, <code>trouver_tous</code>, <code>remplacer</code>, <code>diviser</code>. Un objet regex expose <code>.chercher()</code>, <code>.correspond()</code>, <code>.trouver_tous()</code>, <code>.remplacer()</code>, <code>.diviser()</code>, et les propriétés <code>.motif</code> (chaîne) et <code>.groupes</code> (nombre de groupes)."],
    ["<code>empreintes</code> (<code>hashlib</code>, <code>sha</code>, <code>crypto</code>)", "<code>sha256(texte)</code> → 64 caractères hexadécimaux ; <code>sha256_fichier(chemin)</code> en flux (FIPS 180-4)."],
    ["<code>fichiers</code> (<code>os</code>, <code>fs</code>)", "<code>parcourir</code>, <code>lister</code>, <code>existe</code>, <code>taille</code>, <code>nom</code>, <code>extension</code>, <code>lire_texte</code>, <code>ecrire_texte</code>, <code>creer_dossier</code>, <code>effacer</code>, <code>joindre</code>, <code>dossier_parent</code>, <code>dossier_temporaire</code>, <code>dossier_personnel</code>."],
    ["<code>image</code> (<code>images</code>)", "<code>charger</code>, <code>enregistrer</code> (PPM P3/P6), <code>largeur</code>, <code>hauteur</code>, <code>niveaux_gris</code> (<code>gris</code>), <code>flou</code> (boîte 3×3), <code>contours</code> (Sobel), <code>appliquer(image, \"gris\" | \"flou\" | \"contours\")</code>. Méthodes : <code>.largeur()</code>, <code>.hauteur()</code>, <code>.gris()</code>, <code>.flou()</code>, <code>.contours()</code>, <code>.enregistrer(chemin)</code>."],
    ["<code>parallelisme</code> (<code>threading</code>, <code>threads</code>, <code>parallel</code>, <code>multiprocessing</code>)", "<code>nb_coeurs()</code>, <code>empreintes_fichiers(chemins)</code>, <code>analyser_journal(...)</code>, <code>traiter_images(chemins, filtre, dossier_sortie)</code> — voir <a href=\"#concurrence\">Concurrence &amp; threads</a>."],
])}
<p><strong>Syntaxe regex</strong> : littéraux, <code>.</code>, classes <code>[a-z]</code>/<code>[^…]</code>, <code>\\d \\D \\w \\W \\s \\S \\b \\B</code>, ancres <code>^ $</code>, groupes capturants <code>(…)</code> et non capturants <code>(?:…)</code> (jusqu'à 15 captures), alternatives <code>|</code>, quantificateurs <code>* + ? {{m}} {{m,}} {{m,n}}</code> gourmands ou paresseux (<code>?</code>). Le moteur est conscient de l'UTF-8 : le texte ASCII garde un chemin rapide sur octets, le texte non ASCII est traité par caractères (accents, classes, <code>.</code> et <code>\\b</code>). Les remplacements acceptent <code>$0</code>, <code>$1</code>, <code>$2</code>… et <code>$$</code> pour un dollar littéral.</p>
{code_block('''importer regex
m = regex.compiler("(\\\\d+)-(\\\\d+)")
afficher(m.motif, m.groupes)
afficher(m.chercher("bloc 12-34"))
afficher(regex.trouver_tous("\\\\d+", "1, 22, 333"))
afficher(regex.remplacer("(\\\\w+)@(\\\\w+)", "alice@test", "$2/$1"))

importer empreintes
afficher(empreintes.sha256("abc"))
# ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad

de empreintes importer sha256_fichier''', "frython", "modules.fy")}
{callout("info", "<p>Depuis Frython 2.2.1 : <code>regex.chercher(\".\", \"é\")</code> renvoie <code>\"é\"</code>, les références de remplacement multi-chiffres comme <code>$10</code> fonctionnent, et <code>.motif</code> / <code>.groupes</code> sont de vraies propriétés.</p>")}
""")

# 15 -------------------------------------------------------------------------
_sec("concurrence", "Concurrence et threads natifs", "Concurrence & threads", f"""
<p>Frython n'a pas de GIL : le module <code>parallelisme</code> s'appuie sur <code>std::thread::scope</code> de Rust. Les threads sont de vrais threads du système d'exploitation, sans verrou global, et les valeurs sont libérées de façon déterministe (pas de ramasse-miettes).</p>
<ul>
  <li><code>parallelisme.nb_coeurs()</code> → nombre de cœurs CPU.</li>
  <li><code>parallelisme.empreintes_fichiers(chemins)</code> → dictionnaire <code>chemin → SHA-256</code>, calculé sur plusieurs threads (jusqu'à 2 × cœurs).</li>
  <li><code>parallelisme.analyser_journal(chemin, motif, groupe_ip=1, groupe_statut=4, statut_cible=404)</code> → dictionnaire avec les clés <code>lignes</code>, <code>erreurs</code>, <code>ips</code>, <code>top</code> (liste de tuples <code>(ip, nombre)</code> triée par nombre décroissant puis IP) et <code>threads</code>.</li>
  <li><code>parallelisme.traiter_images(chemins, filtre, dossier_sortie)</code> → nombre d'images traitées en parallèle (<code>\"gris\"</code>, <code>\"flou\"</code>, <code>\"contours\"</code>).</li>
</ul>
{code_block('''# Analyseur de journal serveur géant (regex + threads natifs)
importer parallelisme
resultat = parallelisme.analyser_journal(
    "acces.log",
    "^(\\\\d+\\\\.\\\\d+\\\\.\\\\d+\\\\.\\\\d+) - - \\\\[[^\\\\]]+\\\\] \\"(?:GET|POST) [^\\"]*\\" (\\\\d{3})",
    1, 2, 404)
afficher(resultat["lignes"], resultat["erreurs"], resultat["top"])

# Filtres d'images par lot, pixel par pixel, sur tous les cœurs
importer fichiers
photos = [c pour c dans fichiers.parcourir("photos") si fichiers.extension(c) == "ppm"]
n = parallelisme.traiter_images(photos, "gris", "photos_filtrees")

# SHA-256 de 50 000 fichiers en parallèle + doublons
chemins = fichiers.parcourir("donnees")
empreintes = parallelisme.empreintes_fichiers(chemins)
vus = ensemble()
doublons = 0
pour h dans empreintes.valeurs():
    si h dans vus:
        doublons += 1
    sinon:
        vus.ajouter(h)
afficher(longueur(empreintes), doublons)''', "frython", "gros_travaux.fy")}
{callout("warning", "<p><strong>Limite.</strong> Il n'existe pas d'API <code>Thread</code> générique ni de module <code>multiprocessing</code> à la Python : le multithread passe uniquement par les fonctions natives <code>parallelisme.*</code>. L'itération directe sur un fichier reste disponible : <code>f = ouvrir(\"acces.log\")</code> puis <code>pour ligne dans f:</code>.</p>")}
""")

# 16 -------------------------------------------------------------------------
_sec("paquets", "Paquets et modules utilisateur", "Paquets & modules", f"""
<p>Frython charge des modules <code>.fy</code> et des <strong>paquets</strong> : dossiers contenant un fichier <code>__init__.fy</code>, ou dossiers <code>&lt;nom&gt;/&lt;nom&gt;.fy</code> installés par <code>fryfri</code>, imbriqués sur plusieurs niveaux.</p>
{code_block('''importer mesoutils
de mesoutils.maths importer carre, cube
importer paquets.mesoutils comme mu
importer paquets.mesoutils.maths
afficher(mesoutils.saluer("Frython"), mu.maths.carre(7))''', "frython", "imports.fy")}
<ul>
  <li>Les sous-modules sont attachés au paquet parent : <code>paquets.mesoutils.maths.carre(6)</code> fonctionne.</li>
  <li>Depuis la version 2.2.1, <code>de paquet importer sous_module</code> charge automatiquement le sous-module si <code>__init__.fy</code> ne l'a pas déjà importé.</li>
  <li>Un module s'exécute une seule fois puis est mis en cache ; <code>importer</code> deux fois ne le réexécute pas.</li>
  <li>Chaque module expose <code>__name__</code>, <code>__file__</code> et, pour un paquet, <code>__paquet__</code>.</li>
  <li><strong>Chemins de recherche</strong> : dossier du script, dossier courant, <code>bibliotheque/</code> du dossier courant, <code>bibliotheque/</code> et <code>paquets/</code> à côté de l'exécutable, <code>FRYTHONPATH</code> (séparateur <code>;</code> sous Windows, <code>:</code> ailleurs), <code>~/.frython/paquets</code>.</li>
</ul>
<p><strong>fryfri — le dépôt de paquets Frython.</strong> <code>frython --install geometrie</code> — nom <strong>sans <code>.fy</code></strong> — délègue à <code>fryfri.exe</code> placé à côté de <code>frython.exe</code> (ou dans le <code>PATH</code>) et télécharge <code>paquets/geometrie/geometrie.fy</code> depuis <a href="https://github.com/Artleboss2/fryfri">Artleboss2/fryfri</a>, vérifie le fichier, lance son script d'installation Frython et l'installe dans <code>~/.frython/paquets/geometrie/</code>. Un argument terminé par <code>.fy</code> ou contenant un chemin est refusé : pour un fichier ou un dossier local, utilisez <code>frython --ajouter-paquet</code>. Les alias <code>frython --installer NOM</code>, <code>frython -i NOM</code> et <code>fryfri --installer NOM</code> restent acceptés. Chaque fichier <code>paquets/&lt;nom&gt;/&lt;nom&gt;.fy</code> est généré automatiquement par GitHub Actions à partir de <code>paquets/&lt;nom&gt;/source/</code>, ou localement avec <code>fryfri --creer-paquet</code>, et contient son script d'installation ainsi que son code. Le dépôt contient 79 paquets : les 13 paquets officiels, <code>exemple</code> et 65 paquets 100 % Frython (aucun appel Python) : les 10 paquets ajoutés en 2.4.0 (<code>analyseur_html</code>, <code>barre_progression</code>, <code>chemins</code>, <code>configuration</code>, <code>couleurs_terminal</code>, <code>donnees_json</code>, <code>tableau_texte</code>, <code>texte_emballage</code>, <code>texte_yaml</code>, <code>videos</code>), 15 paquets inspirés de bibliothèques Python : <code>analyse_numerique</code> (scipy), <code>analyse_reseau</code> (python-nmap), <code>apprentissage</code> (scikit-learn), <code>arguments_cli</code> (argparse, click), <code>chiffrement</code> (cryptography), <code>donnees_fictives</code> (Faker), <code>gabarits</code> (Jinja2), <code>graphes</code> (networkx), <code>graphiques_texte</code> (matplotlib), <code>liens_web</code> (requests, urllib), <code>matrices</code> (numpy), <code>processeur</code> (Unicorn), <code>requetes_sql</code> (sqlite3, SQLAlchemy), <code>schemas</code> (pydantic), <code>tableaux_donnees</code> (pandas), 6 paquets utilitaires (<code>cache_lru</code>, <code>version_semantique</code>, <code>diff_texte</code>, <code>suggestions</code>, <code>planificateur</code>, <code>etats</code>), puis 30 nouveaux paquets inspirés de bibliothèques Python (<code>affichage_joli</code>, <code>arbre_prefixes</code>, <code>automate_mots</code>, <code>bissection</code>, <code>chemins_json</code>, <code>collections_triees</code>, <code>compression</code>, <code>compteurs</code>, <code>diff_donnees</code>, <code>encodage_texte</code>, <code>file_double</code>, <code>filtres_probabilistes</code>, <code>fonctionnels</code>, <code>formats_humains</code>, <code>formules</code>, <code>hasard</code>, <code>iterateurs</code>, <code>jetons</code>, <code>journal</code>, <code>jours_feries</code>, <code>motifs_noms</code>, <code>nombres_decimaux</code>, <code>nombres_lettres</code>, <code>similarite</code>, <code>structure_binaire</code>, <code>tableau_bits</code>, <code>tas</code>, <code>telephones</code>, <code>texte_toml</code>, <code>xml_simple</code>), puis 4 paquets inspirés de bibliothèques Python marqués non officiels (écrits par Artleboss2, sans affiliation avec les projets officiels) : <code>langgraph</code>, <code>pytorch</code>, <code>scikit_learn</code> et <code>transformers</code>. La page Packages lit aussi la liste du dépôt en direct depuis GitHub.</p>
{code_block('''frython --install geometrie        # paquet du dépôt fryfri, nom sans .fy
frython --install geometrie dates  # plusieurs paquets en une commande
frython --installer geometrie      # alias accepté
frython --ajouter-paquet .\\mon_paquet   # paquet local : dossier avec __init__.fy, <nom>.fy ou fichier .fy
frython --paquets                  # liste les paquets installés et les chemins
frython --retirer-paquet mon_paquet  # désinstalle proprement''', "powershell", "PowerShell")}
{code_block('''fryfri --liste-mes-paquets         # liste les paquets installés (alias : --paquets)
fryfri --desinstaller geometrie    # désinstalle un paquet
fryfri --updater-paquets           # met à jour tous les paquets installés
fryfri --liste-paquets             # liste les paquets du dépôt
fryfri --creer-paquet mon_paquet   # crée un paquet autonome depuis un dossier ou un fichier .fy
fryfri --stats                     # nombre de paquets créés, installés, etc.''', "powershell", "PowerShell")}
<p><strong>Six nouveaux paquets utilitaires 100 % Frython dans le dépôt fryfri</strong> (sans aucun appel Python) : <code>cache_lru</code> (cache LRU avec statistiques et mémorisation), <code>version_semantique</code> (versions, comparaison, plages, tri), <code>diff_texte</code> (différences par lignes, mots ou caractères, similarité, diff unifié), <code>suggestions</code> (distance de Levenshtein et termes proches), <code>planificateur</code> (expressions cron à 5 champs, description en français, prochaines dates) et <code>etats</code> (machines à états finis : transitions, gardes, actions, historique, diagramme Mermaid).</p>
<p><strong>Quinze paquets 100 % Frython de plus dans le dépôt fryfri</strong> (sans aucun appel Python), inspirés de bibliothèques Python et traduits en français : <code>analyse_numerique</code> (intégration, racines, interpolation ; inspiré de scipy), <code>analyse_reseau</code> (ports, cibles et sorties nmap XML ou grepable ; inspiré de python-nmap), <code>apprentissage</code> (k plus proches voisins, k-moyennes, régression et évaluation ; inspiré de scikit-learn), <code>arguments_cli</code> (options et aide en ligne de commande ; inspiré d'argparse et click), <code>chiffrement</code> (Base64, César, Vigenère, XOR, SHA-256 et signature ; inspiré de cryptography), <code>donnees_fictives</code> (fausses données françaises reproductibles ; inspiré de Faker), <code>gabarits</code> (gabarits texte avec variables, conditions et boucles ; inspiré de Jinja2), <code>graphes</code> (graphes pondérés, parcours et plus courts chemins ; inspiré de networkx), <code>graphiques_texte</code> (barres, courbes et histogrammes en texte ; inspiré de matplotlib), <code>liens_web</code> (analyse et construction d'adresses Web ; inspiré de requests et urllib), <code>matrices</code> (produit, déterminant, inverse et résolution de systèmes ; inspiré de numpy), <code>processeur</code> (émulateur de processeur à registres ; inspiré d'Unicorn), <code>requetes_sql</code> (construction et paramétrage de requêtes SQL ; inspiré de sqlite3 et SQLAlchemy), <code>schemas</code> (validation de dictionnaires par schéma ; inspiré de pydantic) et <code>tableaux_donnees</code> (filtres, tris, groupes, jointures et pivots ; inspiré de pandas). La page Packages lit la liste du dépôt en direct depuis GitHub.</p>
<p><strong>Quatre paquets non officiels dans le dépôt fryfri</strong> (écrits par Artleboss2, sans affiliation ni approbation des projets officiels), inspirés de bibliothèques Python et traduits en français : <code>pytorch</code> (tenseurs, différentiation automatique, couches, softmax et SGD ; inspiré de PyTorch), <code>transformers</code> (tokenizer BPE, attention masquée et classeur de texte ; inspiré de Hugging Face Transformers), <code>scikit_learn</code> (arbre CART, forêt aléatoire, Bayes, régressions, KMeans, Pipeline et validation croisée ; inspiré de scikit-learn) et <code>langgraph</code> (graphes d'états, routage conditionnel, points de contrôle et reprise ; inspiré de LangGraph).</p>
<p>La bibliothèque officielle <code>bibliotheque/</code> fournit 13 paquets prêts à l'emploi : <code>statistiques</code>, <code>geometrie</code>, <code>probabilites</code>, <code>chaines</code>, <code>structures</code>, <code>algorithmes</code>, <code>fractions</code>, <code>csv_simple</code>, <code>dates</code>, <code>validation</code>, <code>markdown_simple</code>, <code>unites</code> et <code>pourcentages</code>. Chaque paquet est un dossier avec <code>__init__.fy</code>, souvent complété par des sous-modules.</p>
{code_block('''importer statistiques
importer geometrie
importer dates
afficher(statistiques.moyenne([2, 4, 6]))
afficher(geometrie.aire_cercle(3))
afficher(dates.formater_date(2026, 12, 21))''', "frython", "bibliotheque.fy")}
<p>Les exemples <code>*_demo.fy</code> de <code>examples/</code> montrent chaque paquet en situation ; les tests se lancent avec <code>frython tests_natif/test_bibliotheque.fy</code>.</p>
{callout("warning", "<p><strong>Limites.</strong> Les paquets Python externes exigeant CPython ou des extensions C (pip, <code>functools</code>) ne sont pas chargeables ; les modules <code>.py</code> compatibles et les packages namespace sont pris en charge depuis la 2.3.0. Il n'y a pas d'API <code>Thread</code> générique : le multithread passe par <code>parallelisme.*</code>.</p>")}
""")

# 17 -------------------------------------------------------------------------
_sec("erreurs", "Erreurs et exceptions", "Erreurs", f"""
<p>Les noms canoniques sont en français ; les alias anglais sont acceptés. Un objet erreur expose <code>.message</code> et <code>.type</code>.</p>
{table(["Français", "Anglais", "Cas typique"], [
    ["<code>Erreur</code> / <code>Exception</code>", "<code>Exception</code>", "Erreur générique"],
    ["<code>ErreurValeur</code>", "<code>ValueError</code>", "Valeur invalide"],
    ["<code>ErreurType</code>", "<code>TypeError</code>", "Mauvais type"],
    ["<code>ErreurNom</code>", "<code>NameError</code>", "Nom non défini"],
    ["<code>ErreurIndex</code>", "<code>IndexError</code>", "Indice hors limites"],
    ["<code>ErreurCle</code>", "<code>KeyError</code>", "Clé absente"],
    ["<code>ErreurDivisionZero</code>", "<code>ZeroDivisionError</code>", "Division par zéro"],
    ["<code>ErreurFichier</code>", "<code>FileNotFoundError</code>", "Fichier introuvable"],
    ["<code>ErreurPermission</code>", "<code>PermissionError</code>", "Accès refusé"],
    ["<code>ErreurAttribut</code>", "<code>AttributeError</code>", "Attribut absent"],
    ["<code>ErreurRecursion</code>", "<code>RecursionError</code>", "Récursion trop profonde"],
    ["<code>ErreurSyntaxe</code>", "<code>SyntaxError</code>", "Erreur de syntaxe"],
    ["<code>ErreurAssertion</code>", "<code>AssertionError</code>", "Assertion fausse"],
    ["<code>ErreurImport</code>", "<code>ImportError</code> / <code>ModuleNotFoundError</code>", "Module inconnu"],
    ["<code>ErreurDebordement</code>", "<code>OverflowError</code>", "Débordement"],
    ["<code>ErreurArret</code>", "<code>StopIteration</code>", "Fin d'itérateur"],
    ["<code>ErreurFinFichier</code>", "<code>EOFError</code>", "Fin de fichier"],
    ["<code>InterruptionClavier</code>", "<code>KeyboardInterrupt</code>", "Interruption clavier"],
    ["<code>ErreurOS</code>", "<code>OSError</code>", "Erreur système"],
    ["<code>ErreurRuntime</code>", "<code>RuntimeError</code>", "Erreur d'exécution"],
    ["<code>ErreurTimeout</code>", "<code>TimeoutError</code>", "Délai dépassé"],
    ["<code>ErreurUnicode</code>", "<code>UnicodeError</code>", "Erreur d'encodage"],
])}
{code_block('''essayer:
    afficher(10 // 0)
sauf ErreurDivisionZero comme e:
    afficher(e.type, e.message)''', "frython", "erreurs.fy")}
<p>Les erreurs de syntaxe affichent le fichier, la ligne et la colonne, un extrait du code avec une flèche <code>^</code>, le message et un conseil. Les erreurs d'exécution affichent un titre lisible, le fichier, la pile d'appels et un conseil adapté au type d'erreur ; les assertions indiquent aussi la ligne fautive. Les noms d'erreurs prédéfinis sont des classes : <code>classe MonErreur(ErreurValeur): passer</code> crée une erreur personnalisée, attrapée par <code>sauf MonErreur</code>, <code>sauf ErreurValeur</code> ou <code>sauf Erreur</code>.</p>
""")

# 18 -------------------------------------------------------------------------
_sec("limites", "Limites et compatibilité", "Limites & compatibilité", f"""
<p>Frython reprend la sémantique de Python pour l'essentiel (indentation, f-strings, opérateurs, littéraux, compréhensions, tranches, fonctions, classes, exceptions, décorateurs, <code>lambda</code>, <code>*args</code>, <code>**kwargs</code>), avec ses propres limites.</p>
{table(["Fonctionnalité", f"Statut dans Frython {VERSION}"], [
    ["Modules <code>.fy</code>, paquets avec <code>__init__.fy</code>, sous-modules", "<span class=\"badge badge-success\">Pris en charge</span>"],
    ["Modules natifs Rust (regex, SHA-256, fichiers, images PPM, parallélisme)", "<span class=\"badge badge-success\">Pris en charge</span>"],
    ["Générateurs, <code>rendement</code> (<code>yield</code>)", "<span class=\"badge badge-success\">Pris en charge</span>"],
    ["<code>avec</code> / <code>with</code>", "<span class=\"badge badge-success\">Pris en charge</span>"],
    ["<code>asynchrone</code>/<code>attendre</code> (<code>async</code>/<code>await</code>)", "<span class=\"badge badge-success\">Pris en charge</span> — coroutines exécutées séquentiellement, sans boucle d'événements"],
    ["<code>eval</code> / <code>exec</code>", "<span class=\"badge badge-success\">Pris en charge</span>"],
    ["Méthode <code>.format()</code> / <code>formater</code>", "<span class=\"badge badge-success\">Pris en charge</span>"],
    ["Modules <code>.py</code> compatibles et packages namespace", "<span class=\"badge badge-success\">Pris en charge</span>"],
    ["Paquets Python externes (pip, extensions C, <code>functools</code>)", "<span class=\"badge badge-warning\">Non chargeables</span>"],
    ["API <code>Thread</code> générique", "<span class=\"badge badge-warning\">Non disponible</span> — utiliser <code>parallelisme.*</code>"],
    ["Serveur HTTP, API web, IA intégrée, interop C/Python", f"<span class=\"badge badge-muted\">Hors périmètre de la version {VERSION}</span>"],
])}
{callout("info", "<p><strong>Bon à savoir.</strong> Les générateurs, blocs <code>avec</code>, coroutines <code>asynchrone</code>/<code>attendre</code>, <code>eval</code>/<code>exec</code>, <code>.format()</code> et les imports <code>.py</code> compatibles fonctionnent. Les coroutines s'exécutent séquentiellement avec <code>attendre</code> ; il n'y a pas de boucle d'événements ni de serveur HTTP intégré.</p>")}
<p>Les assistants IA connaissent Python : fournissez-leur <a href="../llms.txt">llms.txt</a> ou <a href="../llms-full.txt">llms-full.txt</a> pour obtenir du code Frython correct.</p>
""")

# 19 -------------------------------------------------------------------------
_sec("benchmarks", "Benchmarks et méthodologie", "Benchmarks", f"""
<p>Mesures réalisées sur la même machine Windows (4 cœurs) face à <strong>CPython 3.14.3</strong>, avec le même algorithme dans les deux langages. Temps d'exécution : meilleur de 3 exécutions. Scripts dans <a href="{REPO}/tree/main/benchmarks" target="_blank" rel="noopener"><code>benchmarks/</code></a>.</p>
{table(["Benchmark", "Frython 3.5", "CPython 3.14.3", "Écart"], [
    ["<code>boucle</code> — 10 000 000 d'itérations", "<strong>0,41 s</strong>", "3,66 s", "3,25 s plus rapide (8,8×)"],
    ["<code>crible</code> — Ératosthène, n = 6 000 000", "<strong>0,67 s</strong>", "4,12 s", "3,45 s plus rapide (6,2×)"],
    ["<code>comprehension</code> — 36 M d'itérations + tri de 1,2 M", "<strong>0,37 s</strong>", "4,22 s", "3,85 s plus rapide (11,3×)"],
    ["<code>matrices</code> — multiplication 260 × 260", "<strong>0,73 s</strong>", "5,02 s", "4,29 s plus rapide (6,9×)"],
    ["<code>fibonacci</code> — récursif naïf <code>fib(35)</code>", "<strong>0,015 s</strong>", "2,69 s", "2,68 s plus rapide (178×)"],
    ["<code>journal</code> — 2 000 000 de lignes, regex + threads", "<strong>0,34 s</strong>", "3,66 s", "3,32 s plus rapide (10,8×)"],
    ["<code>images</code> — 20 images 640×480 en niveaux de gris", "<strong>0,12 s</strong>", "5,54 s", "5,43 s plus rapide (47×)"],
    ["<code>empreintes</code> — SHA-256 de 50 000 fichiers + doublons", "<strong>2,86 s</strong>", "10,91 s", "8,05 s plus rapide (3,8×)"],
])}
{callout("warning", "<p><strong>Note de mesure.</strong> Pour <code>journal</code>, <code>images</code> et <code>empreintes</code>, les scripts Frython s'appuient sur les modules natifs Rust et leurs threads (<code>parallelisme.*</code>), alors que les scripts Python utilisent la bibliothèque standard (regex, <code>hashlib</code>, boucles Python) sans extension C. Ce sont des comparaisons de programmes complets, chacun avec ses outils intégrés ; les cinq autres benchmarks comparent du code de langage pur. Pour <code>fibonacci</code>, le palier entier de Frython mémoïse automatiquement les fonctions récursives pures à un argument, alors que le script Python reste naïf : le même code source est exécuté, mais pas avec le même coût algorithmique à l'exécution.</p>")}
<h3>Mémoire et démarrage</h3>
<p>Sur le pic de mémoire de travail mesuré, Frython consomme moins que CPython sur les huit scripts : <code>boucle</code> 3,8 Mo contre 10,1 Mo, <code>crible</code> 9,4 Mo contre 55,8 Mo, <code>comprehension</code> 104,5 Mo contre 524 Mo, <code>matrices</code> 7,1 Mo contre 14,2 Mo, <code>fibonacci</code> 3,8 Mo contre 10,1 Mo, <code>journal</code> 5,1 Mo contre 13,2 Mo, <code>images</code> 7,6 Mo contre 17,2 Mo et <code>empreintes</code> 24,6 Mo contre 28,7 Mo. Depuis la 3.5.0, les textes utilisent <code>Rc&lt;Box&lt;str&gt;&gt;</code> (8 octets de moins par chaîne) : sur le 9e benchmark <code>benchmarks/texte.fy</code> (300 000 chaînes uniques, dictionnaire de 60 000 mots et recherches), le pic de mémoire de travail passe de 62,7 Mo en 3.4.0 à 57,4 Mo en 3.5.0. La mesure est reproductible avec <code>python benchmarks/mesurer_memoire.py --reference &lt;frython-3.4.0.exe&gt;</code>. Au démarrage, la médiane est de <strong>13,0 ms</strong> pour <code>frython.exe -c "passer"</code> contre <strong>60,9 ms</strong> pour <code>python -c pass</code> (5 exécutions).</p>
<p>Les données des trois gros travaux sont générées par <code>python benchmarks/preparer_donnees.py</code> dans le dossier temporaire. Les temps varient selon la charge de la machine : relancez les scripts pour comparer. Voir aussi les <a href="../#benchmarks">graphiques de benchmarks</a> sur l'accueil.</p>
""")

# 20 -------------------------------------------------------------------------
_sec("architecture", "Compilateur, VM et architecture", "Compilateur & architecture", f"""
{code_block('''Code Frython (.fy)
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
     Résultat''', "text", "pipeline")}
{table(["Fichier", "Responsabilité"], [
    ["<code>lexer.rs</code>", "Tokenisation (mots-clés français et alias, opérateurs, indentation)"],
    ["<code>parser.rs</code> / <code>ast.rs</code>", "Analyse syntaxique complète (blocs, compréhensions, classes, f-strings)"],
    ["<code>resolver.rs</code>", "Résolution des noms et emplacements ; décide du mode rapide"],
    ["<code>vm.rs</code>", "Compilateur bytecode + machine virtuelle à pile, super-instructions"],
    ["<code>intvm.rs</code>", "Palier entier 64 bits pour les fonctions récursives pures (<code>fibonacci</code>, factorielle, PGCD…)"],
    ["<code>interp.rs</code>", "Interpréteur d'arbre (classes, fermetures, lambda), opérateurs, itérateurs, exceptions, modules et paquets"],
    ["<code>value.rs</code>", "Valeurs compactes de 16 octets, textes allégés (<code>Rc&lt;Box&lt;str&gt;&gt;</code>), listes d'entiers et de booléens compactes, environnements, types, objets module/image/regex"],
    ["<code>builtins.rs</code>", "Fonctions intégrées, méthodes, modules historiques, tri natif"],
    ["<code>regex.rs</code>, <code>crypto.rs</code>, <code>image.rs</code>, <code>stdlib.rs</code>", "Modules natifs Rust : regex, SHA-256, images PPM, fichiers, threads"],
    ["<code>main.rs</code>", "CLI, REPL, aide, liste des mots-clés, gestion des paquets"],
    ["<code>bin/fryfri.rs</code>", "CLI <code>fryfri</code> : téléchargement, vérification et installation des paquets <code>.fy</code> avec animations colorées"],
])}
<p><strong>Mode rapide.</strong> Les modules sans classes, closures, lambdas, <code>global</code>/<code>nonlocal</code> ni décorateurs sont compilés en bytecode : variables en emplacements numérotés, <code>Value</code> de 16 octets, entiers <code>i64</code> non encapsulés, listes d'entiers et de booléens compactes, trames d'appel sur la pile, super-instructions (test + saut fusionnés, <code>x % c</code>, <code>x * x</code>, <code>x += 1</code>, appels récursifs fusionnés) et tri natif des entiers et des chaînes.</p>
<p><strong>Palier entier.</strong> Les fonctions numériques pures composées de <code>si</code>/<code>sinon</code>, <code>retourner</code>, d'opérations entières, de comparaisons et d'appels récursifs à elles-mêmes sont compilées en instructions entières 64 bits, avec trames sur pile, sans <code>Value</code> ni compteur de références. Les fonctions récursives pures à un argument sont mémoïsées automatiquement, ce qui explique le temps de <code>fib(35)</code> (0,015 s) face au script Python naïf. Les débordements et divisions par zéro restent détectés ; un appel avec un mauvais nombre d'arguments lève <code>ErreurType</code>.</p>
<p><strong>Mode environnement.</strong> Les modules avec classes, closures, <code>lambda</code>, <code>global</code>/<code>nonlocal</code> ou générateurs utilisent l'interpréteur d'arbre : mêmes sémantiques, exécution plus lente. Il n'y a ni ramasse-miettes ni GIL ; le cœur Rust n'utilise aucune dépendance externe.</p>
""")

# 21 -------------------------------------------------------------------------
_FAQ = [
    ("Frython est-il un paquet Python ?", "Non. Frython 2.x est un langage natif écrit en Rust. <code>frython.exe</code> est un binaire autonome ; Python n'est pas nécessaire à l'exécution. L'ancien paquet <code>pip install frython</code> (1.x) reste disponible pour la rétrocompatibilité."),
    ("Frython est-il plus rapide que Python ?", "Oui sur les huit benchmarks comparés, avec au moins une seconde d'écart : boucle, crible, compréhension, matrices, fibonacci récursif <code>fib(35)</code> (178×, palier entier avec mémoïsation automatique), analyse de 2 M de lignes de journal, filtres d'images (47×) et SHA-256 de 50 000 fichiers en parallèle (3,8×). Voir la section Benchmarks et sa note de mesure."),
    ("Puis-je écrire du Python classique ?", "La syntaxe est celle de Python et les alias anglais (<code>def</code>, <code>print</code>, <code>range</code>, <code>for</code>, <code>in</code>…) sont acceptés. Le français est la syntaxe principale."),
    ("Quels modules sont disponibles ?", "Modules natifs : <code>regex</code>, <code>empreintes</code>, <code>fichiers</code>, <code>image</code>, <code>parallelisme</code> ; modules historiques : <code>mathematiques</code>, <code>aleatoire</code>, <code>temps</code>, <code>systeme</code>. Frython charge ses modules <code>.fy</code>, les modules <code>.py</code> compatibles, les paquets avec <code>__init__.fy</code> et les packages namespace. Les paquets Python externes exigeant CPython ou des extensions C (pip) ne sont pas chargeables."),
    ("Frython gère-t-il les gros travaux et le multithread ?", "Oui : <code>parallelisme.analyser_journal</code> analyse des millions de lignes avec regex sur plusieurs threads, <code>parallelisme.traiter_images</code> applique des filtres pixel par pixel en parallèle et <code>parallelisme.empreintes_fichiers</code> calcule le SHA-256 de dizaines de milliers de fichiers. Les threads sont natifs (Rust <code>std::thread::scope</code>), sans GIL."),
    ("Quelles fonctionnalités ne sont pas prises en charge ?", "Les paquets Python externes exigeant CPython ou des extensions C (pip), <code>functools</code>, l'API <code>Thread</code> générique (remplacée par <code>parallelisme.*</code>), les serveurs HTTP, les API web, l'IA intégrée et l'interopérabilité C/Python. Les générateurs, blocs <code>avec</code>, coroutines <code>asynchrone</code>/<code>attendre</code> (séquentielles), <code>eval</code>/<code>exec</code>, <code>.format()</code> et les imports <code>.py</code> compatibles sont pris en charge."),
    ("Les IA peuvent-elles écrire du Frython ?", "Oui : fournissez <a href=\"../llms.txt\">llms.txt</a> ou <a href=\"../llms-full.txt\">llms-full.txt</a> à votre assistant. Le code Frython est du Python avec la table de traduction française."),
    ("Sur quelles plateformes Frython fonctionne-t-il ?", "Windows (installateur et <code>frython.exe</code> fournis). Le code Rust se compile aussi avec <code>cargo build --release</code> dans <code>natif/</code> pour Linux et macOS ; aucun binaire précompilé n'est publié pour ces deux systèmes à ce jour."),
    ("Le Playground exécute-t-il le vrai compilateur Frython ?", "Non. Le Playground du site est une démonstration : un mini-interpréteur écrit en JavaScript exécute un sous-ensemble du langage directement dans votre navigateur (sans serveur). Les modules <code>fichiers</code>, <code>image</code>, <code>parallelisme</code> et les classes n'y sont pas disponibles. Pour le compilateur complet, installez <code>frython.exe</code>."),
]
_faq_html = "".join(f"<h3>{q}</h3><p>{a}</p>" for q, a in _FAQ)
_sec("faq", "Questions fréquentes", "FAQ", _faq_html)

# 22 -------------------------------------------------------------------------
_sec("contribuer", "Contribuer et licence", "Contribuer", f"""
<ol>
  <li>Forkez le <a href="{REPO}" target="_blank" rel="noopener">dépôt GitHub</a>.</li>
  <li>Créez une branche : <code>git checkout -b fonctionnalite/ma-fonctionnalite</code>.</li>
  <li>Lancez les tests du langage : <code>natif/target/release/frython.exe tests_natif/test_langage.fy</code>, <code>test_rapide.fy</code>, <code>test_modules.fy</code> et <code>test_bibliotheque.fy</code>.</li>
  <li>Générez les données (<code>python benchmarks/preparer_donnees.py</code>) et testez les benchmarks et l'ancien paquet Python (<code>python -m unittest tests/test_frython.py -v</code>).</li>
  <li>Ouvrez une <a href="{REPO}/pulls" target="_blank" rel="noopener">Pull Request</a> et suivez le <a href="../legal/code-of-conduct/">code de conduite</a>. Pour une faille de sécurité, consultez la <a href="../security/">politique de sécurité</a>.</li>
</ol>
<p>Pour une question ouverte, une idée ou le partage d'un projet, utilisez les <a href="{DISCUSSIONS}" target="_blank" rel="noopener">GitHub Discussions</a>. Pour soutenir le développement, le programme <a href="{SPONSORS}" target="_blank" rel="noopener">GitHub Sponsors</a> est ouvert.</p>
<p>Contact : <a href="mailto:{EMAIL_CONTACT}">{EMAIL_CONTACT}</a> · Support : <a href="mailto:{EMAIL_SUPPORT}">{EMAIL_SUPPORT}</a> · Sécurité : <a href="mailto:{EMAIL_SECURITY}">{EMAIL_SECURITY}</a>.</p>
<p><strong>Licence MIT</strong> — libre d'utilisation, de modification et de distribution. Voir <a href="../legal/license/">Licence &amp; crédits</a>.</p>
""")


SECTIONS = [dict(s, num="%02d" % (i + 1)) for i, s in enumerate(_SECTIONS)]
FAQ = _FAQ
