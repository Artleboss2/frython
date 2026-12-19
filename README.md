<div align="center">

<img src="assets/frython.png" alt="Logo Frython : coq français et code — langage de programmation français" width="170">

# 🐓 Frython 2.1 — le langage de programmation 100 % français

### *Python en français, natif, sans Python à l'exécution — et plus rapide que CPython sur les scripts courants*

[![Rust](https://img.shields.io/badge/Rust-natif-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Version](https://img.shields.io/badge/Version-2.1.1-blue?style=for-the-badge)](https://github.com/Artleboss2/frython/releases)
[![Licence MIT](https://img.shields.io/badge/Licence-MIT-green?style=for-the-badge)](LICENSE)
[![Tests](https://img.shields.io/badge/Tests-✅%20Passés-brightgreen?style=for-the-badge)](tests_natif/)
[![Docs](https://img.shields.io/badge/Documentation-📚-yellow?style=for-the-badge)](documentation.md)
[![LLM](https://img.shields.io/badge/IA%20%2F%20LLM-llms.txt-purple?style=for-the-badge)](llms.txt)
[![Site](https://img.shields.io/badge/Site-Web-blue?style=for-the-badge&logo=githubpages&logoColor=white)](https://artleboss2.github.io/frython/)

**Langage de programmation français · Python en français · programmer en français · code en français · alternative française à Python**

</div>

---

## 🥐 Qu'est-ce que Frython ?

**Frython** est un vrai langage de programmation **entièrement en français**. Il ressemble à Python, mais tout est traduit : les mots-clés (`si`, `sinon`, `tantque`, `pour`, `déf`, `classe`), les fonctions intégrées (`afficher`, `longueur`, `intervalle`, `trier`), les méthodes (`ajouter`, `trier`, `majuscule`), les modules (`mathematiques`, `aleatoire`, `temps`, `systeme`) et les messages d'erreur (`ErreurValeur`, `ErreurType`, `ErreurNom`…).

Ce n'est **pas** un paquet Python : `frython.exe` est un **exécutable natif autonome écrit en Rust**. Il lit les fichiers `.fy`, les compile en octets et les exécute dans sa propre machine virtuelle. **Python n'est pas nécessaire à l'exécution.** Les alias anglais (`def`, `print`, `range`, `for`, `in`…) restent acceptés.

> *« Pourquoi programmer en anglais quand on peut le faire en français avec 3 fois plus de mots ? » — Victor Hugo, probablement*

---

## 🇫🇷 La mission française : rendre au français sa place dans le code

Pendant trop longtemps, les francophones ont été **oubliés dans l'industrie de la programmation**. Les langages dominants, les mots-clés, la documentation et les outils parlent presque tous anglais. Des millions de personnes apprennent à coder dans une langue qui n'est pas la leur, et la création logicielle française reste invisible derrière des noms et des syntaxes anglophones.

**Frython veut changer cela.** Un langage complet, natif, rapide et fier de sa langue donne aux francophones un outil pour créer, enseigner et partager leurs projets en français. Avec Frython et les projets français qui l'accompagnent, le français peut prendre sa place — puis **dominer l'industrie du code**. Le français n'est pas une langue du passé : c'est une langue d'avenir, d'algorithmes, de recherche et de logiciels. Chaque programme en français, chaque bibliothèque, chaque article, chaque dépôt francophone rend cet avenir plus proche.

> *« Les Français ne sont pas oubliés dans le code : ils arrivent. »*

**English summary:** French speakers have been forgotten in the coding industry. Frython gives them a real, native, fast programming language in French. With Frython and French projects, French can take its place in software — and lead it.

---

## ⚡ Performances : Python contre Frython (deux scripts comparés)

Mêmes calculs, même machine, même algorithme. Voici les deux scripts du benchmark **`boucle`** :

<table>
<tr><th>🐍 Python (<code>benchmarks/boucle.py</code>)</th><th>🐓 Frython (<code>benchmarks/boucle.fy</code>)</th></tr>
<tr>
<td>

```python
total = 0
i = 0
while i < 10000000:
    total += (i * i) % 97
    i += 1
print(total)
```

</td>
<td>

```python
total = 0
i = 0
tantque i < 10000000:
    total += (i * i) % 97
    i += 1
afficher(total)
```

</td>
</tr>
</table>

Résultats mesurés (Windows, **CPython 3.14.3**, meilleur temps sur 3 exécutions, scripts dans [`benchmarks/`](benchmarks/)) :

| Script comparé | 🐓 Frython 2.1 | 🐍 CPython 3.14 | Écart |
|---|---|---|---|
| **`boucle`** — 10 000 000 d'itérations | **1,11 s** | 3,42 s | **2,31 s plus rapide** (3,1×) |
| **`crible`** — crible d'Ératosthène, n = 6 000 000 | **1,78 s** | 3,57 s | **1,79 s plus rapide** (2,0×) |
| **`comprehension`** — 36M d'itérations + tri de 1,2M | **2,85 s** | 4,09 s | **1,24 s plus rapide** (1,4×) |
| **`matrices`** — multiplication 260×260 | **2,54 s** | 4,74 s | **2,20 s plus rapide** (1,9×) |
| *`fibonacci` — récursif naïf `fib(30)` (micro-benchmark)* | *0,33 s* | *0,35 s* | *parité* |

✅ **Chaque script courant comparé est plus rapide d'au moins 1 seconde.** La récursion profonde (fibonacci naïf) est à parité avec CPython 3.14 ; ce n'est pas un script courant et il n'entre pas dans le tableau des scripts comparés. Les temps varient selon la charge de la machine : relancez `benchmarks/*.fy` et `benchmarks/*.py` pour vérifier.

**Pourquoi Frython est rapide :** variables en emplacements numérotés, valeurs compactes de 16 octets, trames d'appel sur la pile sans allocation, bytecode à super-instructions (test + saut fusionnés, `x % c`, `x * x`, `x += 1`…), boucles `pour` et compréhensions en ligne, tri natif des entiers et des chaînes en Rust.

---

## ⚡ Installation

### Installateur Windows (`.exe`)

Téléchargez depuis [Releases](https://github.com/Artleboss2/frython/releases/latest) :

- `Frython-Setup-2.1.1.exe` — installe Frython pour l'utilisateur courant, ajoute `frython.exe` au `PATH` et ouvre les fichiers `.fy` avec Frython. **Python n'est pas nécessaire.**
- `frython.exe` — l'exécutable natif autonome, si vous ne voulez pas d'installateur.

```powershell
frython --version
# Frython 2.1.1 — Python en français 🐓 (natif, sans Python)

frython bonjour.fy
frython --aide
frython --mots-cles
```

### Depuis les sources (Rust)

```bash
git clone https://github.com/Artleboss2/frython.git
cd frython/natif
cargo build --release
# binaire : natif/target/release/frython.exe
```

Construire l'installateur Windows (nécessite [Inno Setup 6](https://jrsoftware.org/isinfo.php)) :

```powershell
powershell -ExecutionPolicy Bypass -File installer\build_windows.ps1
```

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
🐓 Frython 2.1.1 — Python en français (natif)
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

pour i dans intervalle(10):
    afficher(f"F({i}) = {fibonacci(i)}")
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
- **Fonctions** : valeurs par défaut, `*reste`, `**options`, arguments nommés, décorateurs, `lambda`, fonctions imbriquées, fermetures (`nonlocal`, `global`), récursion
- **Classes** : héritage, `super()`, `__init__`, `__str__`, `__repr__`, méthodes spéciales, attributs de classe
- **Exceptions** : `essayer` / `sauf` / `sinon` / `enfin` (alias `finalement`), `lever`, `affirmer`, noms d'erreurs français et anglais
- **Modules intégrés** : `mathematiques`/`math`, `aleatoire`/`random`, `temps`/`time`, `systeme`/`sys`
- **Fichiers** (`ouvrir`, `lire`, `ecrire`, `fermer`), arguments de ligne de commande, REPL multi-lignes
- **CLI** : `frython fichier.fy`, `frython -c "code"`, `frython --version`, `frython --mots-cles`, `frython --aide`

Référence complète : **[documentation.md](documentation.md)**. Non pris en charge : `rendement` (yield), générateurs paresseux, `eval`/`exec`, `avec` comme mot-clé, import de paquets Python externes.

---

## 🤖 Frython est amical avec les IA et les LLM

Les modèles de langage peuvent apprendre et écrire Frython facilement :

- **[`llms.txt`](llms.txt)** — fiche courte pour IA ([format llmstxt.org](https://llmstxt.org)) : présentation, liens essentiels, CLI, règles de génération, exemple.
- **[`llms-full.txt`](llms-full.txt)** — référence complète en texte brut : mots-clés, types, fonctions intégrées, méthodes, modules, erreurs, classes, exceptions, table de traduction Python → Frython, performances, exemple complet.
- **[`documentation.md`](documentation.md)** — documentation humaine complète.
- **Site web SEO** : <https://artleboss2.github.io/frython/> — balises méta, Open Graph, JSON-LD (`SoftwareApplication`, `FAQPage`), `robots.txt`, `sitemap.xml`.

### Demander du code Frython à une IA

> « Écris ce programme en **Frython**, un langage de programmation français : syntaxe Python, mots-clés français (`si`, `tantque`, `pour`, `déf`, `classe`), fonctions `afficher`, `longueur`, `intervalle`, méthodes `ajouter`, `trier`, erreurs `ErreurValeur`… Utilise la table de traduction de `llms.txt` du dépôt `Artleboss2/frython`. »

Les assistants IA connaissent Python : il leur suffit de traduire les mots-clés et les noms de fonctions, méthodes et modules selon `llms.txt`. Ainsi, Frython est utilisé pour écrire de grands programmes en français — et le langage devient populaire.

---

## 🗂️ Structure du projet

```text
frython/
├── natif/                     # Langage natif (Rust, sans dépendance externe)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs            # CLI + REPL
│       ├── lexer.rs           # Tokenizer (mots-clés français, indentation)
│       ├── ast.rs             # Arbre syntaxique
│       ├── parser.rs          # Parseur à descente récursive
│       ├── resolver.rs        # Mode rapide : emplacements locaux/globaux
│       ├── vm.rs              # Compilateur bytecode + machine virtuelle
│       ├── value.rs           # Valeurs 16 octets, environnements, itérateurs
│       ├── interp.rs          # Interpréteur (mode arbre / environnement)
│       └── builtins.rs        # Fonctions intégrées, méthodes, modules, tri natif
├── tests_natif/               # Tests du langage (.fy) : test_langage.fy, test_rapide.fy
├── benchmarks/                # Benchmarks comparés .fy / .py
├── docs/                      # Site SEO (index.html, robots.txt, sitemap.xml, logo)
├── installer/                 # Script Inno Setup + build_windows.ps1 (cargo natif)
├── examples/                  # Exemples de programmes .fy
├── frython/                   # Ancien paquet Python (compatibilité 1.x)
├── assets/                    # Logo (frython.png, frython.ico) et README traduits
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
Oui sur les scripts courants : boucle (2,31 s plus rapide), crible (1,79 s plus rapide), compréhension (1,24 s plus rapide) et matrices (2,20 s plus rapide) — chaque comparaison est plus rapide d'au moins 1 seconde face à CPython 3.14.3. Le fibonacci récursif naïf est à parité et n'est pas un script courant.

**Dois-je installer Python pour utiliser `frython.exe` ?**
Non. `frython.exe` est natif. Python n'est utile que pour l'ancien paquet 1.x dans `frython/`.

**Comment programmer en français ?**
Créez un fichier `.fy` avec les mots-clés français, puis lancez `frython fichier.fy`. Exemple : `déf bonjour(nom): afficher(f"Bonjour {nom}")` puis `bonjour("Marie")`.

**Puis-je écrire `def`, `print`, `for` comme en Python ?**
Oui, les alias anglais sont acceptés. Le français est la syntaxe principale.

**Les IA peuvent-elles écrire du Frython ?**
Oui : donnez `llms.txt` ou `llms-full.txt` à un assistant IA ; il traduit Python en Frython avec la table de correspondance.

**Pourquoi ce projet existe-t-il ?**
*Pourquoi pas ?* 🥐 Mais surtout pour que le français prenne la place qu'il mérite dans l'industrie du code.

---

## 🤝 Contribuer

1. Forkez le dépôt.
2. Créez une branche : `git checkout -b fonctionnalite/ma-fonctionnalite`.
3. Lancez les tests : `natif/target/release/frython.exe tests_natif/test_langage.fy` et `natif/target/release/frython.exe tests_natif/test_rapide.fy`.
4. Lancez les tests Python historiques : `python -m unittest tests/test_frython.py -v`.
5. Committez, poussez et ouvrez une Pull Request.

---

## 📜 Licence

[MIT](LICENSE) — libre d'utilisation, de modification et de distribution.

---

<div align="center">

*Fait avec ❤️, du café ☕ et beaucoup de baguettes 🥖 — pour le français et pour le code.*

**⭐ Si ce projet vous fait sourire, donnez-lui une étoile ! ⭐**

</div>
