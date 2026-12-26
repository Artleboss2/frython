# 🐓 Plan des prochaines versions de Frython

![Bannière du plan : 50 idées, 6 versions, 100 % en français](plan_assets/banniere_accueil.png)

> **Feuille de route · 22 décembre 2026 · après Frython 3.4.0**
> 50 idées simples, réparties en 6 versions, toutes en français.
> Ce plan s'appuie sur les résultats des audits de Frython.

---

## ⚡ L'essentiel en 10 secondes

- 🔴 **Le point de départ :** le dernier audit (version 3.4.0) donne **8/10** en SPEC, **7/10** en DESIGN, **8/10** en CORRECTNESS et **6/10** en QUALITY. La moyenne est de **7,25/10**.
- 🎯 **L'objectif :** monter à **9/10 partout** en soldant les points de l'audit 3.4.0, puis en rangeant le code et en finissant les outils.
- 🧭 **La méthode :** **6 versions**, chacune avec un thème clair. On avance dans l'ordre : **3.5.0 → 3.6.0 → 3.7.0 → 3.8.0 → 4.0.0 → 5.0.0**.
- 🧮 **Les idées :** **50 idées** au total. **19** sont prioritaires, **19** sont importantes, **6** sont du confort et **6** préparent la vision long terme.
- 📚 **La base :** **28 idées sur 50 (56 %)** viennent directement des audits (7 du dernier audit, 21 des audits précédents). Les 22 autres préparent l'avenir.

