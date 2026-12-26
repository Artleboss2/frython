# 📚 Documentation Frython™ 3.5.1

> Le langage de programmation **100 % français**, natif et rapide.
> Frython™ est une marque de commerce non enregistrée ; le code est sous licence MIT, le nom et le logo restent réservés (voir [`TRADEMARK.md`](TRADEMARK.md)).
> Mots-clés, fonctions intégrées, méthodes, modules natifs, paquets et erreurs en français.
> Binaire autonome écrit en Rust — **Python n'est pas nécessaire à l'exécution**.

📄 Version courte pour IA : [`llms.txt`](llms.txt) · 📘 Version complète pour IA : [`llms-full.txt`](llms-full.txt) · 🌐 Site : <https://frython.dev/> · ⬇️ Téléchargements : <https://github.com/Artleboss2/frython/releases/latest>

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
- ⚡ **Rapide** : machine virtuelle à super-instructions + **palier entier** pour les fonctions récursives. Frython 3.5 bat CPython 3.14.3 sur les huit benchmarks comparés (temps et mémoire) : boucle, crible, compréhension, matrices, fibonacci `fib(35)`, analyse de 2M de lignes de journal, filtres d'images et SHA-256 de 50 000 fichiers (chiffres à jour dans la section 12).
- 🧵 **Vrai multithread sans GIL** : le module `parallélisme` utilise `std::thread::scope` de Rust pour répartir journaux, images et empreintes sur tous les cœurs. Pas de ramasse-miettes : libération déterministe des valeurs.
- 📦 **Paquets** : modules `.fy`, dossiers avec `__init__.fy`, paquets autonomes `paquets/<nom>/<nom>.fy`, sous-modules imbriqués, installation dans `~/.frython/paquets`, 13 paquets officiels livrés dans `bibliotheque/` (`statistiques`, `geometrie`, `dates`, …), dépôt communautaire `Artleboss2/fryfri` installé avec `frython --install <nom>` (nom sans `.fy`, 79 paquets : 13 officiels, `exemple` et 65 paquets 100 % Frython, dont 49 inspirés de bibliothèques Python et 6 utilitaires) et 49 exemples dans `examples/`.
- 📦 **Autonome** : un seul fichier `frython.exe` (1,46 Mo), installateur Windows, aucune dépendance.
- 🤖 **Amical avec les IA** : `llms.txt` et `llms-full.txt` permettent aux modèles de langage d'apprendre et de générer du code Frython correct.
- 🎓 **Lisible** : la syntaxe par indentation et les mots-clés français en font un excellent langage d'apprentissage.

---

## 2. Installation

### Installateur Windows (recommandé)

