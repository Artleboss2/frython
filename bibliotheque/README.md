# Bibliothèque officielle Frython

Paquets `.fy` officiels livrés avec Frython. Chaque paquet est un dossier contenant
`__init__.fy` ; il s'importe directement avec `importer <nom>` depuis la racine du dépôt
ou après installation :

Ces paquets sont aussi publiés dans le dépôt [`Artleboss2/fryfri`](https://github.com/Artleboss2/fryfri)
et s'installent avec `fryfri --installer <nom>` (version communautaire de `csv_simple` :
sans les fonctions d'accès aux fichiers, pour respecter la politique de sécurité de `fryfri`).

```bash
fryfri --installer geometrie
fryfri --installer dates
```

Installation locale depuis ce dépôt :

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
