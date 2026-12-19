# 📚 Documentation Frython 2.1.1

> Le langage de programmation **100 % français**, natif et rapide.
> Mots-clés, fonctions intégrées, méthodes, modules et erreurs en français.
> Binaire autonome écrit en Rust — **Python n'est pas nécessaire à l'exécution**.

📄 Version courte pour IA : [`llms.txt`](llms.txt) · 📘 Version complète pour IA : [`llms-full.txt`](llms-full.txt) · 🌐 Site : <https://artleboss2.github.io/frython/> · ⬇️ Téléchargements : <https://github.com/Artleboss2/frython/releases/latest>

---

## Sommaire

1. [Découvrir Frython](#1-découvrir-frython)
2. [Installation](#2-installation)
3. [Utilisation en ligne de commande](#3-utilisation-en-ligne-de-commande)
4. [Démarrage rapide](#4-démarrage-rapide)
5. [Le langage](#5-le-langage)
6. [Mots-clés](#6-mots-clés)
7. [Fonctions intégrées](#7-fonctions-intégrées)
8. [Méthodes des types natifs](#8-méthodes-des-types-natifs)
9. [Modules](#9-modules)
10. [Erreurs et exceptions](#10-erreurs-et-exceptions)
11. [Compréhensions et syntaxes particulières](#11-compréhensions-et-syntaxes-particulières)
12. [Performances](#12-performances)
13. [Architecture interne](#13-architecture-interne)
14. [Frython et les IA / LLM](#14-frython-et-les-ia--llm)
15. [Tests et benchmarks](#15-tests-et-benchmarks)
16. [FAQ](#16-faq)
17. [Contribuer et licence](#17-contribuer-et-licence)

---

## 1. Découvrir Frython

**Frython** est un vrai langage de programmation, écrit en Rust (`natif/`, sans dépendance externe). Sa syntaxe est celle de Python, mais tout est en français : mots-clés (`si`, `tantque`, `pour`, `déf`, `classe`…), fonctions intégrées (`afficher`, `longueur`, `intervalle`…), méthodes (`ajouter`, `trier`, `majuscule`…), modules (`mathematiques`, `aleatoire`, `temps`, `systeme`) et messages d'erreur (`ErreurValeur`, `ErreurType`, `ErreurNom`…).

Le binaire `frython.exe` lit un fichier `.fy`, l'analyse, le compile en octets (bytecode) et l'exécute dans sa machine virtuelle. **Python n'est pas utilisé.** Les alias anglais (`def`, `print`, `range`, `for`, `import`…) restent acceptés pour la compatibilité.

```python
déf bonjour(nom):
    afficher(f"Bonjour {nom} ! 🐓")

bonjour("le monde")

pour i dans intervalle(5):
    si i % 2 == 0:
        afficher(f"{i} est pair")
```

### Pourquoi Frython ?

- 🇫🇷 **Le français dans le code** : les francophones ont été oubliés dans l'industrie du logiciel. Frython leur donne un langage moderne, complet et natif, pour apprendre, enseigner et construire de grands projets en français.
- ⚡ **Rapide** : le mode rapide (bytecode + emplacements numérotés) bat CPython 3.14 sur les boucles, les cribles, les compréhensions et les matrices, avec au moins 1 seconde d'écart sur chaque script de comparaison du README.
- 📦 **Autonome** : un seul fichier `frython.exe` (moins d'1 Mo), installateur Windows, aucune dépendance.
- 🤖 **Amical avec les IA** : `llms.txt` et `llms-full.txt` permettent aux modèles de langage d'apprendre et de générer du code Frython correct.
- 🎓 **Lisible** : la syntaxe par indentation et les mots-clés français en font un excellent langage d'apprentissage.

---

## 2. Installation

### Installateur Windows (recommandé)

Téléchargez depuis [Releases](https://github.com/Artleboss2/frython/releases/latest) :

- `Frython-Setup-2.1.1.exe` — installe Frython pour l'utilisateur courant, ajoute `frython.exe` au `PATH` et associe les fichiers `.fy` à Frython. **Python n'est pas nécessaire.**
- `frython.exe` — l'exécutable autonome, si vous ne voulez pas d'installateur.

```powershell
frython --version
# Frython 2.1.1 — Python en français 🐓 (natif, sans Python)
frython bonjour.fy
```

### Depuis les sources (Rust)

Prérequis : [Rust](https://rustup.rs) stable avec les outils de compilation Visual Studio (Build Tools C++).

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

Résultat : `installer\build\dist\frython.exe` et `installer\output\Frython-Setup-2.1.1.exe`.

### Ancien paquet Python (compatibilité 1.x)

Le dossier `frython/` (Python) reste présent pour l'ancien paquet `pip install frython` (transpileur vers Python, `python -m frython fichier.fy`). Le binaire natif `frython.exe` ne l'utilise pas.

---

## 3. Utilisation en ligne de commande

```bash
frython fichier.fy               # exécuter un programme
frython -c "afficher('Salut')"   # exécuter du code directement
frython                          # REPL interactive (blocs multi-lignes acceptés)
frython --version                # version
frython --mots-cles              # lister tous les mots-clés
frython --aide                   # aide
```

Dans la REPL : `quitter()` ou `sortir()` pour quitter. Les blocs (`déf`, `si`, `pour`…) continuent tant que l'indentation ou les parenthèses ne sont pas fermées.

---

## 4. Démarrage rapide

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

Puis :

```bash
frython bonjour.fy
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

## 5. Le langage

### Blocs et indentation

Les blocs sont délimités par `:` puis une indentation (4 espaces recommandés), comme en Python. Les commentaires commencent par `#`.

### Littéraux

| Type | Exemples | Nom du type |
|---|---|---|
| Entier | `42`, `-7`, `1_000_000`, `0xFF`, `0b1010`, `0o17` | `entier` |
| Décimal | `3.14`, `1e-3` | `decimal` |
| Chaîne | `"texte"`, `'texte'`, `"""multi-ligne"""`, `r"brut"` | `chaine` |
| Chaîne formatée | `f"Bonjour {nom}, {x:.2f}"` | `chaine` |
| Booléen | `Vrai`, `Faux` | `booleen` |
| Rien | `Rien` | — |
| Liste | `[1, 2, 3]` | `liste` |
| Tuple | `(1, 2, 3)` | `tuple` |
| Dictionnaire | `{"a": 1, "b": 2}` | `dictionnaire` |
| Ensemble | `{1, 2, 3}` | `ensemble` |
| Intervalle | `intervalle(5)`, `intervalle(1, 10)`, `intervalle(0, 10, 2)` | `intervalle` |

Les chaînes acceptent les séquences d'échappement (`\n`, `\t`, `\\`, `\"`, `\u00e9`…) et les f-strings acceptent les formats (`{x:.2f}`, `{n:d}`, `{x:>10}`, `{x:x}`…).

### Opérateurs

- Arithmétiques : `+`, `-`, `*`, `/`, `//`, `%`, `**`
- Comparaison : `==`, `!=`, `<`, `<=`, `>`, `>=`, `dans` (`in`), `non dans` (`not in`)
- Logiques : `et` (`and`), `ou` (`or`), `non` (`not`) — court-circuit et retournent un opérande comme Python
- Binaires : `&`, `|`, `^`, `~`, `<<`, `>>`
- Affectation augmentée : `+=`, `-=`, `*=`, `/=`, `//=`, `%=`, `**=`, `&=`, `|=`, `^=`, `<<=`, `>>=`
- Ternaire : `a si condition sinon b`
- Indexation et tranches : `l[0]`, `l[-1]`, `l[1:5]`, `l[::-1]`

### Conditions et boucles

```python
si x > 0:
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
```

### Fonctions

```python
déf saluer(nom, salutation="Bonjour", *autres, **options):
    retourner f"{salutation}, {nom}"

déf decorateur(f):
    déf enveloppe(*args, **kwargs):
        afficher("avant")
        retourner f(*args, **kwargs)
    retourner enveloppe

@decorateur
déf calcul(x):
    retourner x * 2

double = lambda x: x * 2
```

Les fermetures (`nonlocal`, `global`), fonctions imbriquées et récursives sont prises en charge. `rendement` (yield) et les fonctions génératrices ne sont pas pris en charge ; la syntaxe `(x pour x dans ...)` est acceptée et évaluée comme une compréhension.

### Classes

```python
classe Point:
    déf __init__(soi, x, y):
        soi.x = x
        soi.y = y

    déf norme(soi):
        retourner (soi.x ** 2 + soi.y ** 2) ** 0.5

    déf __str__(soi):
        retourner f"Point({soi.x}, {soi.y})"
```

Héritage multiple, `super()`, attributs de classe, méthodes, décorateurs et méthodes spéciales (`__init__`, `__str__`, `__repr__`, `__len__`, `__getitem__`, `__setitem__`, `__contains__`, `__iter__`, `__next__`, `__call__`, `__eq__`, `__lt__`…) sont pris en charge.

### Exceptions

```python
essayer:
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
affirmer x > 0, "x doit être positif"
```

### Fichiers

```python
f = ouvrir("notes.txt", "w")
f.ecrire("Bonjour\n")
f.fermer()

f = ouvrir("notes.txt", "r")
contenu = f.lire()
f.fermer()
afficher(contenu)
```

---

## 6. Mots-clés

| Frython | Python | Rôle |
|---|---|---|
| `si` | `if` | condition |
| `sinonsi` | `elif` | sinon si |
| `sinon` | `else` | sinon |
| `tantque` | `while` | boucle tant que |
| `pour` | `for` | boucle pour |
| `dans` | `in` | dans / appartenance |
| `casser` | `break` | sortir de la boucle |
| `continuer` | `continue` | itération suivante |
| `passer` | `pass` | ne rien faire |
| `déf` | `def` | définir une fonction |
| `retourner` | `return` | retourner une valeur |
| `classe` | `class` | définir une classe |
| `soi` | `self` | instance courante |
| `lambda` | `lambda` | fonction anonyme |
| `essayer` | `try` | essayer |
| `sauf` | `except` | attraper une erreur |
| `enfin` (alias `finalement`) | `finally` | toujours exécuté |
| `lever` | `raise` | lever une erreur |
| `affirmer` | `assert` | assertion |
| `importer` | `import` | importer un module |
| `de` (alias `depuis`) | `from` | depuis un module |
| `comme` | `as` | alias |
| `global`, `nonlocal` | idem | portée des variables |
| `et`, `ou`, `non` | `and`, `or`, `not` | opérateurs logiques |
| `Vrai`, `Faux`, `Rien` | `True`, `False`, `None` | valeurs spéciales |

**Alias anglais acceptés** : `if`, `elif`, `else`, `while`, `for`, `in`, `break`, `continue`, `pass`, `def`, `return`, `class`, `self`, `True`, `False`, `None`, `and`, `or`, `not`, `is`, `import`, `from`, `as`, `try`, `except`, `finally`, `raise`, `assert`, `del`. Les mots `avec`/`with`, `rendement`/`yield`, `asynchrone`/`async` et `attendre`/`await` sont reconnus par le lexeur mais rejetés (non pris en charge).

---

## 7. Fonctions intégrées

| Frython | Alias anglais | Rôle |
|---|---|---|
| `afficher` | `print` | afficher des valeurs (`sep=`, `fin=`) |
| `saisir` | `input` | lire une ligne au clavier |
| `longueur` | `len` | longueur |
| `intervalle` | `range` | plage de nombres |
| `liste`, `tuple`, `dictionnaire`, `ensemble` | `list`, `tuple`, `dict`, `set` | construire des collections |
| `chaine`, `entier`, `decimal`, `booleen` | `str`, `int`, `float`, `bool` | conversions |
| `type` | — | nom du type |
| `enumerer`, `zipper` | `enumerate`, `zip` | itérateurs combinés |
| `mapper`, `filtrer` | `map`, `filter` | transformation / filtrage |
| `trier`, `inverser` | `sorted`, `reversed` | tri / inversion |
| `somme`, `maximum`, `minimum` | `sum`, `max`, `min` | agrégats |
| `absolu`, `arrondir`, `puissance` | `abs`, `round`, `pow` | maths simples |
| `tous` | `all` | vrai si tous les éléments sont vrais |
| `certains` (`any`) | `any` | vrai si au moins un élément est vrai |
| `aucun` | — | vrai si **aucun** élément n'est vrai (négation de `certains`) |
| `suivant`, `iter`, `iterer` | `next`, `iter` | itérateurs |
| `ouvrir`, `aide`, `sortir`, `quitter` | `open`, `help`, `exit` | fichiers et système |
| `divmod`, `caractere`, `ordinal` | `divmod`, `chr`, `ord` | divers |
| `repr`, `puissance` | `repr`, `pow` | représentation, puissance |
| `super`, `estinstance` | `super`, `isinstance` | `estinstance(x, Classe)` ou `estinstance(x, type(x))` |

`trier(liste, inverse=Vrai, key=...)` accepte le mot-clé `inverse` (alias `reverse`).

---

## 8. Méthodes des types natifs

**Listes** : `ajouter` (`append`), `etendre` (`extend`, alias `ajouter_tout`), `inserer` (`insert`), `retirer` (`remove`), `extraire` (`pop`), `vider` (`clear`), `trier` (`sort`), `inverser` (`reverse`), `indice` (`index`), `compter` (`count`), `copier` (`copy`).

**Chaînes** : `majuscule` (`upper`), `minuscule` (`lower`), `capitaliser` (`capitalize`), `titrer` (`title`, alias `titre`), `remplacer` (`replace`), `diviser` (`split`, alias `decouper`), `joindre` (`join`), `supprimer_espaces` (`strip`, alias `nettoyer`), `commencer_par` (`startswith`, alias `commence_par`), `finir_par` (`endswith`, alias `finit_par`), `trouver` (`find`), `compter` (`count`), `indice` (`index`), `est_alpha` (`isalpha`), `est_digit` (`isdigit`), `est_alphanum` (`isalnum`), `est_espace` (`isspace`), `est_majuscule` (`isupper`), `est_minuscule` (`islower`), `est_numerique` (`isnumeric`), `centrer` (`center`), `aligner_gauche` (`ljust`, alias `justifier_a_gauche`), `aligner_droite` (`rjust`, alias `justifier_a_droite`), `encoder` (`encode`). Il n'y a pas de méthode `formater`/`format` : utilisez les f-strings.

**Dictionnaires** : `obtenir` (`get`), `cles` (`keys`), `valeurs` (`values`), `elements` (`items`), `mettre_a_jour` (`update`), `extraire` (`pop`, alias `retirer`), `vider` (`clear`), `copier` (`copy`), `definir_defaut` (`setdefault`, alias `defini`).

**Ensembles** : `ajouter` (`add`), `retirer` (`remove`), `union`, `intersection`, `difference`, `vider` (`clear`), `copier` (`copy`).

**Fichiers** : `lire` (`read`), `lire_ligne` (`readline`), `ecrire` (`write`), `fermer` (`close`). Modes de `ouvrir` : `"r"` (lecture), `"w"` (écriture), `"a"` (ajout). Il n'y a ni bloc `avec`/`with`, ni méthodes `lire_lignes`/`ecrire_lignes` : écrivez `f = ouvrir(...)`, puis `f.fermer()`.

---

## 9. Modules

| Frython | Alias anglais | Contenu principal |
|---|---|---|
| `mathematiques` (ou `mathématiques`) | `math` | constantes `pi`, `e`, `tau`, `inf`, `nan` ; fonctions `racine_carree` (alias `racine`, `sqrt`), `cos`/`cosinus`, `sin`/`sinus`, `tan`/`tangente`, `acos`/`arc_cosinus`, `asin`/`arc_sinus`, `atan`/`arc_tangente`, `atan2`, `log`/`logarithme` (base optionnelle), `log10`, `exp`/`exponentielle`, `plancher` (`floor`), `plafond` (`ceil`), `puissance` (`pow`), `hypot`, `fabs` (`valeur_absolue`, `absolu`) |
| `aleatoire` (ou `aléatoire`) | `random` | `graine` (`seed`), `entier` (`randint`), `choisir` (`choice`, alias `choix`), `melanger` (`shuffle`), `aleatoire` (`random`), `uniforme` (`uniform`) |
| `temps` | `time` | `temps` (`time`), `dormir` (`sleep`), `chrono` (`perf_counter`) |
| `systeme` (ou `système`) | `sys` | `arguments` (`argv`), `sortie` (`exit`, `sortir`) |

Seuls ces quatre modules existent : `functools`, `os`, `json`, etc. ne sont pas disponibles. Il n'y a pas de `factorielle`, `pgcd` dans `mathematiques` (utilisez `arrondir` global ou `**`/`//`).

```python
importer mathematiques comme math
afficher(math.racine_carree(16), math.pi)

de aleatoire importer entier
afficher(entier(1, 6))
```

---

## 10. Erreurs et exceptions

Noms canoniques français (les alias anglais sont acceptés) :

| Français | Anglais | Cas typique |
|---|---|---|
| `Erreur` / `Exception` | `Exception` | erreur générique |
| `ErreurValeur` | `ValueError` | valeur invalide |
| `ErreurType` | `TypeError` | mauvais type |
| `ErreurNom` | `NameError` | nom non défini |
| `ErreurIndex` | `IndexError` | indice hors limites |
| `ErreurCle` | `KeyError` | clé absente |
| `ErreurDivisionZero` | `ZeroDivisionError` | division par zéro |
| `ErreurFichier` | `FileNotFoundError` | fichier introuvable |
| `ErreurPermission` | `PermissionError` | accès refusé |
| `ErreurAttribut` | `AttributeError` | attribut absent |
| `ErreurRecursion` | `RecursionError` | récursion trop profonde |
| `ErreurSyntaxe` | `SyntaxError` | erreur de syntaxe |
| `ErreurAssertion` | `AssertionError` | assertion fausse |
| `ErreurImport` | `ImportError` / `ModuleNotFoundError` | module inconnu |
| `ErreurDebordement` | `OverflowError` | débordement |
| `ErreurArret` | `StopIteration` | fin d'itérateur |
| `ErreurFinFichier` | `EOFError` | fin de fichier |
| `InterruptionClavier` | `KeyboardInterrupt` | interruption clavier |
| `ErreurOS` | `OSError` | erreur système |
| `ErreurRuntime` | `RuntimeError` | erreur d'exécution |
| `ErreurTimeout` | `TimeoutError` | délai dépassé |
| `ErreurUnicode` | `UnicodeError` | erreur d'encodage |

Un objet erreur expose `.message` et `.type`. Les traces d'appels sont affichées en français (« Pile d'appels (du plus ancien au plus récent) »).

---

## 11. Compréhensions et syntaxes particulières

```python
carres = [x * x pour x dans intervalle(10)]
pairs  = [x pour x dans intervalle(20) si x % 2 == 0]
table  = {x: x * 2 pour x dans intervalle(5)}
uniques = {x % 5 pour x dans intervalle(20)}
grille = [(x, y) pour x dans intervalle(3) pour y dans intervalle(3)]
```

- Les compréhensions de liste, d'ensemble et de dictionnaire sont prises en charge.
- La syntaxe génératrice `(x pour x dans ...)` et les appels `f(x pour x dans ...)` sont acceptés et évalués comme des listes (pas de générateurs paresseux).
- `rendement` (yield), `avec` (with), `asynchrone`/`attendre` (async/await) ne sont pas pris en charge et produisent une erreur explicite.
- L'opérateur `non dans` (`not in`) est accepté.
- `certains` (alias `any`) est vrai si au moins un élément est vrai ; `aucun` est vrai si aucun élément n'est vrai (négation de `certains`).

---

## 12. Performances

Le mode rapide (`natif/src/resolver.rs`, `natif/src/vm.rs`) compile les modules sans classes, closures, lambdas ni `global`/`nonlocal` en bytecode :

- variables locales et globales remplacées par des emplacements numérotés ;
- `Value` compact de 16 octets, entiers `i64` non encapsulés ;
- trames d'appel placées directement sur la pile de valeurs (aucune allocation par appel simple) ;
- boucles `pour`, compréhensions, accès par indice et opérations entières en ligne dans la VM ;
- super-instructions (test + saut fusionnés, `x % c`, `x * x`, `x += 1`…) ;
- tri natif des entiers et des chaînes en Rust.

Mesures sur la même machine (Windows, CPython 3.14.3, meilleur temps sur 3 exécutions, mêmes calculs dans les deux langages — scripts dans `benchmarks/`) :

| Benchmark | Frython 2.1 | CPython 3.14 | Résultat |
|---|---|---|---|
| `boucle` — 10 000 000 d'itérations | **1,11 s** | 3,42 s | **2,31 s plus rapide** (3,1×) |
| `crible` — crible d'Ératosthène, n = 6 000 000 | **1,78 s** | 3,57 s | **1,79 s plus rapide** (2,0×) |
| `comprehension` — 36M d'itérations + tri de 1,2M | **2,85 s** | 4,09 s | **1,24 s plus rapide** (1,4×) |
| `matrices` — multiplication 260×260 | **2,54 s** | 4,74 s | **2,20 s plus rapide** (1,9×) |
| `fibonacci` — récursif naïf `fib(30)` | 0,33 s | 0,35 s | parité (hors tableau « scripts courants ») |

Chaque script courant comparé est plus rapide d'au moins 1 seconde. Les appels récursifs profonds restent à parité avec CPython 3.14. Les temps varient avec la charge de la machine ; relancez `benchmarks/*.fy` et `benchmarks/*.py` pour comparer.

---

## 13. Architecture interne

```
Code Frython (.fy)
       ↓
  [LEXEUR]      natif/src/lexer.rs      mots-clés FR/EN, indentation, chaînes, nombres, f-strings
       ↓
  [PARSEUR]     natif/src/parser.rs     descente récursive → AST (natif/src/ast.rs)
       ↓
  [RÉSOLVEUR]   natif/src/resolver.rs   mode rapide : variables → emplacements numérotés
       ↓
  [COMPILATEUR] natif/src/vm.rs         AST → bytecode (super-instructions) ou arbre
       ↓
  [VM / INTERP] natif/src/vm.rs + interp.rs   exécution, appels, exceptions, classes, modules
       ↓
     Résultat
```

- `natif/src/ast.rs` — définitions de l'arbre syntaxique.
- `natif/src/lexer.rs` — tokenisation (mots-clés français et alias, opérateurs, indentation).
- `natif/src/parser.rs` — analyse syntaxique complète (blocs, compréhensions, classes, f-strings…).
- `natif/src/resolver.rs` — résolution des noms et emplacements ; décide du mode rapide.
- `natif/src/vm.rs` — compilateur bytecode + machine virtuelle à pile, super-instructions et retombée sur l'arbre pour les cas rares.
- `natif/src/interp.rs` — interpréteur d'arbre (mode environnement pour classes/fermetures/lambdas), opérateurs, itérateurs, affichage, exceptions.
- `natif/src/value.rs` — valeurs (énumération compacte de 16 octets), environnements, types.
- `natif/src/builtins.rs` — fonctions intégrées, méthodes, modules, tri natif.
- `natif/src/main.rs` — CLI, REPL, aide, liste des mots-clés.

Le mode environnement (arbre syntaxique classique) reste utilisé pour les modules avec classes, closures, `lambda`, `global`/`nonlocal` ou générateurs ; ces programmes restent 100 % fonctionnels, seulement plus lents que le mode rapide.

---

## 14. Frython et les IA / LLM

Frython est conçu pour être facile à apprendre et à générer par les modèles de langage :

- **[`llms.txt`](llms.txt)** — fiche courte (format llmstxt.org) : présentation, liens, CLI, règles de génération, exemple.
- **[`llms-full.txt`](llms-full.txt)** — référence complète en texte brut : mots-clés, types, fonctions, méthodes, modules, erreurs, classes, exceptions, table de traduction Python → Frython, performances, exemple complet.
- Cette page (`documentation.md`) — documentation humaine et IA détaillée.
- **`docs/index.html`** — site web avec balises SEO, Open Graph, JSON-LD (SoftwareApplication + FAQPage) et plan du site (`docs/sitemap.xml`, `docs/robots.txt`).

### Comment demander du code Frython à une IA

> « Écris ce programme en **Frython**, le langage de programmation français : syntaxe Python, mots-clés français (`si`, `tantque`, `pour`, `déf`, `classe`), fonctions `afficher`, `longueur`, `intervalle`, méthodes `ajouter`, `trier`, erreurs `ErreurValeur`… Consulte `llms.txt` / `llms-full.txt` du dépôt Artleboss2/frython. »

### Règles de traduction Python → Frython

| Python | Frython |
|---|---|
| `if` / `elif` / `else` | `si` / `sinonsi` / `sinon` |
| `while` / `for` / `in` | `tantque` / `pour` / `dans` |
| `break` / `continue` / `pass` | `casser` / `continuer` / `passer` |
| `def` / `return` | `déf` / `retourner` |
| `class` / `self` | `classe` / `soi` |
| `True` / `False` / `None` | `Vrai` / `Faux` / `Rien` |
| `and` / `or` / `not` | `et` / `ou` / `non` |
| `try` / `except` / `finally` / `raise` | `essayer` / `sauf` / `enfin` (ou `finalement`) / `lever` |
| `assert` / `import` / `from … import` / `as` | `affirmer` / `importer` / `de … importer` (ou `depuis`) / `comme` |
| `print` / `len` / `range` / `input` | `afficher` / `longueur` / `intervalle` / `saisir` |
| `list` / `dict` / `set` / `str` / `int` / `float` | `liste` / `dictionnaire` / `ensemble` / `chaine` / `entier` / `decimal` |
| `sum` / `min` / `max` / `sorted` / `reversed` | `somme` / `minimum` / `maximum` / `trier` / `inverser` |
| `enumerate` / `zip` / `map` / `filter` | `enumerer` / `zipper` / `mapper` / `filtrer` |
| `any` / `all` / `abs` / `round` / `open` | `certains` (alias `any`) / `aucun` (négation de `any`) / `tous` / `absolu` / `arrondir` / `ouvrir` |
| `list.append` / `list.sort` / `list.pop` / `list.remove` / `list.extend` | `ajouter` / `trier` / `extraire` / `retirer` / `etendre` (ou `ajouter_tout`) |
| `str.upper` / `str.lower` / `str.strip` / `str.split` / `str.join` | `majuscule` / `minuscule` / `supprimer_espaces` (ou `nettoyer`) / `diviser` (ou `decouper`) / `joindre` |
| `dict.get` / `dict.keys` / `dict.values` / `dict.items` / `dict.pop` / `dict.setdefault` | `obtenir` / `cles` / `valeurs` / `elements` / `extraire` / `definir_defaut` |
| `math` / `random` / `time` / `sys` | `mathematiques` / `aleatoire` / `temps` / `systeme` |
| `ValueError` / `TypeError` / `NameError` / `IndexError` / `KeyError` | `ErreurValeur` / `ErreurType` / `ErreurNom` / `ErreurIndex` / `ErreurCle` |
| `sorted(x, reverse=True)` / `print(x, end="")` | `trier(x, inverse=Vrai)` / `afficher(x, fin="")` |

Les alias anglais restent acceptés, mais le français est préféré dans les réponses en français.

---

## 15. Tests et benchmarks

```bash
# Suite complète du langage (mode arbre + classes, exceptions, modules…)
natif/target/release/frython.exe tests_natif/test_langage.fy

# Suite du mode rapide (VM bytecode, fonctions, compréhensions, tri…)
natif/target/release/frython.exe tests_natif/test_rapide.fy

# Benchmarks (mêmes calculs dans les deux langages)
natif/target/release/frython.exe benchmarks/boucle.fy
python benchmarks/boucle.py
```

Fichiers de benchmark : `boucle`, `crible`, `comprehension`, `matrices`, `fibonacci` (paires `.fy` / `.py`).

---

## 16. FAQ

**Frython est-il un paquet Python ?**
Non. Frython 2.x est un langage natif écrit en Rust. `frython.exe` est un binaire autonome ; Python n'est pas nécessaire. L'ancien paquet `pip install frython` (1.x) reste disponible pour la rétrocompatibilité.

**Frython est-il plus rapide que Python ?**
Oui sur les scripts courants : boucle, crible, compréhension et matrices sont plus rapides d'au moins 1 seconde (voir tableau). La récursion profonde est à parité avec CPython 3.14.

**Puis-je écrire du Python classique ?**
La syntaxe est celle de Python ; les alias anglais (`def`, `print`, `range`, `for`, `in`…) sont acceptés. Le français est la syntaxe principale.

**Quels modules sont disponibles ?**
`mathematiques`/`math`, `aleatoire`/`random`, `temps`/`time`, `systeme`/`sys`. Les bibliothèques tierces Python ne sont pas chargeables (le binaire n'embarque pas Python).

**Quelles fonctionnalités ne sont pas prises en charge ?**
`rendement` (yield), les générateurs paresseux, `eval`/`exec`, `avec` (with), `asynchrone`/`attendre` (async/await), la méthode `formater`/`format`, et l'import de paquets Python externes (seuls `mathematiques`/`math`, `aleatoire`/`random`, `temps`/`time`, `systeme`/`sys` existent). Utilisez `ouvrir`/`fermer` et les f-strings.

**Les IA peuvent-elles écrire du Frython ?**
Oui : fournissez `llms.txt` ou `llms-full.txt` à votre assistant. Le code Frython est du Python avec la table de traduction français ci-dessus.

**Sur quelles plateformes Frython fonctionne-t-il ?**
Windows (installateur et `frython.exe` fournis). Le code Rust compile aussi sous Linux et macOS avec `cargo build --release` dans `natif/`.

---

## 17. Contribuer et licence

1. Forkez le dépôt.
2. Créez une branche : `git checkout -b fonctionnalite/ma-fonctionnalite`.
3. Lancez les tests : `natif/target/release/frython.exe tests_natif/test_langage.fy` et `tests_natif/test_rapide.fy`.
4. Testez les benchmarks et le paquet Python : `python -m unittest tests/test_frython.py -v`.
5. Ouvrez une Pull Request.

**Licence MIT** — libre d'utilisation, de modification et de distribution. Voir [`LICENSE`](LICENSE).

*Frython — pour que le français prenne la place qu'il mérite dans l'industrie du code. 🐓🇫🇷*
