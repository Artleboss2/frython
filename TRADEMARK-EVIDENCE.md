# Preuves datées d'utilisation de la marque Frython™

Ce registre conserve des preuves datées de l'utilisation publique du nom et du logo **Frython™** par le projet, en complément de [`TRADEMARK.md`](TRADEMARK.md). Au Canada, l'utilisation publique et continue d'un signe peut fonder des droits sur une marque de commerce non enregistrée dans la région ou le milieu où le projet est connu. Les captures et journaux bruts sont classés par date dans [`trademark-evidence/`](trademark-evidence/).

> Les preuves ci-dessous sont des instantanés conservés dans le dépôt. Les dates GitHub (commits, tags et releases) et les captures horodatées du site et du dépôt servent de repères vérifiables. Ce registre doit être complété à chaque nouvelle version publiée.

## Chronologie des publications et versions

| Date (UTC / Québec) | Événement | Version | Référence vérifiable |
|---|---|---|---|
| 2026-12-19 | Création du dépôt GitHub public `Artleboss2/frython` et premiers commits publics | — | commit initial `dc2fcc6` ; dépôt <https://github.com/Artleboss2/frython> |
| 2026-12-19 | Première version native publiée (langage Rust, mode rapide, modules natifs) | v2.0.0 | tag `v2.0.0` (`b939006`) ; release GitHub du 2026-12-19T21:41:30Z |
| 2026-12-19 | Publication de la documentation, du site et des benchmarks comparatifs | v2.1.0 | tag `v2.1.0` (`860fed7`) ; release du 2026-12-19T22:26:51Z |
| 2026-12-19 | Mise à jour correctif et documentation | v2.1.1 | tag `v2.1.1` (`c60aed4`) ; release du 2026-12-19T22:42:23Z |
| 2026-12-19 | Publication de la version 2.2 | v2.2.0 | tag `v2.2.0` (`8fa5729`) ; release du 2026-12-19T23:56:18Z |
| 2026-12-19 (tag) / 2026-12-20 (release) | Version stable 2.2.1, site officiel en ligne, documents légaux PDF | v2.2.1 | tag `v2.2.1` (`462c0f0`, commit daté du 2026-12-19) ; release GitHub publiée le 2026-12-20T00:21:42Z |
| 2026-12-20 | Adoption publique du symbole ™ (« Frython™ »), publication de `TRADEMARK.md`, des preuves datées et mise à jour du site et des pages légales | site / dépôt | ce fichier ; `trademark-evidence/2026-12-20/` ; commits sur `main` et site en ligne <https://frython.vercel.app/> |
| 2026-12-20 | Publication de Frython™ 2.3.0 (générateurs, blocs `avec`, coroutines, `eval`/`exec`, `.format()`, imports `.py` et packages namespace), installateur Windows et mise à jour du site | v2.3.0 | tag `v2.3.0` (commit `3513ce6`) ; release GitHub publiée le 2026-12-20T18:57:54Z |
| 2026-12-21 | Publication de Frython™ 2.4.0 (`frython --install NOM` sans `.fy`, 10 nouveaux paquets 100 % Frython, `fryfri.exe` publié), installateur Windows et mise à jour du site | v2.4.0 | tag `v2.4.0` (commit `14a917c`) ; release GitHub publiée le 2026-12-21T21:43:28Z |
| 2026-12-21 | Publication de Frython™ 3.4.0 (optimisations mémoire : listes d'entiers et de booléens compactes, valeurs de 16 octets, tri en place), installateur Windows et mise à jour du site | v3.4.0 | tag `v3.4.0` (commit `2f8b89e`) ; release GitHub publiée le 2026-12-21T22:25:57Z |
| 2026-12-26 (UTC) / 2026-12-25 (Québec) | Publication de Frython™ 3.5.0 (mémoire affinée : textes `Rc<Box<str>>`, benchmark texte, listes compactes unifiées, CI garde-fou), installateur Windows et mise à jour du site | v3.5.0 | tag `v3.5.0` ; release GitHub publiée le 2026-12-26T00:48:11Z <https://github.com/Artleboss2/frython/releases/tag/v3.5.0> |
| 2026-12-26 | Publication de Frython™ 3.5.1 (téléchargeur natif WinHTTP avec reprise et segments parallèles, mise à jour de `frython.exe` et `fryfri.exe`, secours automatique de `fryfri.exe`), installateur Windows et mise à jour du site | v3.5.1 | tag `v3.5.1` (commit `80a6b78`) ; release GitHub publiée le 2026-12-26T17:55:19Z <https://github.com/Artleboss2/frython/releases/tag/v3.5.1> |

## Preuves conservées — 20 décembre 2026

Dossier : [`trademark-evidence/2026-12-20/`](trademark-evidence/2026-12-20/)

| Fichier | Contenu | Source |
|---|---|---|
| `site-accueil.png` | Capture du site officiel `https://frython.vercel.app/` avant l'ajout du symbole ™ (preuve d'utilisation antérieure du nom et du logo) | Chrome headless, 2026-12-20 |
| `site-accueil-tm.png` | Capture locale du site reconstruit après ajout de « Frython™ » | `site/build_site.py` + Chrome headless, 2026-12-20 |
| `site-marques.png` | Capture de la page locale reconstruite « Politique de marque Frython™ » (prise sur `127.0.0.1` avant publication en ligne) avec le lien vers `TRADEMARK.md` | `docs/legal/trademarks/index.html` |
| `github-depot.png` | Capture de la page publique du dépôt GitHub `Artleboss2/frython` avant la publication du symbole ™ | Chrome headless, 2026-12-20 |
| `site-accueil-live-230.png` | Capture du site officiel en ligne après déploiement : « Frython™ 2.3.0 · stable · 20 décembre 2026 », en-tête Frython™, statistiques 186× / 40× / 8 sur 8 | <https://frython.vercel.app/>, Chrome headless, 2026-12-20 |
| `github-depot-tm.png` | Capture du dépôt public après publication : fichiers `TRADEMARK.md` et `TRADEMARK-EVIDENCE.md`, dossier `trademark-evidence/2026-12-20/`, release « Frython™ 2.3.0 » et README Frython™ 2.3 | <https://github.com/Artleboss2/frython>, Chrome headless, 2026-12-20 |
| `github-release-230.png` | Capture de la page de la release v2.3.0 : titre Frython™ 2.3.0, tag, commit `3513ce6`, notes et empreintes des fichiers | <https://github.com/Artleboss2/frython/releases/tag/v2.3.0>, Chrome headless, 2026-12-20 |
| `journal-verifications.txt` | Sortie horodatée : date UTC, commits, tags, releases GitHub, empreintes SHA-256 des captures et vérifications textuelles | généré par `site/generer_preuves_marque.py` le 2026-12-20 |

## Comment maintenir ces preuves

1. À chaque nouvelle version publiée (release GitHub), ajouter une ligne au tableau ci-dessus avec la date, le numéro de version, le tag et le lien de la release.
2. Créer un dossier daté `trademark-evidence/AAAA-MM-JJ/` et y capturer le site officiel, la page du dépôt GitHub et, si disponible, la page « Politique de marque ».
3. Enregistrer la date et l'heure UTC, les empreintes SHA-256 des captures et les références de commits avec `python site/generer_preuves_marque.py AAAA-MM-JJ` (script versionné dans `site/`).
4. Ne pas supprimer les anciennes preuves : elles documentent l'utilisation continue et antérieure du signe.
5. Mettre à jour la section « Preuves conservées » de ce fichier.

*Ces informations sont fournies à titre documentaire et ne constituent pas un avis juridique.*