![Photo d'accueil : le coq Frython sur la route des six versions](plan_assets/photo_accueil.jpg)

*Le coq Frython et la baguette, sur la route qui mène des corrections de l'audit 3.4 au grand bond 5.0.*

---

## 🔎 Ce que disent les audits

![Graphique : notes de l'audit 3.4.0 par dimension](plan_assets/scores_audit.png)

L'audit de la version 3.4.0 a testé le code, les tests, la mémoire, les fichiers publiés et la documentation. Voici ce qu'il faut retenir.

| Dimension | Note | En simple |
|---|---:|---|
| **SPEC** — ce qui est demandé | 8/10 | L'optimisation mémoire, le site, le README et la release sont bien là. Quelques chiffres ou phrases restent à rafraîchir. |
| **DESIGN** — la conception | 7/10 | Les listes compactes fonctionnent, mais la logique est recopiée à plusieurs endroits et les textes utilisent un emballage un peu lourd. |
| **CORRECTNESS** — la justesse | 8/10 | Aucun bug trouvé pendant les tests de l'audit. Il manque surtout des tests pour protéger les listes compactes. |
| **QUALITY** — la propreté | 6/10 | Le code marche, mais il reste des branches recopiées, du code mort et de gros fichiers difficiles à lire. |

### ✅ Ce qui va bien

- La **mémoire** est un vrai point fort : Frython consomme moins que Python sur les 8 benchmarks.
- Les **tests passent** : 17 tests Rust pour `frython`, 7 pour `fryfri`, 60 tests Python et 6 suites de tests en `.fy`.
- La **release 3.4.0** est complète : binaires, installateur, empreintes et site en ligne sont cohérents.
- Les corrections des audits précédents ont été faites : bugs d'octets, `ensemble_fige`, CSV Windows, imports de modules, etc.

### 🛠️ Ce qui coince encore

- **La conception (7/10).** Les conversions des listes compactes sont recopiées à cinq endroits avec un seuil magique de 64. Les textes utilisent `Rc<String>`, un emballage qui ajoute 24 octets par texte. Aucun benchmark lourd en textes ne mesure ce point.
- **La propreté (6/10).** Il reste des restes morts, des branches dupliquées et des fichiers géants : `extensions.rs` fait 1 497 lignes, `ext_bytes.rs` 1 232 lignes, `ext_str.rs` 584 lignes.
- **Le binaire.** `frython.exe` embarque tout le code de `fryfri` en double (1 243 lignes), ce qui ajoute environ 0,4 Mo et fait tourner les tests deux fois.
- **Les tests manquants.** Pas de tests unitaires pour les listes compactes, pas de test réel de `--update`, pas de vérification automatique des 49 exemples.
- **Les audits précédents.** Ils ont aussi pointé : les métadonnées des paquets recopiées à cinq endroits, les copies divergentes des paquets officiels, une sécurité des paquets à durcir, et quelques écarts de comportement avec Python.

### 🧠 La mémoire : un point fort à garder

![Graphique : mémoire utilisée par Frython 3.4 et CPython 3.14.3](plan_assets/memoire.png)

Sur les 8 benchmarks, Frython 3.4.0 utilise moins de mémoire que CPython 3.14.3. Par exemple, `comprehension` prend **104,5 Mo** contre **524 Mo**, soit **5 fois moins**. Ce plan ne doit jamais casser cet avantage : chaque version qui touche au cœur du langage relance les mesures.

### 📚 Les autres audits utilisés dans ce plan

- **Audit 3.4.0** (21 décembre 2026, avant la release) — notes **SPEC 8, DESIGN 7, CORRECTNESS 8, QUALITY 6**. C'est la source principale des idées 1 à 6 et 8.
- **Audit « notes et écarts »** (21 décembre 2026, avant la 2.3.0) — notes **SPEC 7, DESIGN 6, CORRECTNESS 6, QUALITY 6**. Il a relevé le test manquant de `--update`, les exemples non testés, le bug `chaines.encadrer`, les métadonnées recopiées et les bugs CSV/imports.
- **Audit « fryfri et paquets »** (21 décembre 2026, après la 2.3.0) — notes **SPEC 8, DESIGN 5, CORRECTNESS 6, QUALITY 5**. Il a pointé le fichier `fryfri.rs` monolithique, les paquets officiels en double, le contournement du vérificateur de sécurité et la protection de branche affaiblie.
- **Audit 2.4.0** (21 décembre 2026) — notes **SPEC 6, DESIGN 5, CORRECTNESS 5, QUALITY 5**. Il a pointé le binaire qui embarque tout `fryfri` en double et quelques détails de CLI.
- **Audit des fonctions françaises** (21 décembre 2026) — notes **SPEC 7, DESIGN 5, CORRECTNESS 6, QUALITY 5**. Il a listé les gros fichiers de méthodes, les listes dupliquées, `variables_locales()`, `repertoire(module)`, le transpileur `octets("abc")` et des contournements de sécurité.

---

## 🗺️ La route en un regard

![Graphique : la feuille de route en 6 versions et 50 idées](plan_assets/feuille_de_route.png)

### D'où viennent les 50 idées ?

![Graphiques : source et priorité des 50 idées](plan_assets/repartition_sources.png)

### Les priorités par version

![Graphique : nombre d'idées par version et par priorité](plan_assets/priorites_versions.png)

### Comment lire ce plan (couleurs et symboles)

| Symbole | Signification |
|---|---|
| 🔴 **Haute priorité** | À faire en premier : sans cela, le reste perd de la valeur (19 idées). |
| 🟠 **Moyenne priorité** | Important pour la suite, à faire dans la version prévue (19 idées). |
| 🟢 **Confort** | Rend la vie plus agréable, sans urgence (6 idées). |
| 🟣 **Vision long terme** | Prépare les années suivantes (6 idées). |
| 🛠️ **Effort** | Petit : quelques jours. Moyen : 1 à 2 semaines. Gros : 3 à 4 semaines. Très gros : 1 à 2 mois. |
| 📚 **Base** | Le résultat d'audit qui justifie l'idée (explication : `DESIGN #1` = premier point de la partie « conception » de l'audit). |
| 🎨 **Couleur de version** | 🔵 3.5.0 · 🟣 3.6.0 · 🟠 3.7.0 · 🟢 3.8.0 · 🔴 4.0.0 · 🟡 5.0.0 |

> **Règle d'or :** une version = un thème. On ne commence pas la version suivante avant que la précédente soit sortie, testée et documentée.

---

## 🔵 Version 3.5.0 — Mémoire affinée

![Photo : le coq Frython range des cubes mémoire dans des boîtes compactes](plan_assets/photo_3_5_0.jpg)

<span style="color:#2563eb">**Objectif :** solder les points laissés ouverts par l'audit 3.4.0 et rendre la mémoire des textes aussi propre que celle des listes.</span>

C'est la version de l'audit 3.4.0. Elle est courte, très ciblée, et elle doit se voir dans les chiffres : binaire plus léger, mémoire des textes mesurée, tests qui protègent les listes compactes.

### 1 · Chaînes plus légères

🔴 **Haute priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit 3.4.0 — DESIGN #1**

Aujourd'hui, chaque texte (une chaîne de caractères) porte un emballage plus gros que nécessaire : 24 octets d'en-tête en plus du texte, avec une allocation séparée. On le remplace par un emballage plus mince (`Rc<Box<str>>`). Chaque texte prend 8 octets de moins, ce qui compte quand un programme stocke des millions de mots.

### 2 · Benchmark « textes »

🔴 **Haute priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit 3.4.0 — DESIGN #1**

On ajoute un 9e benchmark qui manipule beaucoup de textes : un grand dictionnaire de mots, une liste de chaînes uniques et des recherches. Il mesure la mémoire avant et après le changement précédent, et il empêche une régression invisible.

### 3 · Un seul chef pour les listes

🔴 **Haute priorité** · 🛠️ **Effort : Petit** · 📚 **Base : audit 3.4.0 — DESIGN #2**

Les listes d'entiers, de booléens et de valeurs savent toutes devenir compactes, mais la règle est recopiée à cinq endroits avec un seuil magique de 64 (parfois « égal à 64 », parfois « au moins 64 »). On écrit une seule fonction qui décide (`compact()`) et une seule constante de seuil. Le comportement devient prévisible et le code plus court.

### 4 · Tests Rust des listes compactes

🔴 **Haute priorité** · 🛠️ **Effort : Petit** · 📚 **Base : audit 3.4.0 — CORRECTNESS #2**

On ajoute des tests unitaires Rust : passage d'une liste d'entiers à une liste mixte, promotion au 64e élément, copie indépendante, tri en place, et vérification que `Value` fait bien 16 octets. Ces tests empêchent de casser la mémoire par accident.

### 5 · `string_values` sans fuite

🟠 **Moyenne priorité** · 🛠️ **Effort : Petit** · 📚 **Base : audit 3.4.0 — DESIGN #4**

Un petit outil interne de `stdlib.rs` renvoie aujourd'hui des `Rc<String>`, un détail de rangement des valeurs qui n'a rien à faire là. On le fait renvoyer des textes simples. Le module redevient indépendant du choix interne de `Value`.

### 6 · Tableau des temps refait

🟠 **Moyenne priorité** · 🛠️ **Effort : Petit** · 📚 **Base : audit 3.4.0 — SPEC #4**

Le tableau de performances affiche encore 0,46 s pour `comprehension`, alors que le binaire actuel mesure environ 0,33 s. On relance les 8 benchmarks et un script remplit le tableau, pour que le README et le site montrent toujours de vrais chiffres.

### 7 · Un seul `fryfri` dans le binaire

🔴 **Haute priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit 2.4.0 — DESIGN #1 et QUALITY**

Aujourd'hui, `frython.exe` recopie tout le code de `fryfri` (1 243 lignes) avec un contournement `#[allow(dead_code)]`. Cela alourdit le binaire et fait tourner les tests en double. Fait : la copie intégrée est supprimée ; `frython --install` délègue à `fryfri.exe` placé à côté de `frython.exe` (ou dans le `PATH`), avec un message clair s'il manque, et `fryfri` vit seul dans `src/bin/fryfri.rs`. Mesuré : `frython.exe` passe de 1 501 184 à 1 390 080 octets (−111 104 octets, −7,4 %) et les tests `fryfri` ne tournent qu'une fois.

### 8 · Ménage du code mort

🟠 **Moyenne priorité** · 🛠️ **Effort : Petit** · 📚 **Base : audit 3.4.0 — QUALITY #3 + audit fonctions — QUALITY #4**

On supprime les restes inutiles : paramètres ignorés (`let _ = kwargs`), branches recopiées pour les listes et petits bouts de code jamais appelés. Objectif : environ 50 lignes en moins et un code plus facile à lire.

### 9 · Test réel de `--update`

🔴 **Haute priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit notes et écarts — SPEC #3**

Quelques briques unitaires existent déjà (lecture du SHA-256, remplacement du binaire, retour arrière), mais le chemin complet n'est jamais exécuté pour de vrai. On ajoute un test d'intégration : télécharger une fausse mise à jour, vérifier l'empreinte SHA-256, remplacer le binaire, puis simuler un échec pour vérifier le retour en arrière.

### 10 · CI « garde-fou » complète

🔴 **Haute priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit notes et écarts — QUALITY #2 et audit 3.4.0 — CORRECTNESS #2**

Un robot GitHub vérifie à chaque poussée : les tests Rust, les 60 tests Python, les 6 suites `.fy`, les 49 exemples, et la cohérence des tailles et des empreintes. Une erreur bloque tout de suite, au lieu d'attendre la release.

> ✅ **On passe à 3.6.0 quand :** les points ouverts de l'audit 3.4.0 sont soldés, le budget mémoire ne monte sur aucun benchmark, et la CI est verte et obligatoire.

> 📦 **Publiée le 26 décembre 2026** — [release v3.5.0](https://github.com/Artleboss2/frython/releases/tag/v3.5.0).

---

## 🟣 Version 3.6.0 — Code rangé & tests béton

![Photo : le coq Frython vérifie une grande liste dans un laboratoire violet avec des robots](plan_assets/photo_3_6_0.jpg)

<span style="color:#7c3aed">**Objectif :** transformer les « gros fichiers » et les copies en un code rangé, avec un seul endroit pour chaque règle et des tests qui protègent tout.</span>

L'audit des fonctions a donné 5/10 en DESIGN et 5/10 en QUALITY, surtout à cause de fichiers géants et de listes recopiées. Cette version ne change pas ce que fait le langage : elle change la façon dont il est construit, pour que les versions suivantes aillent plus vite et cassent moins.

### 11 · Découper `extensions.rs`

🔴 **Haute priorité** · 🛠️ **Effort : Gros** · 📚 **Base : audit fonctions — DESIGN #1**

Le fichier fait 1 497 lignes et mélange nombres, textes, collections, classes et types. On le coupe en petits modules par sujet (texte, octets, collections, nombres, classes). Chaque module tient dans la tête et se teste séparément.

### 12 · Découper `ext_bytes.rs` et `ext_str.rs`

🟠 **Moyenne priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit fonctions — DESIGN #1**

Même maladie pour les octets (1 232 lignes) et les chaînes (584 lignes). On applique le même découpage par sujet pour finir de ranger les méthodes intégrées.

### 13 · Table de méthodes unique

🔴 **Haute priorité** · 🛠️ **Effort : Gros** · 📚 **Base : audit fonctions — DESIGN #1**

Pour ajouter une méthode aujourd'hui, il faut la déclarer à 4 à 6 endroits différents (listes de noms, gestionnaires, table du transpileur). On crée une seule table : nom français, nom anglais, type d'objet, fonction à appeler. Un ajout se fait à un seul endroit, et les oublis deviennent impossibles.

### 14 · Vrai nœud `Match` dans le parser

🟠 **Moyenne priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit fonctions — DESIGN #2**

Le `match` est transformé en une série de `if` avec des variables cachées `__correspondance_N` qui apparaissent dans les variables globales. On crée un vrai nœud d'arbre pour `match`. Le programme reste propre et aucune variable surprise ne fuit.

### 15 · Découper `fryfri.rs`

🟠 **Moyenne priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit fryfri et paquets 2.3.0 — DESIGN #1**

Le binaire compagnon tient dans un seul fichier de 1 243 lignes. On le sépare en morceaux clairs : affichage et couleurs, format des paquets, réseau, installation, CLI et tests.

### 16 · Fiche unique par paquet

🔴 **Haute priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit notes et écarts — QUALITY #1 et DESIGN #2**

Les noms, descriptions et versions des paquets sont recopiés dans le site, le README, `documentation.md`, `llms.txt` et les pages Packages. On crée une fiche source par paquet et un script génère tous les autres textes. Une correction se fait une seule fois, et les divergences disparaissent.

### 17 · 49 exemples testés

🔴 **Haute priorité** · 🛠️ **Effort : Petit** · 📚 **Base : audit notes et écarts — QUALITY #2**

Les exemples sont vérifiés à la main, donc un jour l'un d'eux cassera sans que personne ne le voie. Un script les lance tous et la CI échoue si un seul ne finit pas correctement.

### 18 · Un seul jeu de paquets officiels

🟠 **Moyenne priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit fryfri et paquets 2.3.0 — DESIGN #3**

Les 13 paquets officiels existent en deux copies (dépôt Frython et dépôt `fryfri`) qui ont déjà commencé à diverger. `bibliotheque/` devient la source unique ; un script synchronise l'autre copie et vérifie qu'il n'y a aucune différence.

### 19 · Bouclier du dépôt de paquets

🔴 **Haute priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit fryfri et paquets 2.3.0 — CORRECTNESS #1 et SPEC #2**

Le contournement du vérificateur par `fichiers` ou `ouvrir` est déjà bloqué dans `fryfri/securite/regles.yml`, mais rien ne l'empêche de revenir. On ajoute des tests de non-régression qui tentent vraiment ces pièges, on active les contrôles obligatoires sur `main` (aujourd'hui `required_status_checks` est vide) et on refuse les fichiers générés modifiés à la main dans une proposition.

### 20 · Tests de verrouillage des corrections

🔴 **Haute priorité** · 🛠️ **Effort : Petit** · 📚 **Base : audit fonctions — CORRECTNESS et audit notes et écarts — CORRECTNESS**

Plusieurs bugs des audits sont déjà réparés : CSV avec fins de ligne Windows, `vers_octets` sur 9 octets, `ensemble_fige`, `complexe`, `hacher(tableau_octets)`, `diviser(None, 0)`, `sans_accents`. On ajoute chacun à la suite de tests pour qu'il ne revienne jamais.

> ✅ **On passe à 3.7.0 quand :** aucun fichier de méthodes ne dépasse environ 800 lignes, la table de méthodes unique est la seule source, et la CI lance tous les exemples et tests de sécurité.

---

## 🟠 Version 3.7.0 — Parité au cordeau

![Photo : le coq Frython ajuste deux engrenages identiques avec un pied à coulisse](plan_assets/photo_3_7_0.jpg)

<span style="color:#ea580c">**Objectif :** que le même programme donne exactement le même résultat, en natif comme avec le transpileur Python, et que les erreurs soient faciles à comprendre.</span>

C'est la version des détails qui comptent : quelques fonctions qui ne se comportent pas encore comme en Python, des messages de la ligne de commande à ranger, et des erreurs qui doivent guider l'utilisateur.

### 21 · `variables_locales()` montre vraiment les locales

🔴 **Haute priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit fonctions — CORRECTNESS #3**

Dans une fonction, `variables_locales()` renvoie aujourd'hui tout l'environnement global. Elle doit renvoyer seulement les variables de la fonction en cours, comme en Python. On corrige le comportement et on ajoute un test.

### 22 · `repertoire(module)` liste le module

🟠 **Moyenne priorité** · 🛠️ **Effort : Petit** · 📚 **Base : audit fonctions — CORRECTNESS #6**

`repertoire(mathematiques)` renvoie une liste vide. On lui apprend à montrer les fonctions et constantes du module, pour que `dir` soit utile aussi sur les modules.

### 23 · `chaines.encadrer` respecte la largeur

🟠 **Moyenne priorité** · 🛠️ **Effort : Petit** · 📚 **Base : audit notes et écarts — CORRECTNESS #3**

`chaines.encadrer("abc", 10)` produit une boîte de 14 caractères au lieu de 10. On corrige le calcul pour que la largeur demandée soit respectée.

### 24 · `octets("abc")` pareil partout

🟠 **Moyenne priorité** · 🛠️ **Effort : Petit** · 📚 **Base : audit fonctions — CORRECTNESS #8**

Le moteur natif accepte `octets("abc")` et encode en UTF-8. Le transpileur Python produit `bytes("abc")`, qui n'est pas valide tel quel en Python. On aligne le transpileur sur le natif pour que le même programme donne le même résultat.

### 25 · Parité natif ↔ transpileur

🟠 **Moyenne priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit fonctions et audit notes et écarts — CORRECTNESS**

Un test lance les 49 exemples avec le moteur natif et avec le transpileur Python, puis compare les sorties. Dès qu'un programme se comporte différemment, on le sait tout de suite.

### 26 · Erreurs qui guident

🔴 **Haute priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : feuille de route 1.1.0 + constat qualité**

Une erreur affichera le fichier, la ligne, la colonne et un extrait du code, avec une phrase simple en français et un conseil quand c'est possible. On comprend la faute sans chercher.

### 27 · Aide CLI complète

🟢 **Confort** · 🛠️ **Effort : Petit** · 📚 **Base : audit fryfri et paquets 2.3.0 — SPEC #3 et audit 2.4.0 — CORRECTNESS (mineur)**

Les codes d'erreur et `--install` sans nom sont déjà propres. Il reste à documenter tous les alias dans `--aide` (côté `frython` et `fryfri`) et à ajouter un test qui vérifie que chaque alias annoncé fonctionne vraiment.

### 28 · Audit de parité continu

🟠 **Moyenne priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : audit fonctions — SPEC et QUALITY**

Un tableau de bord recense tous les éléments français (379 aujourd'hui : fonctions, méthodes, mots-clés), indique lesquels sont testés à l'exécution et génère `docs/fonctions-francais.md`. On voit d'un coup d'œil ce qui est couvert et ce qui manque.

> ✅ **On passe à 3.8.0 quand :** les bugs de parité restants sont corrigés, leurs cas limites sont dans les tests, et le natif comme le transpileur donnent les mêmes sorties sur les 49 exemples.

---

## 🟢 Version 3.8.0 — Boîte à outils du codeur

![Photo : le coq Frython devant un ordinateur portable, une caisse à outils, une loupe et un filet à insectes](plan_assets/photo_3_8_0.jpg)

<span style="color:#16a34a">**Objectif :** donner à celles et ceux qui codent en Frython les outils modernes qui manquent encore : vérifier, formater, déboguer, éditer et profiler.</span>

Le langage est solide, mais écrire du Frython demande encore de la patience : pas de vérificateur de style, pas de débogueur, pas d'extension d'éditeur. Cette version s'occupe du confort de travail, sans toucher au cœur du langage.

### 29 · `frython lint`

🔴 **Haute priorité** · 🛠️ **Effort : Gros** · 📚 **Base : feuille de route 1.1.0 + constat du code mort**

Une commande qui relit le code et signale les problèmes sans l'exécuter : variable jamais utilisée, nom anglais oublié, appel douteux, code mort. Elle aide à garder un code propre, comme un correcteur orthographique pour le code.

### 30 · `frython format`

🟠 **Moyenne priorité** · 🛠️ **Effort : Gros** · 📚 **Base : feuille de route 1.1.0 + constat qualité**

Une commande qui remet le code au propre : indentation, espaces, virgules, lignes trop longues. Elle ne change pas le sens du programme, seulement sa présentation.

### 31 · Débogueur intégré

🟠 **Moyenne priorité** · 🛠️ **Effort : Très gros** · 📚 **Base : feuille de route 2.0.0**

`frython --debug script.fy` : on pose un point d'arrêt, le programme se met en pause, on regarde la valeur des variables et on avance ligne par ligne. Fini les `afficher` ajoutés puis oubliés.

### 32 · Extension VS Code + LSP

🔴 **Haute priorité** · 🛠️ **Effort : Gros** · 📚 **Base : feuille de route 1.1.0 (plugin JetBrains)**

Coloration des mots-clés français, exécution en un clic, erreurs soulignées, complétion des fonctions et des modules. Le langage devient agréable à écrire dans l'éditeur le plus utilisé.

### 33 · Terrain de jeu web (WASM)

🟢 **Confort** · 🛠️ **Effort : Très gros** · 📚 **Base : feuille de route 2.0.0**

Une page web où l'on écrit et exécute du Frython sans rien installer. On peut partager un lien pour montrer un code ou un bug. Le site devient une porte d'entrée.

### 34 · REPL confortable

🟢 **Confort** · 🛠️ **Effort : Moyen** · 📚 **Base : feuille de route — confort d'usage**

La console interactive gagne l'historique avec les flèches, la complétion avec Tab, l'aide avec `?` et un multi-lignes fiable. On essaie une idée sans créer de fichier.

### 35 · `frython --profil`

🟠 **Moyenne priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : feuille de route (inspiré des mesures mémoire 3.4)**

Un profileur simple qui montre le temps et la mémoire pris par chaque fonction. On repère vite quel bout de code mange tout, comme les mesures qui ont guidé la version 3.4.

### 36 · Docs interactives en ligne

🟢 **Confort** · 🛠️ **Effort : Moyen** · 📚 **Base : feuille de route 1.1.0 + site**

La documentation du site devient exécutable : chaque exemple a un bouton « Essayer », la recherche est instantanée et on peut modifier le code avant de lancer.

> ✅ **On passe à 4.0.0 quand :** `lint`, `format` et l'extension VS Code sont publiés, et la documentation interactive fonctionne sur le site.

---

## 🔴 Version 4.0.0 — Le grand bond

![Photo : le coq Frython en astronaute près d'une fusée colorée prête au décollage](plan_assets/photo_4_0_0.jpg)

<span style="color:#dc2626">**Objectif :** passer à la vitesse supérieure : nouvelles plateformes, paquets sûrs, calculs plus rapides et fonctions avancées complètes.</span>

La version 4.0.0 est un grand saut. Elle apporte des choses qui changent la vie de tous les utilisateurs : Frython partout, des paquets signés, des nombres à virgule plus rapides et les fonctions avancées enfin terminées. Elle peut casser quelques habitudes : on la documente soigneusement.

### 37 · Listes de décimaux compactes

🟠 **Moyenne priorité** · 🛠️ **Effort : Gros** · 📚 **Base : feuille de route (prolonge les listes compactes 3.4)**

Après les entiers et les booléens, on stocke les listes de nombres à virgule en `Vec<f64>` : 8 octets par nombre au lieu de 16. Les calculs scientifiques et les images prennent moins de place.

### 38 · Palier flottant

🟠 **Moyenne priorité** · 🛠️ **Effort : Gros** · 📚 **Base : feuille de route (prolonge les gains performance et mémoire 3.4)**

Le palier entier accélère déjà les fonctions récursives sur les entiers. On crée un palier équivalent pour les nombres à virgule : mêmes idées, calculs sur les décimaux beaucoup plus rapides.

### 39 · Frython sur Linux et macOS

🔴 **Haute priorité** · 🛠️ **Effort : Gros** · 📚 **Base : limite actuelle — installation Windows uniquement**

Aujourd'hui, l'installateur est prévu pour Windows. On publie des binaires et des installations simples pour Linux et macOS (`brew`, `apt` ou script), avec la même version et les mêmes empreintes.

### 40 · Paquets signés

🔴 **Haute priorité** · 🛠️ **Effort : Gros** · 📚 **Base : audit fryfri et paquets 2.3.0 + audit fonctions**

Chaque paquet du dépôt `fryfri` reçoit une signature et une empreinte. Avant d'installer, `frython --install` vérifie que le paquet vient bien du dépôt officiel et n'a pas été modifié en route. Les audits de sécurité demandaient de durcir cette chaîne.

### 41 · API d'extensions natives

🟢 **Confort** · 🛠️ **Effort : Très gros** · 📚 **Base : limite documentée — pas d'extensions C**

Aujourd'hui, on ne peut pas ajouter un module écrit en Rust ou en C. On définit une API simple pour brancher un module natif et l'utiliser avec `importer`. Les auteurs de paquets pourront aller plus vite sans attendre une version de Frython.

### 42 · Asynchrone complet + Thread générique

🟠 **Moyenne priorité** · 🛠️ **Effort : Très gros** · 📚 **Base : limites du README + feuille de route 1.1.0**

`asynchrone` et `attendre` existent, mais il manque une vraie boucle d'événements et une API `Thread` comme en Python. On termine l'asynchrone et on ajoute des threads génériques, en plus des fonctions natives `parallelisme`.

### 43 · Environnements isolés

🟢 **Confort** · 🛠️ **Effort : Gros** · 📚 **Base : feuille de route — écosystème des paquets**

`frython --env creer` crée un dossier de projet avec ses propres paquets. On peut travailler sur deux projets qui demandent des versions différentes sans mélanger les installations.

### 44 · Mode strict du transpileur

🟠 **Moyenne priorité** · 🛠️ **Effort : Moyen** · 📚 **Base : feuille de route 1.1.0 + constat du transpileur**

Un mode qui refuse le Python non traduit et liste les mots à traduire, plus un mode « parité vérifiée ». Le transpileur devient un outil sûr pour les projets existants.

> ✅ **On passe à 5.0.0 quand :** les binaires Linux et macOS et les paquets signés sont publiés, et la compatibilité avec les programmes 3.x est documentée.

---

## 🟡 Version 5.0.0 — Frython pour tous

![Photo : le coq Frython enseigne devant une classe d'enfants avec des ordinateurs](plan_assets/photo_5_0_0.jpg)

<span style="color:#c026d3">**Objectif :** faire de Frython un langage reconnu, enseigné, partagé et utilisé partout où le français a sa place dans le code.</span>

La dernière étape du plan dépasse le code : elle installe Frython dans les écoles, dans les éditeurs, dans les outils et dans la communauté. C'est la version de la mission française.

### 45 · Spécification officielle du langage

🟣 **Vision long terme** · 🛠️ **Effort : Gros** · 📚 **Base : vision + documentation à structurer**

Un document unique décrit toute la grammaire, le sens des mots-clés et une suite de tests de conformité. Les éditeurs, les IA et les autres implémentations peuvent s'y référer.

### 46 · Livre officiel « Apprendre avec Frython »

🟣 **Vision long terme** · 🛠️ **Effort : Gros** · 📚 **Base : mission + feuille de route**

Un manuel progressif en français, du premier `afficher` aux projets complets, en PDF et sur le site, avec corrigés. De quoi apprendre sans passer par l'anglais.

### 47 · Parcours enseignant + mode classe

🟣 **Vision long terme** · 🛠️ **Effort : Gros** · 📚 **Base : mission + mode sans fichiers**

Des fiches de cours, des exercices corrigés et un mode sûr sans accès aux fichiers pour les salles de classe. Les professeurs peuvent enseigner le code en français clé en main.

### 48 · Registre communautaire de paquets

🟣 **Vision long terme** · 🛠️ **Effort : Gros** · 📚 **Base : feuille de route — paquets et communauté**

Un vrai catalogue public : fiche par paquet, versions, téléchargements, modération et vérification automatique. Chacun peut partager un paquet en toute confiance.

### 49 · Reconnaissance GitHub Linguist + coloration

🟣 **Vision long terme** · 🛠️ **Effort : Moyen** · 📚 **Base : feuille de route 2.0.0 + rayonnement**

Faire reconnaître les fichiers `.fy` par GitHub (statistiques de langage, coloration) et fournir la coloration pour les principaux éditeurs. Frython apparaît enfin aux côtés des autres langages.

### 50 · Assistant IA officiel (serveur MCP)

🟣 **Vision long terme** · 🛠️ **Effort : Moyen** · 📚 **Base : force actuelle (`llms.txt`) + feuille de route IA**

Un petit serveur que les IA peuvent appeler pour vérifier, exécuter et corriger du Frython, en plus de `llms.txt`. Les assistants écrivent alors du code juste au lieu de deviner.

> ✅ **5.0.0 est prête quand :** la spécification, le livre, le mode classe et le registre sont publiés, et la communauté peut partager et enseigner Frython sans aide extérieure.

---

## 📋 La grande liste de contrôle des 50 idées

### 🔵 3.5.0 — Mémoire affinée (10 idées)

- [x] **1.** Chaînes plus légères — 🔴
- [x] **2.** Benchmark « textes » — 🔴
- [x] **3.** Un seul chef pour les listes — 🔴
- [x] **4.** Tests Rust des listes compactes — 🔴
- [x] **5.** `string_values` sans fuite — 🟠
- [x] **6.** Tableau des temps refait — 🟠
- [x] **7.** Un seul `fryfri` dans le binaire — 🔴
- [x] **8.** Ménage du code mort — 🟠
- [x] **9.** Test réel de `--update` — 🔴
- [x] **10.** CI « garde-fou » complète — 🔴

### 🟣 3.6.0 — Code rangé & tests béton (10 idées)

- [ ] **11.** Découper `extensions.rs` — 🔴
- [ ] **12.** Découper `ext_bytes.rs` et `ext_str.rs` — 🟠
- [ ] **13.** Table de méthodes unique — 🔴
- [ ] **14.** Vrai nœud `Match` dans le parser — 🟠
- [ ] **15.** Découper `fryfri.rs` — 🟠
- [ ] **16.** Fiche unique par paquet — 🔴
- [ ] **17.** 49 exemples testés — 🔴
- [ ] **18.** Un seul jeu de paquets officiels — 🟠
- [ ] **19.** Bouclier du dépôt de paquets — 🔴
- [ ] **20.** Tests de verrouillage des corrections — 🔴

### 🟠 3.7.0 — Parité au cordeau (8 idées)

- [ ] **21.** `variables_locales()` montre vraiment les locales — 🔴
- [ ] **22.** `repertoire(module)` liste le module — 🟠
- [ ] **23.** `chaines.encadrer` respecte la largeur — 🟠
- [ ] **24.** `octets("abc")` pareil partout — 🟠
- [ ] **25.** Parité natif ↔ transpileur — 🟠
- [ ] **26.** Erreurs qui guident — 🔴
- [ ] **27.** Aide CLI complète — 🟢
- [ ] **28.** Audit de parité continu — 🟠

### 🟢 3.8.0 — Boîte à outils du codeur (8 idées)

- [ ] **29.** `frython lint` — 🔴
- [ ] **30.** `frython format` — 🟠
- [ ] **31.** Débogueur intégré — 🟠
- [ ] **32.** Extension VS Code + LSP — 🔴
- [ ] **33.** Terrain de jeu web (WASM) — 🟢
- [ ] **34.** REPL confortable — 🟢
- [ ] **35.** `frython --profil` — 🟠
- [ ] **36.** Docs interactives en ligne — 🟢

### 🔴 4.0.0 — Le grand bond (8 idées)

- [ ] **37.** Listes de décimaux compactes — 🟠
- [ ] **38.** Palier flottant — 🟠
- [ ] **39.** Frython sur Linux et macOS — 🔴
- [ ] **40.** Paquets signés — 🔴
- [ ] **41.** API d'extensions natives — 🟢
- [ ] **42.** Asynchrone complet + Thread générique — 🟠
- [ ] **43.** Environnements isolés — 🟢
- [ ] **44.** Mode strict du transpileur — 🟠

### 🟡 5.0.0 — Frython pour tous (6 idées)

- [ ] **45.** Spécification officielle du langage — 🟣
- [ ] **46.** Livre officiel « Apprendre avec Frython » — 🟣
- [ ] **47.** Parcours enseignant + mode classe — 🟣
- [ ] **48.** Registre communautaire de paquets — 🟣
- [ ] **49.** Reconnaissance GitHub Linguist + coloration — 🟣
- [ ] **50.** Assistant IA officiel (serveur MCP) — 🟣

---

## 🧭 Règles des numéros de version

- **3.5.0 → 3.8.0** : le chiffre du milieu augmente. Ce sont des nouveautés et des corrections qui ne cassent pas les programmes existants.
- **4.0.0** : le premier chiffre augmente. C'est un grand changement (nouvelles plateformes, paquets signés, ruptures possibles). On documente comment passer de la 3.x à la 4.0.
- **5.0.0** : même principe, pour l'étape de maturité et de rayonnement.
- **3.5.1, 3.5.2…** : réservés aux corrections urgentes entre deux versions prévues.

**Rythme conseillé :** une version toutes les 3 à 5 semaines pour 3.5.0 à 3.8.0. Les grandes étapes 4.0.0 et 5.0.0 prennent plus de temps et se lancent seulement quand les précédentes sont stables.

---

## 📦 À chaque version, la même recette

- [ ] Tous les tests sont verts : Rust (`frython` et `fryfri`), 60 tests Python, 6 suites `.fy`, 49 exemples.
- [ ] Les 8 benchmarks (et le 9e « textes » dès la 3.5.0) sont relancés ; les chiffres du README et du site sont à jour.
- [ ] `README.md`, `documentation.md`, `UPDATE.md`, `llms.txt`, `llms-full.txt` et le site sont mis à jour.
- [ ] Le site est reconstruit et vérifié (les PDF légaux ne sont pas modifiés par erreur).
- [ ] L'installateur est testé : installation silencieuse, lancement de `frython --version` et `fryfri --version`, désinstallation propre.
- [ ] La release GitHub publie `frython.exe`, `fryfri.exe`, `Frython-Setup-<version>.exe` et `SHA256SUMS.txt`.
- [ ] Le journal des modifications est écrit en français simple, avec les mesures avant/après.

---

## 🔗 Sources de ce plan

- **Audit Frython 3.4.0** (21 décembre 2026, avant la release) — notes SPEC 8/10, DESIGN 7/10, CORRECTNESS 8/10, QUALITY 6/10.
- **Audit « notes et écarts »** (21 décembre 2026, avant la 2.3.0) — notes SPEC 7/10, DESIGN 6/10, CORRECTNESS 6/10, QUALITY 6/10.
- **Audit « fryfri et paquets »** (21 décembre 2026, après la 2.3.0) — notes SPEC 8/10, DESIGN 5/10, CORRECTNESS 6/10, QUALITY 5/10.
- **Audit Frython 2.4.0** (21 décembre 2026) — notes SPEC 6/10, DESIGN 5/10, CORRECTNESS 5/10, QUALITY 5/10.
- **Audit des fonctions françaises** (21 décembre 2026) — notes SPEC 7/10, DESIGN 5/10, CORRECTNESS 6/10, QUALITY 5/10.
- **Feuille de route historique** (`UPDATE.md`) et limites documentées dans le README.
- **Mesures du 21 décembre 2026** : benchmarks mémoire de Frython 3.4.0 contre CPython 3.14.3.

---

<div align="center">

**🐓 Frython — 50 idées pour que le français prenne toute sa place dans le code.**

*Plan rédigé le 22 décembre 2026 · images et graphiques dans `plan_assets/`.*

</div>
