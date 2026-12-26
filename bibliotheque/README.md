# Bibliothèque officielle Frython

Paquets `.fy` officiels livrés avec Frython. Chaque paquet est un dossier contenant
`__init__.fy` ; il s'importe directement avec `importer <nom>` depuis la racine du dépôt
ou après installation :

Ces paquets sont aussi publiés dans le dépôt [`Artleboss2/fryfri`](https://github.com/Artleboss2/fryfri)
et s'installent avec `frython --install <nom>` — **nom sans `.fy`** — (version communautaire de `csv_simple` :
sans les fonctions d'accès aux fichiers, pour respecter la politique de sécurité de `fryfri`).
Le dépôt `fryfri` contient aussi 65 paquets 100 % Frython (aucun appel Python) :
les 10 paquets ajoutés en 2.4.0 (`analyseur_html`, `barre_progression`, `chemins`, `configuration`, `couleurs_terminal`,
`donnees_json`, `tableau_texte`, `texte_emballage`, `texte_yaml`, `videos`), 15 paquets inspirés de bibliothèques Python : `analyse_numerique`, `analyse_reseau`, `apprentissage`, `arguments_cli`, `chiffrement`, `donnees_fictives`, `gabarits`, `graphes`, `graphiques_texte`, `liens_web`, `matrices`, `processeur`, `requetes_sql`, `schemas`, `tableaux_donnees`, 6 paquets utilitaires : `cache_lru`, `version_semantique`, `diff_texte`, `suggestions`, `planificateur` et `etats`, puis 30 nouveaux paquets inspirés de bibliothèques Python : `affichage_joli`, `arbre_prefixes`, `automate_mots`, `bissection`, `chemins_json`, `collections_triees`, `compression`, `compteurs`, `diff_donnees`, `encodage_texte`, `file_double`, `filtres_probabilistes`, `fonctionnels`, `formats_humains`, `formules`, `hasard`, `iterateurs`, `jetons`, `journal`, `jours_feries`, `motifs_noms`, `nombres_decimaux`, `nombres_lettres`, `similarite`, `structure_binaire`, `tableau_bits`, `tas`, `telephones`, `texte_toml` et `xml_simple`, puis 4 paquets inspirés de bibliothèques Python marqués non officiels (écrits par Artleboss2, sans affiliation avec les projets officiels) : `langgraph`, `pytorch`, `scikit_learn` et `transformers`.

```bash
frython --install geometrie
frython --install dates
```

Installation locale depuis ce dépôt (fichier ou dossier, sans passer par le dépôt distant) :

```bash
frython --ajouter-paquet bibliotheque/geometrie
frython --ajouter-paquet bibliotheque/dates
frython --paquets
```

| Paquet | Contenu | Sous-modules |
|---|---|---|
| `statistiques` | `moyenne`, `maximum`, `minimum`, `etendue`, `normaliser` | — |
| `geometrie` | Aires et périmètres, volumes, angles et conversions | `plan`, `solides`, `angles` |
| `probabilites` | Factorielle, arrangements, combinaisons, statistiques descriptives, espérance | `combinatoire`, `statistiques_desc` |
| `chaines` | Analyse et transformation de textes (accents, slug, camel/snake case) | `analyse`, `transformation` |
| `structures` | `Pile`, `File`, `ListeChainee` et `Noeud` | `pile`, `file`, `liste_chainee` |
| `algorithmes` | Tris, recherches, PGCD/PPCM, primalité, crible, diviseurs, Fibonacci | `tris`, `recherche`, `nombres` |
| `fractions` | Arithmétique exacte sur des fractions `(numérateur, dénominateur)` | `operations` |
| `csv_simple` | Lecture et écriture CSV avec guillemets et séparateur personnalisé | — |
| `dates` | Calendrier grégorien, jour de semaine, formatage, ajout de jours, âge | `calendrier`, `formatage` |
| `validation` | E-mails, entiers, décimaux, identifiants, codes postaux, mots de passe | `regles` |
| `markdown_simple` | Markdown simple vers HTML avec échappement | — |
| `unites` | Températures, longueurs, masses, volumes et vitesses | `conversions`, `vitesse` |
| `pourcentages` | Remises, augmentations, variations, taxes, intérêts et prêts | `proportions`, `finance` |

## Exemples d'utilisation

```python
importer geometrie
importer dates

afficher(geometrie.aire_cercle(3))
afficher(dates.formater_date(2026, 12, 21))
```

Les exemples `*_demo.fy` de [`examples/`](../examples/) montrent chaque paquet en situation.
Les tests des paquets se trouvent dans [`tests_natif/test_bibliotheque.fy`](../tests_natif/test_bibliotheque.fy) :

```bash
frython tests_natif/test_bibliotheque.fy
```