Téléchargez depuis [Releases](https://github.com/Artleboss2/frython/releases/latest) :

- `Frython-Setup-3.5.1.exe` — **installateur personnalisé sombre moderne** (Inno Setup 6.6+) : titre sombre, fond de marque, page d'accueil et page d'options sur mesure, page de fin personnalisée. Il installe Frython pour l'utilisateur courant sans droits administrateur, ajoute `frython.exe` au `PATH`, associe les fichiers `.fy` à Frython et copie exemples, documentation et les 13 paquets officiels de `bibliotheque/`. **Python n'est pas nécessaire.**
- `frython.exe` — l'exécutable autonome, si vous ne voulez pas d'installateur.
- `fryfri.exe` — le binaire compagnon pour installer et gérer les paquets du dépôt `fryfri` (aussi inclus dans l'installateur).
- `SHA256SUMS.txt` — empreintes SHA-256 des fichiers publiés.

> **fryfri** : la release 3.5.1 publie `frython.exe`, `fryfri.exe`, `Frython-Setup-3.5.1.exe` et `SHA256SUMS.txt` ; l'installateur ajoute `frython.exe` et `fryfri.exe` au `PATH`.

```powershell
frython --version
# Frython 3.5.1 — Python en français 🐓 (natif, sans Python)
frython bonjour.fy
```

### Depuis les sources (Rust)

Prérequis : [Rust](https://rustup.rs) stable avec les outils de compilation Visual Studio (Build Tools C++).

```bash
git clone https://github.com/Artleboss2/frython.git
cd frython/natif
cargo build --release
# binaires : natif/target/release/frython.exe et natif/target/release/fryfri.exe
```

Construire l'installateur Windows (nécessite [Inno Setup 6](https://jrsoftware.org/isinfo.php)) :

```powershell
powershell -ExecutionPolicy Bypass -File installer\build_windows.ps1
```

Résultat : `installer\build\dist\frython.exe`, `installer\build\dist\fryfri.exe` et `installer\output\Frython-Setup-3.5.1.exe`. Les visuels du fond de l'installateur sont générés par `python installer/generer_assets.py` (image `installer/assets/fond.png`).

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
frython --install NOM            # installer un paquet du dépôt fryfri via fryfri.exe (NOM sans .fy, ex. geometrie)
frython --ajouter-paquet D       # installer un paquet local (.fy ou dossier avec __init__.fy)
frython --paquets                # lister paquets installés et chemins de recherche
frython --retirer-paquet N       # désinstaller un paquet
frython --update                 # mettre à jour frython.exe et fryfri.exe (Windows, SHA-256 vérifié, sans curl)

frython --installer NOM          # alias de frython --install NOM
fryfri --installer NOM           # télécharger et installer un paquet depuis Artleboss2/fryfri
fryfri --desinstaller NOM        # désinstaller un paquet installé
fryfri --updater-paquets         # mettre à jour tous les paquets installés
fryfri --liste-mes-paquets       # lister les paquets installés (alias : --paquets)
fryfri --liste-paquets           # lister les paquets disponibles dans le dépôt
fryfri --creer-paquet CHEMIN     # créer un paquet autonome <nom>.fy depuis un dossier ou un fichier .fy
fryfri --stats                   # nombre de paquets créés, installés, mis à jour, désinstallés
fryfri --version                 # version de fryfri
fryfri --aide                    # aide de fryfri
```

`frython --install geometrie` délègue à `fryfri.exe` : placez-le à côté de `frython.exe` ou dans le `PATH` (l'installateur Windows l'installe déjà) ; s'il manque, `frython --install` le télécharge automatiquement depuis la release de sa version, vérifie son SHA-256 et sa version, puis l'installe à côté de `frython.exe`. Il télécharge `https://github.com/Artleboss2/fryfri/tree/main/paquets/geometrie/geometrie.fy`, vérifie la structure du fichier, lance le script d'installation Frython qu'il contient et installe le paquet dans `~/.frython/paquets/geometrie/`. Le nom se donne **sans `.fy`** : un argument terminé par `.fy` ou contenant un chemin est refusé avec un message explicite qui renvoie vers `frython --ajouter-paquet` pour une installation locale. Les alias `frython --installer NOM`, `frython -i NOM` et `fryfri --installer NOM` restent acceptés. Chaque fichier `paquets/<nom>/<nom>.fy` est généré automatiquement par le dépôt `fryfri` à partir de `paquets/<nom>/source/` et contient son script d'installation ainsi que son code. Variables d'environnement : `FRYFRI_ANIMATION=1` (force les animations), `FRYFRI_SANS_ANIMATION=1` (les désactive), `FRYFRI_DEPOT` (URL du dépôt pour les tests ou un miroir), `FRYFRI_API` (URL de la liste des paquets) et `FRYTHON_BINAIRE` (chemin de `frython.exe`). `fryfri --creer-paquet CHEMIN [NOM]` crée le fichier autonome `<nom>.fy` depuis un dossier `source/`, un dossier contenant `__init__.fy`, un paquet installé `<nom>/<nom>.fy` ou un fichier `.fy` seul. `fryfri --updater-paquets` met à jour tous les paquets installés présents dans le dépôt (les paquets locaux absents sont ignorés), `fryfri --liste-paquets` liste les paquets du dépôt, `fryfri --liste-mes-paquets` liste les paquets installés et `fryfri --stats` affiche les compteurs des opérations fryfri (enregistrés dans `~/.frython/fryfri_stats.txt`).

Sous Windows, `frython --update` interroge GitHub Releases, compare les versions, télécharge `frython.exe` et `fryfri.exe`, vérifie leurs empreintes SHA-256 avec `SHA256SUMS.txt` et remplace les binaires après un test `--version`. Les paquets de `~/.frython/paquets` sont conservés. Sur les autres systèmes, la commande l'indique clairement et invite à recompiler depuis les sources.

Le téléchargement n'utilise pas `curl` : `frython --update` et `fryfri` s'appuient sur un module Rust commun (`natif/src/telechargement.rs`) et sur WinHTTP. Le fichier est écrit en flux (tampon de 256 Kio), reprend après une coupure avec `Range`, réessaie 4 fois avec une attente croissante (429, 500, 502, 503, 504) et découpe les fichiers de plus de 16 Mio en 4 à 8 segments parallèles quand le serveur accepte `Accept-Ranges`. La mémoire reste constante, même pour un fichier de plusieurs Go ; `fryfri` affiche la taille, la durée et le débit réels.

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

- Arithmétiques : `+`, `-`, `*`, `/`, `//`, `%`, `**`, `@` (produit matriciel sur listes/tuples)
- Comparaison : `==`, `!=`, `<`, `<=`, `>`, `>=`, `dans` (`in`), `non dans` (`not in`)
- Logiques : `et` (`and`), `ou` (`or`), `non` (`not`) — court-circuit et retournent un opérande comme Python
- Binaires : `&`, `|`, `^`, `~`, `<<`, `>>`
- Affectation augmentée : `+=`, `-=`, `*=`, `/=`, `//=`, `%=`, `**=`, `&=`, `|=`, `^=`, `<<=`, `>>=`, `@=`
- Affectation dans une expression (walrus) : `(n := 5)`
- Ternaire : `a si condition sinon b`
- Indexation et tranches : `l[0]`, `l[-1]`, `l[1:5]`, `l[::-1]`
- Ellipse : `...` ; annotations de paramètres et de retour : `déf f(x: entier) -> entier:` (les annotations sont acceptées et ignorées à l'exécution, comme en Python sans `from __future__ import annotations`). L'opérateur `::` n'existe pas en Python et n'est pas accepté.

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

Les fermetures (`nonlocal`, `global`), fonctions imbriquées et récursives sont prises en charge. Les fonctions génératrices (`rendement` / `yield`, `envoyer`) sont prises en charge ; la syntaxe génératrice `(x pour x dans ...)` est acceptée et évaluée comme une compréhension (liste).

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

Les erreurs prédéfinies sont de vraies classes : on peut en hériter pour créer ses propres erreurs, attrapées par leur type ou par leurs parents.

```python
classe ErreurReseau(ErreurValeur):
    passer

classe ErreurConfig(Erreur):
    déf __init__(soi, cle, detail):
        soi.message = "configuration invalide pour « " + cle + " » : " + detail

essayer:
    lever ErreurReseau("délai dépassé")
sauf ErreurValeur comme e:
    afficher(e.type, e.message)   # ErreurReseau délai dépassé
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
| `correspondre` (ou `match`) | `match` | filtrage par motifs (`cas`/`case`, joker `_`) |
| `cas` (ou `case`) | `case` | branche d'un bloc `correspondre` |

**Alias anglais acceptés** : `if`, `elif`, `else`, `while`, `for`, `in`, `break`, `continue`, `pass`, `def`, `return`, `class`, `self`, `True`, `False`, `None`, `and`, `or`, `not`, `is`, `import`, `from`, `as`, `try`, `except`, `finally`, `raise`, `assert`, `del`, `with`, `yield`, `async`, `await`, `match`, `case`. Les blocs `avec`/`with`, les générateurs (`rendement`/`yield`), les coroutines (`asynchrone`/`attendre`), `match`/`correspondre` et les fonctions intégrées `eval`/`exec` sont pris en charge. Les coroutines s'exécutent séquentiellement avec `attendre`, sans boucle d'événements intégrée. `match` et `case` sont des mots-clés souples : `match = 3` reste une affectation valide. Le mot-clé `type` de Python 3.12 (`type Alias = int`) n'est pas pris en charge ; `type` reste la fonction intégrée.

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
| `representation`, `puissance` | `repr`, `pow` | représentation, puissance |
| `super`, `estinstance`, `est_instance` | `super`, `isinstance` | `estinstance(x, Classe)` ou `estinstance(x, type(x))` |
| `absolu`, `binaire`, `octal`, `hexadecimal` | `abs`, `bin`, `oct`, `hex` | conversions et valeur absolue |
| `octets`, `tableau_octets`, `complexe`, `vue_memoire` | `bytes`, `bytearray`, `complex`, `memoryview` | nouveaux types natifs |
| `ensemble_fige`, `tranche`, `objet`, `propriete` | `frozenset`, `slice`, `object`, `property` | types et descripteurs |
| `methode_statique`, `methode_classe` | `staticmethod`, `classmethod` | décorateurs de méthodes |
| `appelable`, `repertoire`, `hacher`, `identifiant` | `callable`, `dir`, `hash`, `id` | introspection |
| `a_attribut`, `obtenir_attribut`, `definir_attribut`, `supprimer_attribut` | `hasattr`, `getattr`, `setattr`, `delattr` | attributs dynamiques |
| `variables_globales`, `variables_locales`, `variables` | `globals`, `locals`, `vars` | espaces de noms |
| `est_sous_classe`, `sous_classe` | `issubclass` | relation de classe |
| `division_modulo`, `en_ascii` | `divmod`, `ascii` | divers |
| `iterer_async`, `prochain_async`, `prochain` | `aiter`, `anext`, `next` | itérateurs |
| `compiler`, `point_arret`, `evaluer`, `executer` | `compile`, `breakpoint`, `eval`, `exec` | compilation et débogage |

`trier(liste, inverse=Vrai, key=...)` accepte le mot-clé `inverse` (alias `reverse`).

La correspondance complète des 379 éléments de la liste de référence (mots-clés, opérateurs, fonctions et méthodes) est dans [docs/fonctions-francais.md](docs/fonctions-francais.md), vérifiée par `python outils/verifier_fonctions_francais.py`.

---

## 8. Méthodes des types natifs

**Listes** : `ajouter` (`append`), `etendre` (`extend`, alias `ajouter_tout`), `inserer` (`insert`), `retirer` (`remove`), `extraire` (`pop`), `vider` (`clear`), `trier` (`sort`), `inverser` (`reverse`), `indice` (`index`), `compter` (`count`), `copier` (`copy`).

**Chaînes** : `majuscule` (`upper`), `minuscule` (`lower`), `capitaliser` (`capitalize`), `titrer` (`title`, alias `titre`), `remplacer` (`replace`), `diviser` (`split`, alias `decouper`), `joindre` (`join`), `supprimer_espaces` (`strip`, alias `nettoyer`), `commencer_par` (`startswith`, alias `commence_par`), `finir_par` (`endswith`, alias `finit_par`), `trouver` (`find`), `compter` (`count`), `indice` (`index`), `est_alpha` (`isalpha`), `est_digit` (`isdigit`), `est_alphanum` (`isalnum`), `est_espace` (`isspace`), `est_majuscule` (`isupper`), `est_minuscule` (`islower`), `est_numerique` (`isnumeric`), `centrer` (`center`), `aligner_gauche` (`ljust`, alias `justifier_a_gauche`), `aligner_droite` (`rjust`, alias `justifier_a_droite`), `encoder` (`encode`). La méthode `formater`/`format` est aussi disponible (les f-strings restent recommandées).

**Dictionnaires** : `obtenir` (`get`), `cles` (`keys`), `valeurs` (`values`), `elements` (`items`), `mettre_a_jour` (`update`), `extraire` (`pop`, alias `retirer`), `vider` (`clear`), `copier` (`copy`), `definir_defaut` (`setdefault`, alias `defini`).

**Ensembles** : `ajouter` / `ajouter_ensemble` (`add`), `retirer` (`remove`), `ecarter` (`discard`), `union`, `intersection`, `difference`, `difference_symetrique` (`symmetric_difference`), `difference_sur_place`, `intersection_sur_place`, `difference_symetrique_sur_place`, `est_disjoint` (`isdisjoint`), `est_sous_ensemble` (`issubset`), `est_sur_ensemble` (`issuperset`), `extraire_aleatoire` (`pop`), `mettre_a_jour` (`update`), `vider` (`clear`), `copier` (`copy`). **Frozensets** (`ensemble_fige`) : `copier`, `difference`, `intersection`, `union`, `difference_symetrique`, `est_disjoint`, `est_sous_ensemble`, `est_sur_ensemble`.

**Chaînes (compléments)** : `replier_casse` (`casefold`), `inverser_casse` (`swapcase`), `expandre_tabs` (`expandtabs`), `formater_map` (`format_map`), `est_ascii`, `est_decimal`, `est_identifiant`, `est_imprimable`, `est_titre`, `partitionner` (`partition`), `rpartitionner` (`rpartition`), `supprimer_prefixe`, `supprimer_suffixe`, `trouver_dernier` (`rfind`), `indice_dernier` (`rindex`), `diviser_droite` (`rsplit`), `diviser_lignes` (`splitlines`), `creer_table` (`maketrans`), `traduire` (`translate`), `encoder` (`encode`, retourne des `octets`).

**Octets et tableaux d'octets** : `decoder` (`decode`), `hexadecimal`/`fromhex` via `depuis_hexadecimal`, `creer_table`, `traduire`, `compter`, `trouver`, `trouver_dernier`, `indice`, `indice_dernier`, `commencer_par`, `finir_par`, `diviser`, `diviser_droite`, `diviser_lignes`, `joindre`, `remplacer`, `supprimer_prefixe`, `supprimer_suffixe`, `supprimer_espaces`, `supprimer_espaces_gauche`, `supprimer_espaces_droite`, `aligner_gauche`, `aligner_droite`, `centrer`, `remplir_zeros`, `majuscule`, `minuscule`, `capitaliser`, `titrer`, `inverser_casse`, `expandre_tabs`, `est_ascii`, `est_alpha`, `est_alphanum`, `est_digit`, `est_minuscule`, `est_majuscule`, `est_espace`, `est_titre`, `partitionner`, `rpartitionner`. En plus pour `tableau_octets` : `ajouter` (`append`), `vider`, `copier`, `etendre`, `inserer`, `extraire` (`pop`), `retirer`, `redimensionner` (`resize`), `inverser`.

**Vues mémoire** : `reinterpreter` (`cast`), `compter` (`count`), `indice` (`index`), `hexadecimal` (`hex`), `liberer` (`release`), `en_octets` (`tobytes`), `vers_liste` (`tolist`), `en_lecture_seule` (`toreadonly`).

**Nombres, booléens, complexes** : `rapport_entier` (`as_integer_ratio`), `compter_bits` (`bit_count`), `longueur_bits` (`bit_length`), `conjugue` (`conjugate`), `depuis_octets` (`from_bytes`), `vers_octets` (`to_bytes`), `est_entier` (`is_integer`), `hexadecimal` (`hex`), `decimal.depuis_hexadecimal` (`float.fromhex`), `depuis_nombre` (`from_number`). Les méthodes de classe s'appellent sur le type : `entier.depuis_octets(...)`, `booleen.depuis_octets(...)`, `decimal.depuis_hexadecimal(...)`.

**Tuples, intervalles, tranches, dictionnaires, propriétés, type** : `tuple`/`intervalle` : `compter`, `indice` ; `tranche(None, None, -1).indices(3)` → `(2, -1, -1)` ; `dictionnaire` : `depuis_cles` (`fromkeys`, méthode de classe), `extraire_dernier` (`popitem`), `obtenir_ou_creer` (`setdefault`) ; `propriete` : `accesseur` (`getter`), `modificateur` (`setter`), `suppresseur` (`deleter`) ; `type.ordre_resolution(...)` (`mro`).

**Fichiers** : `lire` (`read`), `lire_ligne` (`readline`), `lire_lignes` (`lignes`, `lines`), `ecrire` (`write`), `fermer` (`close`). Modes de `ouvrir` : `"r"` (lecture), `"w"` (écriture), `"a"` (ajout). Un fichier ouvert en lecture est **itérable ligne par ligne** : `pour ligne dans f: ...` (lecture rapide par position en octets). Le bloc `avec`/`with` est pris en charge (il appelle `__enter__`/`__exit__` ou `__entrer__`/`__sortir__`, et ferme automatiquement les fichiers) ; vous pouvez aussi écrire `f = ouvrir(...)`, puis `f.fermer()`.

---

## 9. Modules

### 9.1 Modules historiques

Il n'y a pas de `factorielle` ni de `pgcd` dans `mathematiques` (utilisez `**`, `//` ou vos propres fonctions).

| Frython | Alias anglais | Contenu principal |
|---|---|---|
| `mathematiques` (ou `mathématiques`) | `math` | constantes `pi`, `e`, `tau`, `inf`, `nan` ; fonctions `racine_carree` (alias `racine`, `sqrt`), `cos`/`cosinus`, `sin`/`sinus`, `tan`/`tangente`, `acos`/`arc_cosinus`, `asin`/`arc_sinus`, `atan`/`arc_tangente`, `atan2`, `log`/`logarithme` (base optionnelle), `log10`, `exp`/`exponentielle`, `plancher` (`floor`), `plafond` (`ceil`), `puissance` (`pow`), `hypot`, `fabs` (`valeur_absolue`, `absolu`) |
| `aleatoire` (ou `aléatoire`) | `random` | `graine` (`seed`), `entier` (`randint`), `choisir` (`choice`, alias `choix`), `melanger` (`shuffle`), `aleatoire` (`random`), `uniforme` (`uniform`) |
| `temps` | `time` | `temps` (`time`), `dormir` (`sleep`), `chrono` (`perf_counter`) |
| `systeme` (ou `système`) | `sys` | `arguments` (`argv`), `sortie` (`exit`, `sortir`) |

### 9.2 Modules natifs (Rust, sans dépendance externe)

| Module (alias) | Fonctions et objets |
|---|---|
| `regex` (`re`, `expressions`) | `compiler(motif)` → objet regex ; `chercher(motif, texte)` → première correspondance ou `Rien` ; `correspond(motif, texte)` → booléen (correspondance complète) ; `trouver_tous(motif, texte)` → liste ; `remplacer(motif, texte, remplacement)` (références `$1`, `$2`…) ; `diviser(motif, texte)` → liste. Le motif peut être une chaîne ou un objet regex. Méthodes d'un objet regex : `chercher`, `correspond`, `trouver_tous`, `remplacer`, `diviser` ; propriétés `.motif` (chaîne) et `.groupes` (nombre de groupes). Syntaxe : littéraux, `.`, classes `[a-z]`/`[^…]`, `\d \D \w \W \s \S \b \B`, ancres `^ $`, groupes `(…)` et `(?:…)` (jusqu'à 15 groupes capturés), alternatives `\|`, quantificateurs `* + ? {m} {m,} {m,n}` gourmands ou paresseux (`?`). Moteur natif : chemin rapide sur octets pour le texte ASCII, moteur par caractères pour l'UTF-8 (accents, classes, `.` et `\b`). |
| `empreintes` (`hashlib`, `sha`, `crypto`) | `sha256(texte)` → empreinte hexadécimale de 64 caractères ; `sha256_fichier(chemin)` → SHA-256 d'un fichier lu en flux. Implémentation FIPS 180-4 native. |
| `fichiers` (`os`, `fs`) | `parcourir(dossier)` → liste triée de tous les fichiers (récursif, sans suivre les liens symboliques) ; `lister(dossier)` → noms triés ; `existe(chemin)` ; `taille(chemin)` ; `nom(chemin)` ; `extension(chemin)` ; `lire_texte(chemin)` ; `ecrire_texte(chemin, texte)` ; `creer_dossier(chemin)` ; `effacer(chemin)` (fichier ou dossier, sans erreur s'il n'existe pas) ; `joindre(a, b)` ; `dossier_parent(chemin)` ; `dossier_temporaire()` ; `dossier_personnel()`. |
| `image` (`images`) | `charger(chemin)` → image PPM (P3 texte ou P6 binaire) ; `enregistrer(image, chemin)` ; `largeur(image)`, `hauteur(image)` ; `niveaux_gris(image)` (alias `gris`) ; `flou(image)` (boîte 3×3) ; `contours(image)` (Sobel sur luminance) ; `appliquer(image, filtre)` avec `"gris"`, `"flou"`, `"contours"`. Méthodes d'une image : `.largeur()`, `.hauteur()`, `.gris()`, `.flou()`, `.contours()`, `.enregistrer(chemin)`. |
| `parallélisme` (`threading`, `threads`, `parallel`, `multiprocessing`) | `nb_coeurs()` ; `empreintes_fichiers(chemins)` → dictionnaire chemin → SHA-256 calculé sur plusieurs threads (jusqu'à 2 × cœurs) ; `analyser_journal(chemin, motif, groupe_ip=1, groupe_statut=4, statut_cible=404)` → dictionnaire `lignes`, `erreurs`, `ips`, `top`, `threads` ; `traiter_images(chemins, filtre, dossier_sortie)` → nombre d'images traitées en parallèle. Tous les threads sont de vrais threads natifs Rust (`std::thread::scope`), sans GIL. |

```python
importer regex
m = regex.compiler("(\\d+)-(\\d+)")
afficher(m.chercher("bloc 12-34"), regex.trouver_tous("\\d+", "1, 22, 333"))
afficher(regex.remplacer("(\\w+)@(\\w+)", "alice@test", "$2/$1"))

importer empreintes
afficher(empreintes.sha256("abc"))   # ba7816bf...20015ad

de empreintes importer sha256_fichier

afficher(sha256_fichier("notes.txt"))
```

### 9.3 Paquets et modules utilisateur

Frython charge des modules `.fy` et des **paquets** (dossiers contenant `__init__.fy`, ou dossiers `<nom>/<nom>.fy` installés par `fryfri`), imbriqués sur plusieurs niveaux :

```python
importer mesoutils                      # mesoutils.fy ou mesoutils/__init__.fy
de mesoutils.maths importer carre, cube # sous-module mesoutils/maths.fy
importer paquets.mesoutils comme mu     # alias d'un sous-module
afficher(mesoutils.saluer("Frython"), mu.maths.carre(7))
```

- Les sous-modules sont attachés au paquet parent : `paquets.mesoutils.maths.carre(6)` fonctionne.
- `de paquet importer sous_module` charge automatiquement le sous-module s'il n'est pas déjà importé par `__init__.fy`.
- Un module s'exécute une seule fois puis est mis en cache (`importer` deux fois ne le réexécute pas).
- Chaque module possède `__name__`, `__file__` et, pour un paquet, `__paquet__`.
- **Chemins de recherche** : dossier du script, dossier courant, `bibliotheque/` du dossier courant, `bibliotheque/` et `paquets/` à côté de l'exécutable, `FRYTHONPATH` (séparateur `;` sous Windows, `:` ailleurs), `~/.frython/paquets`.
- **Installation locale** : `frython --ajouter-paquet .\mon_paquet` copie un dossier avec `__init__.fy`, `<nom>.fy` ou un fichier `.fy` dans `~/.frython/paquets` ; `frython --paquets` liste le tout ; `frython --retirer-paquet nom` désinstalle.
- **fryfri** : `frython --install nom` (nom **sans `.fy`**) délègue à `fryfri.exe` placé à côté de `frython.exe` (ou dans le `PATH`), le télécharge automatiquement avec vérification SHA-256 s'il manque, et récupère `https://github.com/Artleboss2/fryfri/tree/main/paquets/nom/nom.fy`, vérifie le fichier, lance son script d'installation Frython et installe le paquet dans `~/.frython/paquets/nom/` (`nom.fy` et sous-modules éventuels). Un argument en `.fy` ou un chemin est refusé avec un message qui renvoie vers `frython --ajouter-paquet`. Les alias `frython --installer nom`, `frython -i nom` et `fryfri --installer nom` restent acceptés ; `fryfri --desinstaller nom` désinstalle, `fryfri --updater-paquets` met à jour tous les paquets installés, `fryfri --liste-mes-paquets` (alias `--paquets`) liste les paquets installés, `fryfri --liste-paquets` liste les paquets du dépôt et `fryfri --stats` affiche les compteurs des opérations fryfri (enregistrés dans `~/.frython/fryfri_stats.txt`). `fryfri --creer-paquet chemin [nom]` crée le fichier autonome `<nom>.fy` à partir d'un dossier `source/`, d'un dossier contenant `__init__.fy`, d'un paquet installé `<nom>/<nom>.fy` ou d'un fichier `.fy` seul. Le dépôt `fryfri` contient 79 paquets : les 13 paquets officiels, `exemple` et 65 paquets 100 % Frython (aucun appel Python) : les 10 paquets ajoutés en 2.4.0 (`analyseur_html`, `barre_progression`, `chemins`, `configuration`, `couleurs_terminal`, `donnees_json`, `tableau_texte`, `texte_emballage`, `texte_yaml`, `videos`), 15 paquets inspirés de bibliothèques Python : `analyse_numerique` (scipy), `analyse_reseau` (python-nmap), `apprentissage` (scikit-learn), `arguments_cli` (argparse, click), `chiffrement` (cryptography), `donnees_fictives` (Faker), `gabarits` (Jinja2), `graphes` (networkx), `graphiques_texte` (matplotlib), `liens_web` (requests, urllib), `matrices` (numpy), `processeur` (Unicorn), `requetes_sql` (sqlite3, SQLAlchemy), `schemas` (pydantic), `tableaux_donnees` (pandas), 6 paquets utilitaires (`cache_lru`, `version_semantique`, `diff_texte`, `suggestions`, `planificateur`, `etats`), puis 30 nouveaux paquets inspirés de bibliothèques Python (`affichage_joli`, `arbre_prefixes`, `automate_mots`, `bissection`, `chemins_json`, `collections_triees`, `compression`, `compteurs`, `diff_donnees`, `encodage_texte`, `file_double`, `filtres_probabilistes`, `fonctionnels`, `formats_humains`, `formules`, `hasard`, `iterateurs`, `jetons`, `journal`, `jours_feries`, `motifs_noms`, `nombres_decimaux`, `nombres_lettres`, `similarite`, `structure_binaire`, `tableau_bits`, `tas`, `telephones`, `texte_toml`, `xml_simple`), puis 4 paquets inspirés de bibliothèques Python marqués non officiels (écrits par Artleboss2, sans affiliation avec les projets officiels) : `langgraph`, `pytorch`, `scikit_learn` et `transformers`. Son workflow GitHub Actions génère automatiquement `paquets/<nom>/<nom>.fy` à partir de `paquets/<nom>/source/`. La page Packages du site lit aussi la liste du dépôt en direct depuis GitHub.
- La bibliothèque officielle `bibliotheque/` fournit 13 paquets prêts à l'emploi : `statistiques`, `geometrie`, `probabilites`, `chaines`, `structures`, `algorithmes`, `fractions`, `csv_simple`, `dates`, `validation`, `markdown_simple`, `unites` et `pourcentages`. Chaque paquet est un dossier avec `__init__.fy`, souvent complété par des sous-modules ; voir `bibliotheque/README.md`.
- Les modules utilisateur s'exécutent en mode arbre (toutes les fonctionnalités du langage) ; les scripts principaux avec imports restent compilés en bytecode pour le code courant.
- **Modules `.py` et packages namespace** : les modules `.py` compatibles avec la syntaxe Frython (alias français ou anglais) et les dossiers sans `__init__.fy`/`__init__.py` sont chargeables. Les paquets Python externes qui exigent CPython ou des extensions C (pip) ne le sont pas, et il n'y a pas d'API `Thread` générique : le multithread passe par les fonctions natives `parallelisme.*`.

```python
importer statistiques
importer geometrie
importer dates
afficher(statistiques.moyenne([2, 4, 6]), statistiques.normaliser([0, 5, 10]))
afficher(geometrie.aire_cercle(3), dates.formater_date(2026, 12, 21))
```

Les exemples `*_demo.fy` de `examples/` montrent chaque paquet en situation (liste complète dans `examples/README.md`). Les tests des 13 paquets se lancent avec `frython tests_natif/test_bibliotheque.fy`.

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

Les erreurs de syntaxe affichent le fichier, la ligne et la colonne, un extrait du code avec une flèche `^`, le message et un conseil. Les erreurs d'exécution affichent un titre lisible, le fichier, la pile d'appels et un conseil adapté au type d'erreur ; les assertions indiquent aussi la ligne fautive.

Les noms d'erreurs prédéfinis sont des classes : `classe MonErreur(ErreurValeur): passer` crée une erreur personnalisée, attrapée par `sauf MonErreur`, `sauf ErreurValeur` ou `sauf Erreur`. Une sous-classe avec `__init__` peut construire son message ; `est_sous_classe` et `estinstance` tiennent compte de la hiérarchie.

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
- Les fonctions génératrices (`rendement`/`yield`) sont prises en charge ; la syntaxe génératrice `(x pour x dans ...)` et les appels `f(x pour x dans ...)` sont acceptés et évalués comme des listes (évaluation immédiate).
- `avec`/`with`, `asynchrone`/`attendre` (coroutines exécutées séquentiellement), `eval`/`exec` et `.format()`/`.formater()` sont pris en charge.
- L'opérateur `non dans` (`not in`) est accepté.
- `certains` (alias `any`) est vrai si au moins un élément est vrai ; `aucun` est vrai si aucun élément n'est vrai (négation de `certains`).
- `correspondre`/`match` : motifs littéraux, capture de nom, tuples/listes, alternatives `|`, joker `_`, garde `si` ; les liaisons sont visibles dans la branche et dans la garde. Les corps de `cas` s'exécutent avec `casser`/`continuer`/`retourner`.
- `(n := expression)` affecte `n` et renvoie sa valeur ; `objet.x` peut utiliser une `propriete` avec `accesseur`/`modificateur`.
- Les annotations `déf f(x: entier) -> entier:` sont acceptées et ignorées à l'exécution.

---

## 12. Performances

Le mode rapide (`natif/src/resolver.rs`, `natif/src/vm.rs`) compile les modules sans classes, closures, lambdas ni `global`/`nonlocal` en bytecode :

- variables locales et globales remplacées par des emplacements numérotés ;
- `Value` compact de 16 octets, entiers `i64` non encapsulés ;
- listes d'entiers (`i64`) et de booléens (un octet par élément) stockées de façon compacte, sans conversion en `Value` ;
- trames d'appel placées directement sur la pile de valeurs (aucune allocation par appel simple) ;
- boucles `pour`, compréhensions, accès par indice et opérations entières en ligne dans la VM ;
- super-instructions (test + saut fusionnés, `x % c`, `x * x`, `x += 1`, appels récursifs fusionnés) ;
- tri natif des entiers et des chaînes en Rust, en place pour les listes simples.

**Palier entier (`natif/src/intvm.rs`)** : les fonctions numériques pures composées de `si`/`sinon`, `retourner`, d'opérations entières, de comparaisons et d'appels récursifs à elles-mêmes sont compilées en instructions entières 64 bits. Elles s'exécutent avec des trames sur pile, sans `Value` ni compteur de références, et les fonctions récursives pures à un argument sont mémoïsées automatiquement. `fibonacci` en profite directement ; les autres fonctions gardent la VM normale. Les débordements et divisions par zéro restent détectés.

**Gros travaux et parallélisme** : les modules natifs `regex`, `crypto`, `image`, `fichiers` et `parallélisme` sont écrits en Rust sans dépendance externe. `std::thread::scope` permet de vrais threads sans GIL (pas de verrou global), et l'absence de ramasse-miettes évite les pauses de collecte.

Mesures sur la même machine (Windows 4 cœurs, CPython 3.14.3, meilleur temps sur 3 exécutions, mêmes calculs dans les deux langages — scripts dans `benchmarks/`) :

| Benchmark | Frython 3.5 | CPython 3.14 | Résultat |
|---|---|---|---|
| `boucle` — 10 000 000 d'itérations | **0,41 s** | 3,66 s | **3,25 s plus rapide** (8,8×) |
| `crible` — crible d'Ératosthène, n = 6 000 000 | **0,67 s** | 4,12 s | **3,45 s plus rapide** (6,2×) |
| `comprehension` — 36M d'itérations + tri de 1,2M | **0,37 s** | 4,22 s | **3,85 s plus rapide** (11,3×) |
| `matrices` — multiplication 260×260 | **0,73 s** | 5,02 s | **4,29 s plus rapide** (6,9×) |
| `fibonacci` — récursif naïf `fib(35)` | **0,015 s** | 2,69 s | **2,68 s plus rapide** (178×) |
| `journal` — 2 000 000 de lignes, regex + threads | **0,34 s** | 3,66 s | **3,32 s plus rapide** (10,8×) |
| `images` — 20 images 640×480 en niveaux de gris | **0,12 s** | 5,54 s | **5,43 s plus rapide** (47×) |
| `empreintes` — SHA-256 de 50 000 fichiers + doublons | **2,86 s** | 10,91 s | **8,05 s plus rapide** (3,8×) |

Chaque benchmark comparé est plus rapide d'au moins 1 seconde. Pour `fibonacci`, le palier entier de Frython mémoïse automatiquement les fonctions récursives pures à un argument, alors que le script Python reste naïf : le même code source est exécuté, mais pas avec le même coût algorithmique à l'exécution. Les données des trois gros travaux (`journal`, `images`, `empreintes`) sont générées par `python benchmarks/preparer_donnees.py` dans le dossier temporaire (`frython_bench`). Les temps varient avec la charge de la machine ; relancez `benchmarks/*.fy` et `benchmarks/*.py` pour comparer.

**Mémoire** (pic de mémoire de travail) : Frython 3.5 consomme moins que CPython 3.14.3 sur les huit benchmarks — `boucle` 3,8 Mo contre 10,1 Mo, `crible` 9,4 Mo contre 55,8 Mo, `comprehension` 104,5 Mo contre 524 Mo, `matrices` 7,1 Mo contre 14,2 Mo, `fibonacci` 3,8 Mo contre 10,1 Mo, `journal` 5,1 Mo contre 13,2 Mo, `images` 7,6 Mo contre 17,2 Mo et `empreintes` 24,6 Mo contre 28,7 Mo. Depuis la 3.5.0, les textes utilisent `Rc<Box<str>>` (8 octets de moins par chaîne) : sur le 9e benchmark `benchmarks/texte.fy` (300 000 chaînes uniques, dictionnaire de 60 000 mots et recherches), le pic de mémoire de travail passe de 62,7 Mo (3.4.0) à 57,4 Mo (3.5.0). La mesure est reproductible avec `python benchmarks/mesurer_memoire.py --reference <frython-3.4.0.exe>`.

**Note de mesure** : pour `journal`, `images` et `empreintes`, les scripts Frython s'appuient sur les modules natifs Rust et leurs threads (`parallelisme.*`), alors que les scripts Python utilisent la bibliothèque standard (regex, `hashlib`, boucles Python) sans extension C. La comparaison porte sur des programmes complets, chacun avec ses outils intégrés ; les cinq autres benchmarks comparent du code de langage pur.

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
- `natif/src/intvm.rs` — palier entier 64 bits pour les fonctions récursives pures (`fibonacci`, factorielle, PGCD…).
- `natif/src/interp.rs` — interpréteur d'arbre (mode environnement pour classes/fermetures/lambdas), opérateurs, itérateurs, affichage, exceptions, chargeur de modules et paquets `.fy`.
- `natif/src/value.rs` — valeurs (énumération compacte de 16 octets), listes compactes d'entiers et de booléens, environnements, types, objets module/image/regex.
- `natif/src/builtins.rs` — fonctions intégrées, méthodes, modules historiques, tri natif.
- `natif/src/regex.rs` — moteur d'expressions régulières natif (compilation en instructions, captures, quantificateurs).
- `natif/src/crypto.rs` — SHA-256 natif (FIPS 180-4), fichiers en flux.
- `natif/src/image.rs` — images PPM (P3/P6), niveaux de gris, flou boîte 3×3, contours de Sobel.
- `natif/src/stdlib.rs` — modules natifs `regex`, `empreintes`, `fichiers`, `image`, `parallélisme` + threads natifs.
- `natif/src/main.rs` — CLI, REPL, aide, liste des mots-clés, gestion des paquets.

Le mode environnement (arbre syntaxique classique) reste utilisé pour les modules avec classes, closures, `lambda`, `global`/`nonlocal` ou générateurs ; ces programmes restent 100 % fonctionnels, seulement plus lents que le mode rapide.

---

## 14. Frython et les IA / LLM

Frython est conçu pour être facile à apprendre et à générer par les modèles de langage :

- **[`llms.txt`](llms.txt)** — fiche courte (format llmstxt.org) : présentation, liens, CLI, règles de génération, exemple.
- **[`llms-full.txt`](llms-full.txt)** — référence complète en texte brut : mots-clés, types, fonctions, méthodes, modules, erreurs, classes, exceptions, table de traduction Python → Frython, performances, exemple complet.
- Cette page (`documentation.md`) — documentation humaine et IA détaillée.
- **Site web** : `docs/index.html` (accueil), `docs/telecharger.html` (téléchargements, tailles, SHA-256, installation pas à pas), `docs/documentation.html` (guide crawlable : syntaxe, modules natifs, paquets, gros travaux). Balises SEO, Open Graph, JSON-LD (`SoftwareApplication`, `FAQPage`, `HowTo`), `docs/robots.txt` ouvert aux robots des IA et `docs/sitemap.xml`.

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

Fichiers de benchmark : `boucle`, `crible`, `comprehension`, `matrices`, `fibonacci`, `journal`, `images`, `empreintes` (paires `.fy` / `.py`), plus le 9e benchmark mémoire `texte` (`texte.fy` / `texte.py`). Générez d'abord les données des trois gros travaux :

```bash
python benchmarks/preparer_donnees.py          # crée journal.log (2M lignes), 20 images, 50 000 fichiers
python benchmarks/preparer_donnees.py --force  # régénère tout
natif/target/release/frython.exe benchmarks/journal.fy
python benchmarks/journal.py
natif/target/release/frython.exe tests_natif/test_modules.fy
natif/target/release/frython.exe tests_natif/test_bibliotheque.fy

# Tests Python (60 tests), 49 exemples et cohérence du site et des empreintes
python -m unittest discover -s tests -p "test_*.py"
python outils/tester_exemples.py
python outils/verifier_coherence.py
```

`python benchmarks/mesurer.py` relance les huit paires Frython / CPython et met à jour les tableaux du README, de la documentation, du site et de `llms-full.txt`. Le benchmark `benchmarks/texte.fy` (300 000 chaînes uniques, dictionnaire de 60 000 mots et recherches) mesure la mémoire des textes : pic de 62,7 Mo en 3.4.0 contre 57,4 Mo en 3.5.0, mesuré par `python benchmarks/mesurer_memoire.py --reference <frython-3.4.0.exe>`. Le garde-fou GitHub Actions (`.github/workflows/ci.yml`) exécute à chaque poussée les tests Rust, les 60 tests Python, les six suites `.fy`, les 49 exemples et la vérification de cohérence du site. Les tests Rust incluent 14 tests du téléchargeur partagé par binaire : flux et reprise après coupure, segments parallèles de 17 Mio, annulation des autres segments, repli sans `Range`, redirections, réponses 404/416, réessai après 503 et réponses 200 vides.

---

## 16. FAQ

**Frython est-il un paquet Python ?**
Non. Frython 2.x est un langage natif écrit en Rust. `frython.exe` est un binaire autonome ; Python n'est pas nécessaire. L'ancien paquet `pip install frython` (1.x) reste disponible pour la rétrocompatibilité.

**Frython est-il plus rapide que Python ?**
Oui, sur les huit benchmarks comparés, avec au moins 1 seconde d'écart : boucle, crible, compréhension, matrices, fibonacci récursif `fib(35)` (178×, palier entier avec mémoïsation automatique), analyse de 2M de lignes de journal, filtres d'images (47×) et SHA-256 de 50 000 fichiers en parallèle (3,8×). Voir le tableau de la section 12.

**Puis-je écrire du Python classique ?**
La syntaxe est celle de Python ; les alias anglais (`def`, `print`, `range`, `for`, `in`…) sont acceptés. Le français est la syntaxe principale.

**Quels modules sont disponibles ?**
Modules natifs : `mathematiques`/`math`, `aleatoire`/`random`, `temps`/`time`, `systeme`/`sys`, `regex`/`re`, `empreintes`/`hashlib`, `fichiers`/`os`, `image`, `parallelisme`/`threading`. Les paquets Python externes (pip) ne sont pas chargeables, mais Frython charge ses propres modules `.fy` et paquets avec `__init__.fy` (section 9.3).

**Frython gère-t-il les gros travaux et le multithread ?**
Oui : `parallelisme.analyser_journal` analyse des millions de lignes avec regex sur plusieurs threads, `parallelisme.traiter_images` applique des filtres pixel par pixel en parallèle et `parallelisme.empreintes_fichiers` calcule le SHA-256 de dizaines de milliers de fichiers simultanément. Les threads sont natifs (Rust `std::thread::scope`), sans GIL, et il n'y a pas de ramasse-miettes.

**Quelles fonctionnalités ne sont pas prises en charge ?**
Les paquets Python externes exigeant CPython ou des extensions C (pip, `functools`), l'API `Thread` générique (remplacée par `parallelisme.*`), les serveurs HTTP, les API web, l'IA intégrée et l'interopérabilité C/Python. Les générateurs (`rendement`), blocs `avec`, coroutines `asynchrone`/`attendre` (séquentielles), `eval`/`exec`, `.format()`/`.formater()`, modules `.py` compatibles et packages namespace sont pris en charge.

**Les IA peuvent-elles écrire du Frython ?**
Oui : fournissez `llms.txt` ou `llms-full.txt` à votre assistant. Le code Frython est du Python avec la table de traduction français ci-dessus.

**Sur quelles plateformes Frython fonctionne-t-il ?**
Windows (installateur et `frython.exe` fournis). Le code Rust compile aussi sous Linux et macOS avec `cargo build --release` dans `natif/`.

---

## 17. Contribuer et licence

1. Forkez le dépôt.
2. Créez une branche : `git checkout -b fonctionnalite/ma-fonctionnalite`.
3. Lancez les tests : `natif/target/release/frython.exe tests_natif/test_langage.fy`, `natif/target/release/frython.exe tests_natif/test_rapide.fy`, `natif/target/release/frython.exe tests_natif/test_modules.fy` et `natif/target/release/frython.exe tests_natif/test_bibliotheque.fy`.
4. Générez les données (`python benchmarks/preparer_donnees.py`) et testez les benchmarks et le paquet Python (`python -m unittest tests/test_frython.py -v`).
5. Ouvrez une Pull Request.

Pour une question ouverte, une idée ou le partage d'un projet, utilisez les [GitHub Discussions](https://github.com/Artleboss2/frython/discussions). Le programme [GitHub Sponsors](https://github.com/sponsors/Artleboss2) est ouvert pour soutenir le développement.

Contact : `contact@frython.dev` (général et demandes légales) · Support : `support@frython.dev` · Sécurité : `security@frython.dev`. Le site officiel est publié à l'adresse <https://frython.dev/> et le domaine sert aussi à ces adresses officielles.

**Licence MIT** — libre d'utilisation, de modification et de distribution. Voir [`LICENSE`](LICENSE).

*Frython — pour que le français prenne la place qu'il mérite dans l'industrie du code. 🐓🇫🇷*
