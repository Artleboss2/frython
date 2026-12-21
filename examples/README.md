# Exemples Frython

Exécutez un exemple depuis la racine du dépôt pour que les paquets de `bibliotheque/` soient trouvés :

```bash
frython examples/bonjour_monde.fy
frython examples/geometrie_demo.fy
```

## Exemples sans saisie clavier

| Fichier | Sujet |
|---|---|
| `bonjour_monde.fy` | Premier programme et f-strings |
| `variables_types.fy` | Types, conversions et opérateurs |
| `conditions_boucles.fy` | Conditions, boucles et parcours |
| `fonctions_avancees.fy` | Arguments flexibles, fermetures, décorateurs |
| `collections_donnees.fy` | Listes, dictionnaires, ensembles, compréhensions |
| `poo_heritage.fy` | Classes, héritage et polymorphisme |
| `classes.fy` | Premiers pas en programmation orientée objet |
| `exceptions_demo.fy` | Erreurs, exceptions et assertions |
| `generateurs_demo.fy` | Générateurs paresseux avec `rendement` |
| `blocs_avec_demo.fy` | Blocs `avec`, gestionnaires de contexte et fichiers |
| `asynchrone_demo.fy` | Coroutines `asynchrone` / `attendre` |
| `metaprogrammation_demo.fy` | `eval`, `exec` et formatage avancé |
| `avance.fy` | Décorateurs, mémoïsation et compréhensions |
| `vitrine.fy` | Tour d'horizon du langage |
| `fibonacci.fy` | Suite de Fibonacci |
| `algorithmes_tri.fy` | Tris classiques comparés |
| `analyse_texte.fy` | Analyse de texte sans bibliothèque |
| `statistiques.fy` | Statistiques et histogramme ASCII |
| `art_ascii.fy` | Dessin et art ASCII |
| `modules_natifs.fy` | Modules natifs Rust |
| `regex_demo.fy` | Expressions régulières natives |
| `empreintes_demo.fy` | SHA-256 et hachage parallèle de fichiers |
| `images_demo.fy` | Images PPM : gris, flou, contours |
| `journal_analyse_demo.fy` | Analyse d'un journal HTTP avec threads |
| `fichiers_demo.fy` | Parcours et manipulation de fichiers |
| `analyse_texte_fichier.fy` | Analyse d'un fichier texte |
| `morpion_demo.fy` | Simulation de parties de morpion |
| `sudoku_verification.fy` | Vérification d'une grille de Sudoku |
| `jeu_de_la_vie.fy` | Jeu de la vie de Conway (planeur) |
| `labyrinthe_bfs.fy` | Plus court chemin par parcours en largeur |
| `analyse_resultats.fy` | Résultats scolaires et pourcentages |
| `geometrie_demo.fy` | Géométrie plane, solides et angles |
| `probabilites_demo.fy` | Combinatoire et statistiques |
| `chaines_demo.fy` | Analyse et transformation de chaînes |
| `structures_demo.fy` | Pile, file et liste chaînée |
| `algorithmes_demo.fy` | Tris, recherches et arithmétique |
| `fractions_demo.fy` | Fractions exactes |
| `csv_demo.fy` | Lecture et écriture CSV |
| `dates_demo.fy` | Calendrier et calculs de dates |
| `validation_demo.fy` | Validation d'e-mails, nombres et mots de passe |
| `markdown_demo.fy` | Conversion Markdown en HTML |
| `unites_demo.fy` | Conversions d'unités |
| `pourcentages_demo.fy` | Remises, taxes, intérêts et prêts |

## Exemples interactifs

Ces exemples demandent des saisies au clavier : `calculatrice.fy`, `carnet_contacts.fy`,
`devine_nombre.fy`, `pendu.fy`, `rpg.fy` et `todo.fy`.

## Paquets utilisés

Les exemples `*_demo.fy` et `analyse_resultats.fy` utilisent les paquets officiels de
[`bibliotheque/`](../bibliotheque/). Lancez-les depuis la racine du dépôt ou installez
le paquet avec `frython --ajouter-paquet bibliotheque/<nom>`.
