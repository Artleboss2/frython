<div align="center">

<img src="assets/frython.png" alt="Logo Frython™ : coq à la baguette — langage de programmation français" width="170">

# 🐓 Frython™ 3.5 — le langage de programmation 100 % français

### *Python en français, natif, sans Python à l'exécution — et plus rapide que CPython sur les scripts courants comme sur les gros travaux*

[![Rust](https://img.shields.io/badge/Rust-natif-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Version](https://img.shields.io/badge/Version-3.5.1-blue?style=for-the-badge)](https://github.com/Artleboss2/frython/releases)
[![Licence MIT](https://img.shields.io/badge/Licence-MIT-green?style=for-the-badge)](LICENSE)
[![Tests](https://img.shields.io/badge/Tests-✅%20Passés-brightgreen?style=for-the-badge)](tests_natif/)
[![Docs](https://img.shields.io/badge/Documentation-📚-yellow?style=for-the-badge)](documentation.md)
[![LLM](https://img.shields.io/badge/IA%20%2F%20LLM-llms.txt-purple?style=for-the-badge)](llms.txt)
[![Site](https://img.shields.io/badge/Site-frython.dev-blue?style=for-the-badge)](https://frython.dev/)
[![Discussions](https://img.shields.io/badge/Discussions-GitHub-4c8bf5?style=for-the-badge&logo=github&logoColor=white)](https://github.com/Artleboss2/frython/discussions)
[![GitHub Sponsors](https://img.shields.io/badge/Sponsors-GitHub%20Sponsors-ea4aaa?style=for-the-badge&logo=github&logoColor=white)](https://github.com/sponsors/Artleboss2)

**Langage de programmation français · Python en français · programmer en français · code en français · alternative française à Python**

</div>

---

## 🥐 Qu'est-ce que Frython™ ?

**Frython™** est un vrai langage de programmation **entièrement en français**. Il ressemble à Python, mais tout est traduit : les mots-clés (`si`, `sinon`, `tantque`, `pour`, `déf`, `classe`), les fonctions intégrées (`afficher`, `longueur`, `intervalle`, `trier`), les méthodes (`ajouter`, `trier`, `majuscule`), les modules (`mathématiques`, `aléatoire`, `temps`, `système`, `regex`, `empreintes`, `fichiers`, `image`, `parallélisme`) et les messages d'erreur (`ErreurValeur`, `ErreurType`, `ErreurNom`…).

Ce n'est **pas** un paquet Python : `frython.exe` est un **exécutable natif autonome écrit en Rust**. Il lit les fichiers `.fy`, les compile en octets et les exécute dans sa propre machine virtuelle, avec un **palier entier spécialisé** pour les fonctions numériques récursives. **Python n'est pas nécessaire à l'exécution.** Les alias anglais (`def`, `print`, `range`, `for`, `in`…) restent acceptés.

> *« Pourquoi programmer en anglais quand on peut le faire en français avec 3 fois plus de mots ? » — Victor Hugo, probablement*

---

## 🇫🇷 La mission française : rendre au français sa place dans le code

Pendant trop longtemps, les francophones ont été **oubliés dans l'industrie de la programmation**. Les langages dominants, les mots-clés, la documentation et les outils parlent presque tous anglais. Des millions de personnes apprennent à coder dans une langue qui n'est pas la leur, et la création logicielle française reste invisible derrière des noms et des syntaxes anglophones.

**Frython veut changer cela.** Un langage complet, natif, rapide et fier de sa langue donne aux francophones un outil pour créer, enseigner et partager leurs projets en français. Avec Frython et les projets français qui l'accompagnent, le français peut prendre sa place — puis **dominer l'industrie du code**. Le français n'est pas une langue du passé : c'est une langue d'avenir, d'algorithmes, de recherche et de logiciels. Chaque programme en français, chaque bibliothèque, chaque article, chaque dépôt francophone rend cet avenir plus proche.

> *« Les Français ne sont pas oubliés dans le code : ils arrivent. »*

**English summary:** French speakers have been forgotten in the coding industry. Frython gives them a real, native, fast programming language in French. With Frython and French projects, French can take its place in software — and lead it.

---

## ⚡ Performances : Python contre Frython

Mêmes calculs, même machine (Windows, 4 cœurs), même algorithme, **CPython 3.14.3**, meilleur temps sur 3 exécutions. Les données des trois gros travaux sont générées dans le dossier temporaire par `python benchmarks/preparer_donnees.py`. Scripts dans [`benchmarks/`](benchmarks/).

| Script comparé | 🐓 Frython 3.5 | 🐍 CPython 3.14 | Écart |
|---|---|---|---|
| **`boucle`** — 10 000 000 d'itérations | **0,41 s** | 3,66 s | **3,25 s plus rapide** (8,8×) |
| **`crible`** — crible d'Ératosthène, n = 6 000 000 | **0,67 s** | 4,12 s | **3,45 s plus rapide** (6,2×) |
| **`comprehension`** — 36M d'itérations + tri de 1,2M | **0,37 s** | 4,22 s | **3,85 s plus rapide** (11,3×) |
| **`matrices`** — multiplication 260×260 | **0,73 s** | 5,02 s | **4,29 s plus rapide** (6,9×) |
| **`fibonacci`** — récursif naïf `fib(35)` | **0,015 s** | 2,69 s | **2,68 s plus rapide** (178×) |
| **`journal`** — analyser 2 000 000 de lignes (regex + threads natifs) | **0,34 s** | 3,66 s | **3,32 s plus rapide** (10,8×) |
| **`images`** — 20 images 640×480, niveaux de gris pixel par pixel | **0,12 s** | 5,54 s | **5,43 s plus rapide** (47×) |
| **`empreintes`** — SHA-256 de 50 000 fichiers en parallèle + doublons | **2,86 s** | 10,91 s | **8,05 s plus rapide** (3,8×) |

✅ **Chaque benchmark comparé est plus rapide d'au moins 1 seconde**, y compris fibonacci récursif et les trois travaux lourds. Les temps varient selon la charge de la machine : relancez `benchmarks/*.fy` et `benchmarks/*.py` pour vérifier. Pour `fibonacci`, le palier entier de Frython mémoïse automatiquement les fonctions récursives pures à un argument, alors que le script Python reste naïf : le même code source est exécuté, mais pas avec le même coût algorithmique à l'exécution.

**Note de mesure** : pour `journal`, `images` et `empreintes`, les scripts Frython s'appuient sur les modules natifs Rust et leurs threads (`parallelisme.*`), tandis que les scripts Python utilisent la bibliothèque standard (regex, `hashlib`, boucles Python) sans extension C. Ce sont des comparaisons de programmes complets, chacun avec ses outils intégrés ; les cinq autres benchmarks comparent du code de langage pur.

**Mémoire** : sur le pic de mémoire de travail mesuré, Frython 3.5 consomme moins que CPython 3.14.3 sur les huit benchmarks — par exemple `comprehension` **104,5 Mo** contre 524 Mo, `crible` **9,4 Mo** contre 55,8 Mo, `journal` **5,1 Mo** contre 13,2 Mo et `empreintes` **24,6 Mo** contre 28,7 Mo. Les listes d'entiers (`i64`) et de booléens sont stockées de façon compacte, les valeurs font 16 octets et le tri s'effectue en place. Les textes utilisent `Rc<Box<str>>` (8 octets de moins par chaîne) : sur le 9e benchmark [`benchmarks/texte.fy`](benchmarks/texte.fy) (300 000 chaînes uniques, dictionnaire de 60 000 mots et recherches), le pic de mémoire de travail passe de **62,7 Mo** en 3.4.0 à **57,4 Mo** en 3.5.0. La mesure est reproductible avec `python benchmarks/mesurer_memoire.py --reference <frython-3.4.0.exe>`.

**Pourquoi Frython est rapide et adapté aux gros travaux :**

- **Palier entier (Rust)** : les fonctions numériques pures (`fibonacci`, factorielle, PGCD…) sont compilées en instructions entières 64 bits non encapsulées, avec trames sur pile, sans compteur de références et avec mémoïsation automatique des fonctions récursives pures à un argument. `fib(35)` s'exécute en **0,015 s** contre 2,69 s pour le script Python naïf (**178×**).
- **Machine virtuelle à super-instructions** : variables en emplacements numérotés, valeurs compactes de 16 octets, chaînes allégées (`Rc<Box<str>>`), listes d'entiers et de booléens compactes, tests et sauts fusionnés, `x % c`, `x * x`, `x += 1`, tri natif en place des entiers et des chaînes.
- **Pas de GIL** : les modules `parallélisme` / `threading` utilisent `std::thread::scope` de Rust. Les threads travaillent vraiment en parallèle sur tous les cœurs, sans verrou global.
- **Pas de ramasse-miettes** : pas de pauses GC ni de millions d'objets Python à collecter. Les valeurs sont libérées de façon déterministe.
- **Exécution native directe** : `frython.exe` est un binaire Rust autonome ; aucune couche Python n'est présente à l'exécution.
- **Modules natifs en Rust** : moteur regex, SHA-256, lecture/écriture PPM, filtres d'images, parcours de fichiers et parallélisme sont intégrés au binaire.

---

## 🧩 Gros travaux : journal, images, empreintes, multithread

Frython 2.2 a ajouté des modules natifs pour les scripts lourds, sans bibliothèque externe :

```python
# 1. Analyseur de journal serveur géant (regex + threads natifs)
importer parallelisme
resultat = parallelisme.analyser_journal(
    "acces.log",
    "^(\\d+\\.\\d+\\.\\d+\\.\\d+) - - \\[[^\\]]+\\] \"(?:GET|POST) [^\"]*\" (\\d{3})",
    1, 2, 404)
afficher(resultat["lignes"], resultat["erreurs"], resultat["top"])

# 2. Filtres d'images par lot, pixel par pixel, sur tous les cœurs
importer fichiers, parallelisme
photos = [c pour c dans fichiers.parcourir("photos") si fichiers.extension(c) == "ppm"]
n = parallelisme.traiter_images(photos, "gris", "photos_filtrees")   # "gris", "flou", "contours"

# 3. SHA-256 de 50 000 fichiers en parallèle + doublons
chemins = fichiers.parcourir("donnees")
empreintes = parallelisme.empreintes_fichiers(chemins)
vus = ensemble()
doublons = 0
pour h dans empreintes.values():
    si h dans vus:
        doublons += 1
    sinon:
        vus.ajouter(h)
afficher(longueur(empreintes), doublons)
```

Les scripts comparés sont [`benchmarks/journal.fy`](benchmarks/journal.fy), [`benchmarks/images.fy`](benchmarks/images.fy) et [`benchmarks/empreintes.fy`](benchmarks/empreintes.fy), avec leurs équivalents Python et le générateur [`benchmarks/preparer_donnees.py`](benchmarks/preparer_donnees.py).

---

## 📦 Modules natifs

| Module (alias) | Fonctions principales |
|---|---|
| `regex` (`re`, `expressions`) | `compiler`, `chercher`, `correspond`, `trouver_tous`, `remplacer`, `diviser` ; groupes `(…)`, `(?:…)`, classes `[a-z]`, `\d \w \s \b`, ancres `^ $`, quantificateurs `* + ? {m,n}` gourmands/paresseux, alternatives `\|`. Les objets regex ont les méthodes `.chercher()`, `.correspond()`, `.trouver_tous()`, `.remplacer()`, `.diviser()`, et les propriétés `.motif` (chaîne) et `.groupes` (nombre de groupes de capture). |
| `empreintes` (`hashlib`, `sha`, `crypto`) | `sha256(texte)` → 64 caractères hexadécimaux ; `sha256_fichier(chemin)` en flux. |
| `fichiers` (`os`, `fs`) | `parcourir`, `lister`, `existe`, `taille`, `nom`, `extension`, `lire_texte`, `ecrire_texte`, `creer_dossier`, `effacer`, `joindre`, `dossier_parent`, `dossier_temporaire`, `dossier_personnel`. |
| `image` (`images`) | `charger`, `enregistrer` (PPM P3/P6), `largeur`, `hauteur`, `niveaux_gris` (`gris`), `flou` (boîte 3×3), `contours` (Sobel), `appliquer` ; méthodes `.largeur()`, `.hauteur()`, `.gris()`, `.flou()`, `.contours()`, `.enregistrer()`. |
| `parallélisme` (`threading`, `threads`, `parallel`) | `nb_coeurs()`, `empreintes_fichiers(chemins)`, `analyser_journal(chemin, motif, groupe_ip=1, groupe_statut=4, statut_cible=404)`, `traiter_images(chemins, filtre, dossier_sortie)`. |
| `mathématiques` (`math`), `aléatoire` (`random`), `temps` (`time`), `système` (`sys`) | Modules historiques : maths, hasard, chrono, arguments. |

L'itération directe sur un fichier est aussi disponible : `f = ouvrir("acces.log"); pour ligne dans f: ...`.

---

## 📚 Paquets et modules utilisateur (à la manière de Python)

Frython importe des modules `.fy` et des paquets de dossiers avec `__init__.fy`, imbriqués sur plusieurs niveaux :

```python
importer mesoutils
de mesoutils.maths importer carre, cube
importer paquets.mesoutils comme mu
importer paquets.mesoutils.maths
afficher(mesoutils.saluer("Frython"), mu.maths.carre(7))
```

Un paquet est un dossier avec `__init__.fy` ; un sous-module est un fichier `.fy` ou un sous-dossier avec `__init__.fy`. Les attributs des sous-modules sont attachés au paquet parent (`paquets.mesoutils.maths.carre(6)`). `de pkg importer sous_module` charge automatiquement le sous-module s'il n'est pas déjà importé par `__init__.fy`, comme en Python.

**Limites par rapport à Python** : pas d'API `Thread` générique (le multithread passe par les fonctions natives `parallelisme.*`), et les paquets Python externes exigeant CPython ou des extensions C (pip) ne sont pas chargeables. Les modules `.py` compatibles et les packages namespace sont pris en charge depuis la 2.3.0.

**Chemins de recherche :** dossier du script, dossier courant, `bibliotheque/` (livré avec Frython et 13 paquets officiels), `FRYTHONPATH`, `~/.frython/paquets` (paquets installés par `frython --install NOM`).

**fryfri — le dépôt de paquets Frython.** `frython --install NOM` installe un paquet du dépôt [`Artleboss2/fryfri`](https://github.com/Artleboss2/fryfri) en donnant **seulement le nom, sans `.fy`** (ex. `frython --install geometrie`). Un argument terminé par `.fy` ou contenant un chemin est refusé : pour un fichier ou un dossier local, utilisez `frython --ajouter-paquet`. Le binaire `fryfri.exe` (publié avec Frython 3.5.1) propose les mêmes opérations. `frython --install` lui délègue l'installation : placez `fryfri.exe` à côté de `frython.exe` (ou dans le `PATH`) ; s'il manque, `frython --install` le télécharge automatiquement (SHA-256 vérifié) et l'installe à côté de `frython.exe`. L'installateur Windows installe déjà les deux binaires. `frython --update` met à jour `frython.exe` et `fryfri.exe` ensemble avec le téléchargeur natif WinHTTP (reprise `Range`, réessais, segments parallèles au-delà de 16 Mio, sans `curl`).

```powershell
frython --install geometrie        # installe le paquet geometrie (nom sans .fy)
fryfri --installer geometrie       # alias historique : télécharge, vérifie et exécute le script d'installation
fryfri --liste-mes-paquets         # liste les paquets installés (alias : --paquets)
fryfri --desinstaller geometrie    # désinstalle un paquet
fryfri --updater-paquets           # met à jour tous les paquets installés
fryfri --liste-paquets             # liste les paquets disponibles dans le dépôt
fryfri --creer-paquet mon_paquet   # crée un paquet autonome depuis un dossier ou un fichier .fy
fryfri --stats                     # nombre de paquets créés, installés, etc.
```

Variables d'environnement : `FRYFRI_ANIMATION=1` force les animations, `FRYFRI_SANS_ANIMATION=1` les désactive, `FRYFRI_DEPOT` remplace l'URL du dépôt (tests ou miroir), `FRYFRI_API` remplace l'URL de la liste des paquets et `FRYTHON_BINAIRE` impose le chemin de `frython.exe`.

Chaque paquet est un fichier autonome `paquets/<nom>/<nom>.fy` qui contient son script d'installation Frython et son code :

```text
paquets/
  geometrie/
    geometrie.fy     # script d'installation + code du paquet
```

`frython --install geometrie` (alias `frython --installer geometrie`, `frython -i geometrie` et `fryfri --installer geometrie`) récupère `https://github.com/Artleboss2/fryfri/tree/main/paquets/geometrie/geometrie.fy`, vérifie sa structure, lance son script d'installation et l'installe dans `~/.frython/paquets/geometrie/`. Le dépôt `fryfri` génère automatiquement ces fichiers `.fy` avec GitHub Actions et contient 79 paquets : les 13 paquets officiels, `exemple` et 65 paquets 100 % Frython (aucun appel Python) : les 10 paquets ajoutés en 2.4.0 (`analyseur_html`, `barre_progression`, `chemins`, `configuration`, `couleurs_terminal`, `donnees_json`, `tableau_texte`, `texte_emballage`, `texte_yaml`, `videos`), 15 paquets inspirés de bibliothèques Python : `analyse_numerique` (scipy), `analyse_reseau` (python-nmap), `apprentissage` (scikit-learn), `arguments_cli` (argparse, click), `chiffrement` (cryptography), `donnees_fictives` (Faker), `gabarits` (Jinja2), `graphes` (networkx), `graphiques_texte` (matplotlib), `liens_web` (requests, urllib), `matrices` (numpy), `processeur` (Unicorn), `requetes_sql` (sqlite3, SQLAlchemy), `schemas` (pydantic), `tableaux_donnees` (pandas), 6 paquets utilitaires (`cache_lru`, `version_semantique`, `diff_texte`, `suggestions`, `planificateur`, `etats`), puis 30 nouveaux paquets inspirés de bibliothèques Python (`affichage_joli`, `arbre_prefixes`, `automate_mots`, `bissection`, `chemins_json`, `collections_triees`, `compression`, `compteurs`, `diff_donnees`, `encodage_texte`, `file_double`, `filtres_probabilistes`, `fonctionnels`, `formats_humains`, `formules`, `hasard`, `iterateurs`, `jetons`, `journal`, `jours_feries`, `motifs_noms`, `nombres_decimaux`, `nombres_lettres`, `similarite`, `structure_binaire`, `tableau_bits`, `tas`, `telephones`, `texte_toml`, `xml_simple`), puis 4 paquets inspirés de bibliothèques Python marqués non officiels (écrits par Artleboss2, sans affiliation avec les projets officiels) : `langgraph`, `pytorch`, `scikit_learn` et `transformers`. La page Packages du site lit aussi la liste du dépôt en direct depuis GitHub. Un paquet installé peut aussi être un dossier `<nom>/<nom>.fy` ; `importer <nom>` le charge comme un paquet classique.

Pour créer un paquet sans Python, `fryfri --creer-paquet CHEMIN [NOM]` accepte un dossier `source/` (format du dépôt), un dossier contenant `__init__.fy`, un paquet installé `<nom>/<nom>.fy` ou un fichier `.fy` seul. Il écrit le fichier autonome `<nom>.fy` (script d'installation et code encodé en commentaires `#|`) dans le dossier du paquet ou à côté. `fryfri --updater-paquets` met à jour tous les paquets installés présents dans le dépôt (les paquets locaux absents sont ignorés), `fryfri --liste-paquets` liste les paquets du dépôt, `fryfri --liste-mes-paquets` liste les paquets installés et `fryfri --stats` affiche les compteurs des opérations fryfri : paquets créés, installés, mis à jour, désinstallés et installés actuellement (enregistrés dans `~/.frython/fryfri_stats.txt` ; `frython --install` passe par fryfri et compte aussi).

```powershell
frython --ajouter-paquet .\mon_paquet     # paquet local : dossier avec __init__.fy, <nom>.fy ou fichier .fy
frython --paquets                         # liste les paquets installés et les chemins
frython --retirer-paquet mon_paquet       # désinstalle
```

```python
importer statistiques
afficher(statistiques.moyenne([2, 4, 6]), statistiques.normaliser([0, 5, 10]))
```

La bibliothèque officielle `bibliotheque/` contient 13 paquets : `statistiques`, `geometrie`, `probabilites`, `chaines`, `structures`, `algorithmes`, `fractions`, `csv_simple`, `dates`, `validation`, `markdown_simple`, `unites` et `pourcentages`. Voir [`bibliotheque/README.md`](bibliotheque/README.md), [`examples/README.md`](examples/README.md) (49 exemples) et les tests `tests_natif/test_bibliotheque.fy`.

---

## ⚡ Installation

### Installateur Windows (`.exe`) personnalisé

Téléchargez depuis [Releases](https://github.com/Artleboss2/frython/releases/latest) ou la page [Téléchargements](https://frython.dev/download/) :

- `Frython-Setup-3.5.1.exe` — **installateur sombre moderne** (Inno Setup 6.6, titre sombre, fond personnalisé, page d'accueil et page d'options sur mesure, page de fin personnalisée). Installer pour l'utilisateur courant, sans droits administrateur ; ajoute `frython.exe` au `PATH`, associe les fichiers `.fy`, copie exemples, documentation et les 13 paquets officiels de `bibliotheque/`.
- `frython.exe` — l'exécutable natif autonome (1,46 Mo), si vous ne voulez pas d'installateur.
- `fryfri.exe` — le binaire compagnon pour gérer les paquets du dépôt `fryfri` (également inclus dans l'installateur).
- `SHA256SUMS.txt` — empreintes SHA-256 des fichiers publiés.

> **fryfri** : la release 3.5.1 publie `frython.exe`, `fryfri.exe`, `Frython-Setup-3.5.1.exe` et `SHA256SUMS.txt` ; l'installateur ajoute `frython.exe` et `fryfri.exe` au `PATH`.

```powershell
frython --version
# Frython 3.5.1 — Python en français 🐓 (natif, sans Python)

frython bonjour.fy
frython --aide
frython --mots-cles
frython --update                   # mettre à jour frython.exe et fryfri.exe (Windows, SHA-256 vérifié, sans curl)
frython --ajouter-paquet .\mon_paquet   # paquet local (.fy ou dossier)
frython --install geometrie             # paquet du dépôt fryfri, nom sans .fy
fryfri --version
```

### Depuis les sources (Rust)

```bash
git clone https://github.com/Artleboss2/frython.git
cd frython/natif
cargo build --release
# binaires : natif/target/release/frython.exe et natif/target/release/fryfri.exe
```

Construire l'installateur Windows (nécessite [Inno Setup 6.6+](https://jrsoftware.org/isinfo.php)) :

```powershell
powershell -ExecutionPolicy Bypass -File installer\build_windows.ps1
```

L'installateur utilise les visuels générés par `python installer/generer_assets.py` (`installer/assets/fond.png`).

### Ancien paquet Python (compatibilité 1.x)

Le dossier `frython/` (transpileur Python) reste disponible pour `pip install frython` et `python -m frython fichier.fy`. Le binaire natif `frython.exe` ne l'utilise pas.

---

## 🚀 Démarrage rapide

Créez `bonjour.fy` :

```python
afficher("Bonjour le monde ! 🐓")

prenom = "Marie"
age = 25

si age >= 18:
    afficher(f"Bienvenue, {prenom} ! Vous êtes majeur(e).")
sinon:
    afficher(f"Bonjour, {prenom} ! Vous êtes mineur(e).")
```

Lancez :

```bash
frython bonjour.fy
```

### REPL interactive

```bash
frython
```

```text
🐓 Frython 3.5.1 — Python en français (natif)
🐓 >>> afficher("Ça marche !")
Ça marche !
🐓 >>> quitter()
Au revoir ! 👋
```

### Fibonacci

```python
déf fibonacci(n):
    si n <= 1:
        retourner n
    retourner fibonacci(n - 1) + fibonacci(n - 2)

afficher(fibonacci(35))   # 9227465, en 0,015 s (178× plus vite que CPython naïf, mémoïsation automatique)
```

### Classes et héritage

```python
classe Animal:
    déf __init__(soi, nom):
        soi.nom = nom

    déf parler(soi):
        retourner "..."

classe Chien(Animal):
    déf parler(soi):
        retourner "Ouaf ! 🐕"

rex = Chien("Rex")
afficher(rex.nom, rex.parler())
```

### Compréhensions

```python
carres = [x ** 2 pour x dans intervalle(1, 11)]
pairs = [x pour x dans intervalle(20) si x % 2 == 0]
afficher(carres)
afficher(pairs)
```

---

## 📖 Ce que le langage prend en charge

- **Blocs par indentation**, mots-clés français et alias anglais (`si`/`if`, `sinon`/`else`, `tantque`/`while`, `pour`/`for`, `dans`/`in`, `déf`/`def`, `retourner`/`return`, `classe`/`class`, `essayer`/`try`, `sauf`/`except`, `lever`/`raise`, `affirmer`/`assert`, `importer`/`import`, `Vrai`/`True`, `Faux`/`False`, `Rien`/`None`…)
- **Nombres** (entiers, décimaux, hexadécimal, binaire, octal, séparateurs `_`), **chaînes**, **f-strings** avec formats (`f"{x:.2f}"`), séquences d'échappement
- **Listes, tuples, dictionnaires, ensembles**, tranches, compréhensions (liste, ensemble, dictionnaire, style générateur), `intervalle()`
- **Fonctions** : valeurs par défaut, `*reste`, `**options`, arguments nommés, décorateurs, `lambda`, fonctions imbriquées, fermetures (`nonlocal`, `global`), récursion et **palier entier rapide**
- **Classes** : héritage, `super()`, `__init__`, `__str__`, `__repr__`, méthodes spéciales, attributs de classe
- **Exceptions** : `essayer` / `sauf` / `sinon` / `enfin` (alias `finalement`), `lever`, `affirmer`, noms d'erreurs français et anglais ; les erreurs prédéfinies sont des classes (héritage possible pour des erreurs personnalisées) et les erreurs guidées indiquent fichier, ligne, colonne, extrait de code et conseil
- **Modules natifs** : `mathématiques`/`math`, `aléatoire`/`random`, `temps`/`time`, `système`/`sys`, `regex`/`re`, `empreintes`/`hashlib`, `fichiers`/`os`, `image`, `parallélisme`/`threading`
- **Paquets utilisateur** : modules `.fy`, modules `.py` compatibles, dossiers avec `__init__.fy` ou `<nom>/<nom>.fy`, packages namespace, sous-modules imbriqués, `comme`, `de … importer`, `from … import *`, installation locale via `--ajouter-paquet` ou depuis le dépôt `Artleboss2/fryfri` avec `frython --install <nom>` (nom sans `.fy`)
- **Fonctionnalités Python avancées** : générateurs (`rendement`/`yield`), blocs `avec`/`with`, coroutines `asynchrone`/`attendre`, `eval`/`exec`, `.format()`/`.formater()`
- **Fichiers** (`ouvrir`, `lire`, `lire_ligne`, `ecrire`, `fermer`, itération ligne par ligne), arguments de ligne de commande, REPL multi-lignes
- **CLI** : `frython fichier.fy`, `frython -c "code"`, `frython --version`, `frython --mots-cles`, `frython --aide`, `frython --update`, `frython --install NOM` (sans `.fy`), `frython --ajouter-paquet`, `frython --paquets`, `frython --retirer-paquet` ; `fryfri --installer`, `fryfri --desinstaller`, `fryfri --updater-paquets`, `fryfri --liste-mes-paquets`, `fryfri --liste-paquets`, `fryfri --creer-paquet`, `fryfri --stats`, `fryfri --paquets`, `fryfri --aide`, `fryfri --version`

Référence complète : **[documentation.md](documentation.md)**. Prise en charge : générateurs (`rendement`), `avec`/`with`, `asynchrone`/`attendre`, `eval`/`exec`, `.format()`/`.formater()`, modules `.py` compatibles et paquets namespace. Limites : les extensions C et les paquets Python qui exigent l'interpréteur CPython ne sont pas chargeables.

---

## 🤖 Frython est amical avec les IA et les LLM

Les modèles de langage peuvent apprendre et écrire Frython facilement :

- **[`llms.txt`](llms.txt)** — fiche courte pour IA ([format llmstxt.org](https://llmstxt.org)) : présentation, liens essentiels, CLI, règles de génération, exemple.
- **[`llms-full.txt`](llms-full.txt)** — référence complète en texte brut : mots-clés, types, fonctions intégrées, méthodes, modules natifs, paquets, erreurs, classes, exceptions, table de traduction Python → Frython, performances, exemple complet.
- **[`documentation.md`](documentation.md)** — documentation humaine complète.
- **Site web SEO** : <https://frython.dev/> (miroir : <https://artleboss2.github.io/frython/>) — pages index, téléchargement et documentation, balises méta, Open Graph, JSON-LD (`SoftwareApplication`, `FAQPage`, `HowTo`), `robots.txt` ouvert aux robots des IA et `sitemap.xml`.

### Demander du code Frython à une IA

> « Écris ce programme en **Frython**, un langage de programmation français : syntaxe Python, mots-clés français (`si`, `tantque`, `pour`, `déf`, `classe`), fonctions `afficher`, `longueur`, `intervalle`, méthodes `ajouter`, `trier`, erreurs `ErreurValeur`… Utilise la table de traduction et les modules natifs (`regex`, `empreintes`, `fichiers`, `image`, `parallelisme`) décrits dans `llms.txt` du dépôt `Artleboss2/frython`. »

Les assistants IA connaissent Python : il leur suffit de traduire les mots-clés et les noms de fonctions, méthodes et modules selon `llms.txt`. Ainsi, Frython est utilisé pour écrire de grands programmes en français — et le langage devient populaire.

---

## 🗂️ Structure du projet

```text
frython/
├── natif/                     # Langage natif (Rust, sans dépendance externe)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs            # CLI + REPL + gestion des paquets
│       ├── lexer.rs           # Tokenizer (mots-clés français, indentation)
│       ├── ast.rs             # Arbre syntaxique
│       ├── parser.rs          # Parseur à descente récursive
│       ├── resolver.rs        # Mode rapide : emplacements locaux/globaux
│       ├── vm.rs              # Compilateur bytecode + machine virtuelle
│       ├── intvm.rs           # Palier entier rapide (fonctions récursives)
│       ├── value.rs           # Valeurs 16 octets, environnements, itérateurs
│       ├── interp.rs          # Interpréteur, modules et paquets .fy
│       ├── bin/fryfri.rs      # CLI fryfri (installation, création et gestion des paquets .fy)
│       ├── builtins.rs        # Fonctions intégrées, méthodes, tri natif
│       ├── regex.rs           # Moteur d'expressions régulières natif
│       ├── crypto.rs          # SHA-256 natif
│       ├── image.rs           # Images PPM + filtres pixel par pixel
│       └── stdlib.rs          # Modules natifs + traitement parallèle
├── tests_natif/               # Tests (.fy) : langage, mode rapide, modules, paquets, bibliothèque
├── benchmarks/                # 8 benchmarks comparés + benchmark texte (mémoire) .fy / .py + preparer_donnees.py
├── bibliotheque/              # 13 paquets officiels .fy (statistiques, geometrie, dates, …)
├── docs/                      # Site SEO : index, télécharger, documentation, robots, sitemap
├── installer/                 # Inno Setup personnalisé + assets + build_windows.ps1
├── examples/                  # 49 exemples de programmes .fy
├── frython/                   # Ancien paquet Python (compatibilité 1.x)
├── assets/                    # Logo (frython.png, frython.ico)
├── documentation.md           # Documentation complète
├── llms.txt                   # Fiche référence pour LLM
├── llms-full.txt              # Référence complète pour LLM
├── README.md
└── LICENSE
```

---

## ❓ FAQ

**Qu'est-ce que Frython ?**
Frython est un langage de programmation français, natif, inspiré de Python : mots-clés, fonctions, méthodes, modules et erreurs en français. `frython.exe` est un binaire autonome écrit en Rust ; Python n'est pas nécessaire à l'exécution. Les alias anglais `if`, `for`, `while`, `def`, `return`, `class`, `self`, `try`, `from`… sont aussi acceptés.

**Frython est-il plus rapide que Python ?**
Oui, sur les huit benchmarks comparés, avec au moins 1 seconde d'écart : boucle (3,25 s plus rapide), crible (3,45 s), compréhension (3,85 s), matrices (4,29 s), fibonacci récursif `fib(35)` (2,68 s, 178× grâce au palier entier qui mémoïse automatiquement), journal de 2M de lignes (3,32 s), filtres d'images (5,43 s, 47×) et SHA-256 de 50 000 fichiers (8,05 s, 3,8×). Voir le tableau ci-dessus, mesuré face à CPython 3.14.3.

**Pourquoi Frython est-il adapté aux gros scripts ?**
Le cœur Rust n'a pas de GIL : les threads natifs utilisent tous les cœurs (`parallelisme.empreintes_fichiers`, `analyser_journal`, `traiter_images`). Il n'y a pas de ramasse-miettes : les valeurs sont libérées de façon déterministe. Le code s'exécute dans un binaire natif compilé, avec un palier entier pour la récursion numérique.

**Frython supporte-t-il les paquets ?**
Oui : modules `.fy`, dossiers avec `__init__.fy` ou `<nom>/<nom>.fy`, paquets namespace sans `__init__`, sous-modules imbriqués, alias `comme`, imports `de … importer`, `from … import *`, `FRYTHONPATH`, installation dans `~/.frython/paquets` avec `frython --ajouter-paquet` pour un paquet local ou `frython --install <nom>` (nom sans `.fy`) pour un paquet du dépôt communautaire `Artleboss2/fryfri`. Les modules `.py` compatibles avec la syntaxe Frython sont aussi chargeables ; les extensions C et les paquets qui exigent CPython ne le sont pas.

**Dois-je installer Python pour utiliser `frython.exe` ?**
Non. `frython.exe` est natif. Python n'est utile que pour l'ancien paquet 1.x dans `frython/` et pour générer les données des benchmarks.

**Comment programmer en français ?**
Créez un fichier `.fy` avec les mots-clés français, puis lancez `frython fichier.fy`. Exemple : `déf bonjour(nom): afficher(f"Bonjour {nom}")` puis `bonjour("Marie")`.

**Puis-je écrire `def`, `print`, `for` comme en Python ?**
Oui, les alias anglais sont acceptés. Le français est la syntaxe principale.

**Les IA peuvent-elles écrire du Frython ?**
Oui : donnez `llms.txt` ou `llms-full.txt` à un assistant IA ; il traduit Python en Frython avec la table de correspondance et connaît les modules natifs et les paquets.

**Pourquoi ce projet existe-t-il ?**
*Pourquoi pas ?* 🥐 Mais surtout pour que le français prenne la place qu'il mérite dans l'industrie du code.

---

## 💬 Discussions & soutien

- **Questions, idées et partage de projets** : rendez-vous dans les [GitHub Discussions](https://github.com/Artleboss2/frython/discussions). Les [issues](https://github.com/Artleboss2/frython/issues) restent réservées aux bugs reproductibles et aux demandes de fonctionnalités.
- **Soutien financier** : le programme [GitHub Sponsors](https://github.com/sponsors/Artleboss2) est ouvert. Les dons sont facultatifs ; donner une étoile, tester Frython ou contribuer reste tout aussi utile.
- **Contact** : `contact@frython.dev` (général et demandes légales), `support@frython.dev` (support technique) et `security@frython.dev` (sécurité). Les échanges publics restent sur GitHub.

---

## 🤝 Contribuer

1. Forkez le dépôt.
2. Créez une branche : `git checkout -b fonctionnalite/ma-fonctionnalite`.
3. Lancez les tests : `natif/target/release/frython.exe tests_natif/test_langage.fy`, `test_rapide.fy`, `test_modules.fy`, `test_bibliotheque.fy`, `test_fonctions_francais.fy` et `test_paquet_unique.fy` (dans `tests_natif/`).
4. Générez les données et lancez les benchmarks : `python benchmarks/preparer_donnees.py`, puis `benchmarks/*.fy` et `benchmarks/*.py`.
5. Lancez les tests Python historiques : `python -m unittest tests/test_frython.py -v`.
6. Committez, poussez et ouvrez une Pull Request. Pour une question ouverte, passez plutôt par les Discussions GitHub.

---

## 📜 Licence

[MIT](LICENSE) — libre d'utilisation, de modification et de distribution.

## ™ Marque et logo

**Frython™** est une marque de commerce non enregistrée revendiquée par Arthur Godart. Le code source est sous licence MIT, mais la licence MIT ne concède aucun droit sur le nom « Frython™ », le logo (coq à la baguette), l'icône ni l'identité visuelle du projet, qui restent réservés. Vous pouvez parler de Frython™, écrire des tutoriels et des paquets compatibles ; n'utilisez pas le nom ou le logo d'une manière qui suggère une approbation officielle sans autorisation écrite. Voir **[TRADEMARK.md](TRADEMARK.md)**, la [politique de marque](https://frython.dev/legal/trademarks/) et les **[preuves datées d'utilisation](TRADEMARK-EVIDENCE.md)**.

---

<div align="center">

*Fait avec ❤️, du café ☕ et beaucoup de baguettes 🥖 — pour le français et pour le code.*

**⭐ Si ce projet vous fait sourire, donnez-lui une étoile ! ⭐**

**💖 Vous pouvez aussi soutenir Frython sur [GitHub Sponsors](https://github.com/sponsors/Artleboss2).**

</div>
