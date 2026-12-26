# -*- coding: utf-8 -*-
"""Pages Packages, Communauté et Blog."""
import json
from site_core import (
    SITE, VERSION, DATE_FR, REPO, ISSUES, DISCUSSIONS, SPONSORS, SPONSOR_BUTTON, RELEASES, RELEASE_TAG, code_block, callout, table, icon,
    EMAIL_CONTACT, EMAIL_SUPPORT, EMAIL_SECURITY,
    e, layout, page_hero, toc_nav, write, asset_rev,
)
from contenu_blog import ARTICLES, CATEGORIES, CHANGELOG, FEATURED
from search_index import add, strip_html, excerpt

REPORT_URL = ISSUES + "/new"
NB_MODULES_NATIFS = 5

# ---------------------------------------------------------------------------
# Packages
# ---------------------------------------------------------------------------
PACKAGES = [
    {
        "id": "statistiques",
        "name": "statistiques",
        "version": VERSION,
        "badge": "Vérifié · paquet officiel",
        "icon": "st",
        "category": "data",
        "license": "MIT",
        "downloads": "Inclus dans Frython",
        "updated": "21 déc. 2026",
        "summary": "Fonctions statistiques de base : moyenne, maximum, minimum, étendue et normalisation d'une liste de nombres.",
        "search": "statistiques moyenne maximum minimum etendue normaliser data paquet officiel statistiques.fy",
        "status": "Paquet officiel livré avec l'installateur Windows et la bibliothèque (dossier __init__.fy).",
        "install": "# Déjà livré avec l'installateur (dossier bibliotheque/statistiques)\n# Pour l'installer depuis les sources :\nfrython --ajouter-paquet .\\bibliotheque\\statistiques",
        "api": "moyenne(valeurs), maximum(valeurs), minimum(valeurs), etendue(valeurs), normaliser(valeurs) — Les fonctions renvoient 0 ou Rien sur une liste vide lorsque c'est pertinent.",
        "readme": [
            "Paquet d'exemple fourni avec Frython pour illustrer les modules utilisateur en français.",
            "Un paquet est un dossier contenant __init__.fy ; il s'importe avec <code>importer statistiques</code>.",
            "Exemple : <code>afficher(statistiques.moyenne([2, 4, 6]))</code> affiche 4.",
            "Fonctions : <code>moyenne</code>, <code>maximum</code>, <code>minimum</code>, <code>etendue</code>, <code>normaliser</code>.",
        ],
        "deps": "Aucune dépendance externe — paquet .fy autonome (dossier avec __init__.fy).",
        "history": [
            "2.2.1 (20 déc. 2026) — livré dans l'installateur Windows et la bibliothèque, sans changement d'API.",
            "2.2.0 (19 déc. 2026) — ajout du paquet d'exemple statistiques avec le système de paquets .fy.",
        ],
    },
    {
        "id": "regex",
        "name": "regex",
        "version": VERSION,
        "badge": "Vérifié · module natif",
        "icon": "re",
        "category": "data cli",
        "license": "MIT",
        "downloads": "Intégré (0 Ko à installer)",
        "updated": "20 déc. 2026",
        "summary": "Moteur d'expressions régulières natif en Rust : compiler, chercher, correspondre, trouver_tous, remplacer, diviser. UTF-8 et accents pris en charge.",
        "search": "regex re expressions régulières regex compiler chercher correspond trouver_tous remplacer diviser utf-8 accents data",
        "status": "Module natif intégré à frython.exe — aucune installation requise.",
        "install": "importer regex\n\nm = regex.compiler(\"(\\\\d+)-(\\\\d+)\")\nafficher(m.chercher(\"bloc 12-34\"))",
        "api": "compiler(motif), chercher(motif, texte), correspond(motif, texte), trouver_tous(motif, texte), remplacer(motif, texte, remplacement), diviser(motif, texte). Objets regex : .chercher(), .correspond(), .trouver_tous(), .remplacer(), .diviser(), propriétés .motif et .groupes. Alias : re, expressions.",
        "readme": [
            "Syntaxe : littéraux, <code>.</code>, classes <code>[a-z]</code>/<code>[^…]</code>, <code>\\d \\D \\w \\W \\s \\S \\b \\B</code>, ancres <code>^ $</code>, groupes <code>(…)</code> et <code>(?:…)</code> (15 captures max), alternatives <code>|</code>, quantificateurs <code>* + ? {m,n}</code> gourmands ou paresseux.",
            "Les remplacements acceptent <code>$0</code>, <code>$1</code>, <code>$2</code>… et <code>$$</code> pour un dollar littéral ; les références multi-chiffres comme <code>$10</code> fonctionnent depuis la 2.2.1.",
            "Depuis la 2.2.1, le texte non ASCII est traité par caractères : <code>regex.chercher(\".\", \"é\")</code> renvoie <code>\"é\"</code>.",
            "Les groupes nommés de type <code>(?P&lt;nom&gt;…)</code> ne sont pas pris en charge.",
        ],
        "deps": "Aucune — module Rust compilé dans le binaire Frython.",
        "history": [
            "2.2.1 (20 déc. 2026) — regex UTF-8 (accents, classes, \\b), remplacements $10, propriétés .motif et .groupes.",
            "2.2.0 (19 déc. 2026) — introduction du moteur regex natif en Rust.",
        ],
    },
    {
        "id": "empreintes",
        "name": "empreintes",
        "version": VERSION,
        "badge": "Vérifié · module natif",
        "icon": "em",
        "category": "crypto cli",
        "license": "MIT",
        "downloads": "Intégré (0 Ko à installer)",
        "updated": "20 déc. 2026",
        "summary": "SHA-256 natif (FIPS 180-4) pour les chaînes et les fichiers lus en flux. Alias : hashlib, sha, crypto.",
        "search": "empreintes hashlib sha crypto sha256 sha256_fichier hash empreinte fichier flux crypto",
        "status": "Module natif intégré à frython.exe — aucune installation requise.",
        "install": "importer empreintes\nafficher(empreintes.sha256(\"abc\"))\n# ba7816bf...20015ad\n\nde empreintes importer sha256_fichier",
        "api": "sha256(texte) → 64 caractères hexadécimaux ; sha256_fichier(chemin) → SHA-256 d'un fichier lu en flux. Alias du module : hashlib, sha, crypto.",
        "readme": [
            "Implémentation SHA-256 native en Rust, conforme FIPS 180-4, sans dépendance externe.",
            "<code>sha256(texte)</code> renvoie une chaîne hexadécimale minuscule de 64 caractères.",
            "<code>sha256_fichier(chemin)</code> lit le fichier en flux, adapté aux gros volumes.",
            "Pour hacher 50 000 fichiers en parallèle, combinez-le avec <code>parallelisme.empreintes_fichiers</code>.",
        ],
        "deps": "Aucune — module Rust intégré au binaire Frython.",
        "history": [
            "2.2.1 (20 déc. 2026) — version alignée sur Frython 2.2.1.",
            "2.2.0 (19 déc. 2026) — introduction de empreintes et du hachage en flux.",
        ],
    },
    {
        "id": "fichiers",
        "name": "fichiers",
        "version": VERSION,
        "badge": "Vérifié · module natif",
        "icon": "fi",
        "category": "cli data",
        "license": "MIT",
        "downloads": "Intégré (0 Ko à installer)",
        "updated": "20 déc. 2026",
        "summary": "Parcours récursif, lecture et écriture de texte, création de dossiers, chemins et dossier temporaire. Alias : os, fs.",
        "search": "fichiers os fs parcourir lister existe taille nom extension lire_texte ecrire_texte creer_dossier effacer joindre dossier_parent dossier_temporaire",
        "status": "Module natif intégré à frython.exe — aucune installation requise.",
        "install": "importer fichiers\n\nphotos = [c pour c dans fichiers.parcourir(\"photos\") si fichiers.extension(c) == \"ppm\"]",
        "api": "parcourir(dossier), lister(dossier), existe(chemin), taille(chemin), nom(chemin), extension(chemin), lire_texte(chemin), ecrire_texte(chemin, texte), creer_dossier(chemin), effacer(chemin), joindre(a, b), dossier_parent(chemin), dossier_temporaire(). Alias : os, fs.",
        "readme": [
            "<code>parcourir(dossier)</code> renvoie la liste triée de tous les fichiers, récursivement, sans suivre les liens symboliques de dossiers.",
            "<code>lister(dossier)</code> renvoie les noms triés du dossier ; <code>effacer</code> accepte un fichier ou un dossier et ne produit pas d'erreur s'il n'existe pas.",
            "Pour lire un fichier ligne par ligne, utilisez aussi <code>f = ouvrir(\"acces.log\")</code> puis <code>pour ligne dans f:</code>, avec <code>lire_lignes</code> disponible depuis la 2.2.1.",
            "Fonctions natives conçues pour les scripts d'automatisation et les gros travaux (parcours de 50 000 fichiers, lots d'images).",
        ],
        "deps": "Aucune — module Rust intégré au binaire Frython.",
        "history": [
            "2.2.1 (20 déc. 2026) — lire_lignes disponible sur les fichiers ; version alignée.",
            "2.2.0 (19 déc. 2026) — introduction du module fichiers natif.",
        ],
    },
    {
        "id": "image",
        "name": "image",
        "version": VERSION,
        "badge": "Vérifié · module natif",
        "icon": "im",
        "category": "data",
        "license": "MIT",
        "downloads": "Intégré (0 Ko à installer)",
        "updated": "20 déc. 2026",
        "summary": "Lecture et écriture d'images PPM (P3/P6), niveaux de gris, flou boîte 3×3 et contours de Sobel, pixel par pixel, en Rust.",
        "search": "image images ppm charger enregistrer largeur hauteur niveaux_gris gris flou contours appliquer sobel pixel",
        "status": "Module natif intégré à frython.exe — aucune installation requise.",
        "install": "importer image\n\nimg = image.charger(\"photo.ppm\")\nimage.enregistrer(image.niveaux_gris(img), \"photo_gris.ppm\")",
        "api": "charger(chemin), enregistrer(image, chemin), largeur(image), hauteur(image), niveaux_gris(image) (alias gris), flou(image) (boîte 3×3), contours(image) (Sobel sur luminance), appliquer(image, \"gris\" | \"flou\" | \"contours\"). Méthodes : .largeur(), .hauteur(), .gris(), .flou(), .contours(), .enregistrer(chemin). Alias : images.",
        "readme": [
            "Formats pris en charge : PPM P3 (texte) et P6 (binaire, maxval 255) ; depuis la 2.2.1, les en-têtes P6 avec fins de ligne CRLF sont lus correctement.",
            "Filtres fournis : niveaux de gris, flou boîte 3×3, contours de Sobel sur luminance.",
            "Pour traiter un dossier entier sur tous les cœurs, utilisez <code>parallelisme.traiter_images(chemins, filtre, dossier_sortie)</code>.",
            "Aucune dépendance à une bibliothèque d'images externe : tout est implémenté en Rust dans le binaire.",
        ],
        "deps": "Aucune — module Rust intégré au binaire Frython. Le traitement par lot peut utiliser parallelisme.",
        "history": [
            "2.2.1 (20 déc. 2026) — lecture PPM P6 avec en-tête CRLF, version alignée.",
            "2.2.0 (19 déc. 2026) — introduction du module image natif (PPM, gris, flou, contours).",
        ],
    },
    {
        "id": "parallelisme",
        "name": "parallelisme",
        "version": VERSION,
        "badge": "Vérifié · module natif",
        "icon": "pa",
        "category": "cli data",
        "license": "MIT",
        "downloads": "Intégré (0 Ko à installer)",
        "updated": "20 déc. 2026",
        "summary": "Threads natifs Rust sans GIL : analyse de journaux, SHA-256 de fichiers et traitement d'images par lot sur tous les cœurs. Alias : threading, threads, parallel, multiprocessing.",
        "search": "parallelisme threading threads parallel multiprocessing nb_coeurs empreintes_fichiers analyser_journal traiter_images threads gIL concurrence",
        "status": "Module natif intégré à frython.exe — aucune installation requise.",
        "install": "importer parallelisme\n\nresultat = parallelisme.analyser_journal(\"acces.log\", motif, 1, 2, 404)\nafficher(resultat[\"lignes\"], resultat[\"erreurs\"])",
        "api": "nb_coeurs(), empreintes_fichiers(chemins) → dictionnaire chemin → SHA-256 ; analyser_journal(chemin, motif, groupe_ip=1, groupe_statut=4, statut_cible=404) → dictionnaire {lignes, erreurs, ips, top, threads} ; traiter_images(chemins, filtre, dossier_sortie) → nombre d'images traitées. Alias : threading, threads, parallel, multiprocessing.",
        "readme": [
            "Threads natifs via <code>std::thread::scope</code> de Rust, sans GIL : les cœurs travaillent réellement en parallèle.",
            "<code>analyser_journal</code> applique un motif regex (groupes de capture numérotés) sur un fichier volumineux ; <code>top</code> contient les tuples <code>(ip, nombre)</code> triés par nombre décroissant puis IP.",
            "Il n'existe pas d'API <code>Thread</code> générique : le multithread passe par ces fonctions natives.",
            "Aucun ramasse-miettes : les valeurs sont libérées de façon déterministe.",
        ],
        "deps": "Aucune — module Rust intégré ; coopère avec regex, empreintes, fichiers et image.",
        "history": [
            "2.2.1 (20 déc. 2026) — version alignée ; documentation des limites précisée.",
            "2.2.0 (19 déc. 2026) — introduction de parallelisme (journal, images, empreintes parallèles).",
        ],
    },
]

PAQUETS_BIBLIOTHEQUE = [
    ("geometrie", "ge", "data",
     "Aires et périmètres, volumes des solides et conversions d'angles.",
     "aire_rectangle, perimetre_rectangle, aire_carre, aire_triangle, aire_cercle, perimetre_cercle, aire_trapeze, distance, pythagore, volume_cube, volume_sphere, volume_cylindre, volume_cone, degres_vers_radians, radians_vers_degres, normaliser_angle. Sous-modules : plan, solides, angles.",
     ["<code>importer geometrie</code> donne accès à la géométrie plane, aux solides et aux angles.",
      "Fonctions principales : <code>aire_cercle</code>, <code>perimetre_rectangle</code>, <code>pythagore</code>, <code>volume_sphere</code>, <code>normaliser_angle</code>.",
      "Exemple complet : <code>examples/geometrie_demo.fy</code> ; tests : <code>tests_natif/test_bibliotheque.fy</code>."],
     "geometrie aire perimetre cercle rectangle triangle trapeze distance pythagore volume cube sphere cylindre cone angle radians degres plan solides"),
    ("probabilites", "pb", "data",
     "Combinatoire (factorielle, arrangements, combinaisons) et statistiques descriptives.",
     "factorielle, permutations, arrangements, combinaisons, triangle_pascal, moyenne, mediane, variance, ecart_type, quantile, frequences, esperance, mode. Sous-modules : combinatoire, statistiques_desc.",
     ["<code>probabilites.combinaisons(5, 2)</code> renvoie 10 et <code>triangle_pascal(4)</code> les cinq premières lignes du triangle.",
      "Statistiques : moyenne, médiane, variance (population ou échantillon), écart-type, quantiles, fréquences, mode et espérance.",
      "Exemple : <code>examples/probabilites_demo.fy</code>."],
     "probabilites combinatoire factorielle arrangements combinaisons pascal moyenne mediane variance ecart_type quantile frequences esperance mode"),
    ("chaines", "ch", "cli data",
     "Analyse et transformation de textes : palindrome, fréquences, accents, slug, camel et snake case.",
     "inverser, est_palindrome, compter_mots, compter_voyelles, compter_consonnes, frequences_lettres, mot_le_plus_long, sigle, normaliser_espaces, sans_accents, slugifier, camel_case, serpent_case, repeter, tronquer, censurer, encadrer. Sous-modules : analyse, transformation.",
     ["<code>chaines.slugifier(\"Déjà vu, l'été !\")</code> renvoie <code>deja-vu-l-ete</code>.",
      "Fonctions d'analyse : palindrome, comptage de mots, de voyelles et de consonnes, fréquences des lettres, sigle.",
      "Utile pour les titres, noms de fichiers, URL et nettoyage de données texte."],
     "chaines texte palindrome voyelles consonnes frequences accents slug camel snake case tronquer censurer encadrer"),
    ("structures", "sd", "cli",
     "Structures de données classiques : Pile (LIFO), File (FIFO), Noeud et ListeChainee.",
     "Pile (empiler, depiler, sommet, est_vide, taille, vider, vers_liste), File (enfiler, defiler, tete, est_vide, taille, vider, vers_liste), Noeud, ListeChainee (ajouter, ajouter_fin, contient, retirer, inverser, vers_liste, longueur). Sous-modules : pile, file, liste_chainee.",
     ["<code>Pile</code> et <code>File</code> sont des classes prêtes à l'emploi, avec <code>tete()</code> et <code>sommet()</code> pour consulter sans retirer.",
      "<code>ListeChainee</code> gère l'ajout en tête ou en fin, la recherche, le retrait et l'inversion sur place.",
      "Exemple : <code>examples/structures_demo.fy</code> (vérification de parenthèses, file d'attente, liste chaînée)."],
     "structures pile file lifo fifo liste chainee noeud empiler depiler enfiler defiler sommet tete"),
    ("algorithmes", "al", "cli data",
     "Tris, recherches et arithmétique : fusion, rapide, dichotomie, PGCD, PPCM, primalité et crible.",
     "tri_insertion, tri_bulles, tri_selection, tri_fusion, tri_rapide, recherche_lineaire, recherche_dichotomique, compter_occurrences, sous_tableau_maximum, pgcd, ppcm, est_premier, crible_eratosthene, decomposition_premiers, diviseurs, suite_fibonacci. Sous-modules : tris, recherche, nombres.",
     ["Cinq tris classiques, recherche linéaire et dichotomique, somme maximale de sous-tableau (Kadane).",
      "Arithmétique : PGCD, PPCM, test de primalité, crible d'Ératosthène, décomposition en facteurs premiers et diviseurs.",
      "Exemple : <code>examples/algorithmes_demo.fy</code>."],
     "algorithmes tri insertion bulles selection fusion rapide recherche dichotomique pgcd ppcm premier crible diviseurs fibonacci"),
    ("fractions", "fr", "data",
     "Arithmétique exacte sur des fractions (numérateur, dénominateur) simplifiées automatiquement.",
     "simplifier, additionner, soustraire, multiplier, diviser, opposer, inverser, comparer, est_egale, vers_decimal, vers_chaine. Sous-module : operations.",
     ["Les fractions sont des couples <code>(numérateur, dénominateur)</code> ; chaque opération renvoie une fraction simplifiée.",
      "Exemple : <code>fractions.additionner((1, 2), (1, 3))</code> renvoie <code>(5, 6)</code>.",
      "Exemple complet : <code>examples/fractions_demo.fy</code>."],
     "fractions simplifier additionner soustraire multiplier diviser comparer decimal rationnel"),
    ("csv_simple", "cs", "data cli",
     "Lecture et écriture CSV avec champs entre guillemets, guillemets doublés et séparateur personnalisé.",
     "decouper_ligne, analyser_texte, vers_csv, dicts_vers_csv, lire_fichier, ecrire_fichier, ecrire_dicts, echapper_champ.",
     ["<code>analyser_texte</code> renvoie une liste de dictionnaires (avec en-tête) ou de listes (sans en-tête).",
      "Gère les champs contenant le séparateur, des guillemets ou des retours à la ligne.",
      "Exemple : <code>examples/csv_demo.fy</code>."],
     "csv simple guillemets separateur analyser ecrire lire fichier dictionnaire tableur"),
    ("dates", "da", "cli data",
     "Calendrier grégorien : année bissextile, jour de la semaine, formatage, ajout de jours et âge.",
     "est_bissextile, jours_dans_mois, valider_date, nom_mois, jour_semaine, nom_jour, est_weekend, jour_de_l_annee, jours_depuis_origine, formater_date, formater_iso, analyser_iso, ajouter_jours, difference_jours, age. Sous-modules : calendrier, formatage.",
     ["<code>dates.formater_date(2026, 12, 21)</code> affiche <code>21 décembre 2026</code> et <code>formater_iso</code> donne <code>2026-12-21</code>.",
      "<code>jour_semaine</code> (0 = dimanche) et <code>nom_jour</code> calculent le jour de la semaine sans dépendance.",
      "Exemple complet : <code>examples/dates_demo.fy</code>."],
     "dates calendrier bissextile mois jour semaine week-end format iso ajouter jours difference age"),
    ("validation", "va", "tests cli",
     "Validation d'e-mails, nombres, identifiants, codes postaux canadiens, téléphones, URL et mots de passe.",
     "est_email, est_entier, est_decimal, est_identifiant, est_code_postal_canadien, est_telephone, est_url_http, extraire_chiffres, nettoyer_entier, evaluer_mot_de_passe, mot_de_passe_solide. Sous-module : regles.",
     ["S'appuie sur le moteur regex natif en Rust, sans dépendance externe.",
      "<code>evaluer_mot_de_passe</code> note la robustesse sur 5 critères (longueur, minuscule, majuscule, chiffre, caractère spécial).",
      "Exemple : <code>examples/validation_demo.fy</code>."],
     "validation email email entier decimal identifiant code postal canadien telephone url chiffres mot de passe"),
    ("markdown_simple", "md", "web cli",
     "Conversion de Markdown simple en HTML : titres, listes, citations, gras, italique et code en ligne.",
     "echapper_html, appliquer_inline, convertir_ligne, convertir, vers_html, extraire_titres, compter_mots.",
     ["Échappe le HTML avant d'appliquer les formats en ligne, pour éviter l'injection de balises.",
      "<code>vers_html(texte, titre)</code> produit une page HTML complète en UTF-8.",
      "Exemple : <code>examples/markdown_demo.fy</code>."],
     "markdown simple html convertir titres listes citations gras italique code echapper"),
    ("unites", "un", "data",
     "Conversions de températures, longueurs, masses, volumes et vitesses.",
     "celsius_vers_fahrenheit, fahrenheit_vers_celsius, celsius_vers_kelvin, kelvin_vers_celsius, km_vers_miles, miles_vers_km, metres_vers_pieds, kg_vers_livres, litres_vers_gallons_us, kmh_vers_ms, kmh_vers_mph, noeuds_vers_kmh. Sous-modules : conversions, vitesse.",
     ["Conversions courantes entre unités métriques et impériales.",
      "Vitesses : km/h, m/s, mph et nœuds.",
      "Exemple complet : <code>examples/unites_demo.fy</code>."],
     "unites conversions temperature celsius fahrenheit kelvin longueur miles pieds pouces masse livres litres gallons vitesse kmh mph noeuds"),
    ("pourcentages", "po", "data cli",
     "Remises, augmentations, variations, taxes, intérêts simples et composés, mensualités de prêt.",
     "pourcentage, appliquer, remise, augmentation, variation, taux_remise, retirer_taux, interet_simple, interet_compose, montant_tva, montant_ttc, montant_ht_depuis_ttc, mensualite_pret. Sous-modules : proportions, finance.",
     ["<code>pourcentages.remise(100, 20)</code> renvoie 80 et <code>montant_ttc(100, 15)</code> renvoie 115.",
      "Finance : intérêt simple, intérêts composés avec périodes personnalisées et mensualité d'un prêt amortissable.",
      "Exemple : <code>examples/pourcentages_demo.fy</code>."],
     "pourcentages remise augmentation variation taxes tva interet simple compose pret mensualite finance"),
]
for _p in PAQUETS_BIBLIOTHEQUE:
    _nom, _icone, _categorie, _resume, _api, _readme, _recherche = _p
    PACKAGES.append({
        "id": _nom,
        "name": _nom,
        "version": VERSION,
        "badge": "Vérifié · paquet officiel",
        "icon": _icone,
        "category": _categorie,
        "license": "MIT",
        "downloads": "Inclus dans Frython",
        "updated": "21 déc. 2026",
        "summary": _resume,
        "search": _recherche + " paquet officiel " + _nom,
        "status": "Paquet officiel livré dans bibliotheque/ (dossier avec __init__.fy).",
        "install": "# Paquet officiel livré dans bibliotheque/" + _nom + "\nfrython --ajouter-paquet bibliotheque\\" + _nom + "\n\nimporter " + _nom,
        "api": _api,
        "readme": _readme,
        "deps": "Aucune dépendance externe — paquet .fy autonome (modules natifs Rust intégrés à frython.exe).",
        "history": ["2.3.0 (21 déc. 2026) — ajout du paquet officiel " + _nom + " à la bibliothèque."],
    })

FRYFRI_PAQUETS = [
    ("analyseur_html", "ah", "data web",
     "Analyse et génération de HTML : balises, attributs, liens, images, tableaux, texte brut et entités.",
     "extraire_balises, extraire_attributs, extraire_liens, extraire_images, extraire_tableau, extraire_titre, texte_brut, extraire_texte, decoder_entites, echapper, retirer_commentaires, composer_balise.",
     ["Inspiré de BeautifulSoup, écrit en Frython pur sans appel Python ni accès réseau.",
      "<code>texte_brut(html)</code> retire balises, commentaires, scripts et styles ; <code>extraire_liens(html)</code> renvoie les liens et leurs textes.",
      "Exemple : <code>frython --install analyseur_html</code> puis <code>importer analyseur_html</code>."],
     "analyseur html balises attributs liens images tableau titre texte brut entites echapper composer beautifulsoup web"),
    ("barre_progression", "bp", "cli",
     "Barres de progression, comptes, débits, durées et temps restant formatés en texte.",
     "formater_barre, formater_progression, resume, pourcentage, formater_compte, temps_restant, debit, formater_debit, formater_duree, phases.",
     ["Inspiré de tqdm, écrit en Frython pur ; les fonctions renvoient du texte sans impression directe.",
      "<code>formater_barre(3, 10)</code> et <code>resume(3, 10, 2.0)</code> produisent barre, débit et temps restant.",
      "<code>formater_duree(3725)</code> renvoie <code>1 h 02 min 03 s</code>."],
     "barre progression tqdm pourcentage debit duree temps restant compteur cli"),
    ("chemins", "ch", "cli",
     "Manipulation de chemins de fichiers sur chaînes : normalisation, jointure, parent, extension et analyse.",
     "normaliser, joindre, joindre_tout, dossier_parent, nom_fichier, nom_sans_extension, extension, remplacer_extension, ajouter_extension, est_absolu, est_relatif, racine, parties, analyser, est_dans.",
     ["Inspiré de pathlib et os.path, écrit en Frython pur ; aucun accès disque ni appel système.",
      "Les séparateurs <code>/</code> et <code>\\</code> sont acceptés et normalisés en <code>/</code> ; <code>normaliser</code> traite <code>.</code> et <code>..</code>.",
      "<code>analyser(chemin)</code> renvoie un dictionnaire détaillé (nom, parent, extension…)."],
     "chemins pathlib os.path normaliser joindre parent extension nom fichier racine analyser cli"),
    ("configuration", "cf", "data cli",
     "Lecture et écriture de configuration INI : sections, clés typées, commentaires et fusion.",
     "analyser, vers_ini, formater, valider, sections, obtenir, obtenir_entier, obtenir_decimal, obtenir_booleen, obtenir_liste, fusionner.",
     ["Inspiré de configparser, écrit en Frython pur ; tout travaille sur des chaînes, sans accès fichier.",
      "Sections <code>[nom]</code>, clés <code>cle = valeur</code> ou <code>cle : valeur</code>, commentaires <code>#</code> et <code>;</code>, valeurs entre guillemets.",
      "Erreurs explicites avec le numéro de ligne (<code>ErreurValeur</code>)."],
     "configuration ini configparser sections cles analyser vers_ini valider obtenir fusionner data cli"),
    ("couleurs_terminal", "ct", "cli",
     "Coloration ANSI pour le terminal : couleurs, fonds, styles, bandeaux et retrait des séquences.",
     "colorer, couleur, fond, gras, attenue, italique, souligne, inverse, barre, code_couleur, code_fond, code_style, retablir, depouiller, bandeau, nuances, styles_disponibles.",
     ["Inspiré de colorama, écrit en Frython pur ; les fonctions renvoient des chaînes sans écriture directe.",
      "Couleurs : <code>noir</code>, <code>rouge</code>, <code>vert</code>, <code>jaune</code>, <code>bleu</code>, <code>magenta</code>, <code>cyan</code>, <code>blanc</code>, <code>gris</code> et variantes <code>_vif</code>.",
      "Avec <code>actif=Faux</code>, le texte est renvoyé sans code ANSI."],
     "couleurs terminal ansi colorama colorer fond gras italique souligne depouiller bandeau cli"),
    ("donnees_json", "dj", "data",
     "Analyseur et générateur JSON : objets, tableaux, chaînes échappées, nombres, booléens et Rien.",
     "analyser, formater, vers_texte, valider.",
     ["Inspiré du module Python json, écrit en Frython pur ; aucun appel Python ni accès fichier ou réseau.",
      "<code>analyser(texte)</code> renvoie listes, dictionnaires et valeurs Frython ; <code>formater</code> produit un JSON indenté.",
      "Refuse virgules finales, zéros en tête et texte après la valeur, avec erreurs françaises et position."],
     "donnees json json analyser formater vers_texte valider parser data"),
    ("tableau_texte", "tt", "cli data",
     "Tableaux alignés en texte : bordures Unicode ou ASCII, en-têtes, colonnes et Markdown.",
     "formater, formater_markdown, formater_dictionnaire, largeurs_colonnes, tronquer_texte, extraire_colonnes.",
     ["Inspiré de tabulate, écrit en Frython pur sans dépendance.",
      "<code>bordures</code> : <code>unicode</code>, <code>simple</code>, <code>markdown</code> ou <code>compact</code> ; <code>alignements</code> par colonne.",
      "Accepte des listes de listes ou de dictionnaires ; <code>formater_dictionnaire</code> produit un tableau Clé/Valeur."],
     "tableau texte tabulate formater markdown bordures colonnes aligner dictionnaire cli data"),
    ("texte_emballage", "te", "cli",
     "Mise en forme de texte : emballage par largeur, indentation, troncature, centrage, colonnes et cadre.",
     "emballer, indenter, tronquer, centrer, colonnes, encadrer, decouper_paragraphes, compter_mots.",
     ["Inspiré de textwrap, écrit en Frython pur sans dépendance.",
      "<code>emballer(texte, largeur, couper_mots)</code> découpe en lignes d'au plus <code>largeur</code> caractères.",
      "<code>colonnes(texte, largeur, nombre, espace)</code> dispose le texte sur plusieurs colonnes."],
     "texte emballage textwrap emballer indenter tronquer centrer colonnes encadrer paragraphes cli"),
    ("texte_yaml", "ty", "data",
     "Analyse et génération d'un sous-ensemble courant de YAML : objets, listes, scalaires et validation.",
     "analyser, vers_yaml, valider.",
     ["Inspiré de PyYAML, écrit en Frython pur sans accès fichier ou réseau.",
      "Objets et listes imbriqués par indentation, commentaires <code>#</code>, listes d'objets, collections en ligne et scalaires.",
      "Erreurs explicites avec le numéro de ligne (<code>ErreurValeur</code>)."],
     "texte yaml yaml analyser vers_yaml valider pyyaml configuration data"),
    ("videos", "vi", "web data",
     "Analyse d'adresses vidéo et de manifestes M3U8 : identifiant YouTube, qualités, durée, taille et nom de fichier.",
     "identifiant, analyser_adresse, adresse_courte, adresse_watch, adresse_integree, analyser_manifeste_m3u8, analyser_attributs, formats_manifeste, choisir_format, duree_totale, nombre_segments, resume_manifeste, formater_duree, formater_taille, nom_fichier_sur.",
     ["Inspiré de yt-dlp, écrit en Frython pur ; aucun téléchargement ni appel réseau ou Python.",
      "Reconnaît <code>youtube.com/watch?v=ID</code>, <code>youtu.be/ID</code>, shorts, embed, live et un identifiant seul de 11 caractères.",
      "Analyse un manifeste HLS M3U8, trie les variantes de qualité et prépare un nom de fichier sûr."],
     "videos video yt-dlp youtube m3u8 hls manifeste format qualite identifiant telechargement web data"),
    ("analyse_numerique", "an", "data",
     "Intégration, dérivées, racines, interpolation, moindres carrés et polynômes pour le calcul scientifique.",
     "trapezes, simpson, derivee, derivee_seconde, dichotomie, bissection, newton, point_fixe, interpolation_lineaire, integrale_table, moindres_carres, polynome_evaluer, polynome_derivee, moyenne_mobile, ecart_type.",
     ["Inspiré de scipy, écrit en Frython pur ; les fonctions acceptent des fonctions Frython (def ou lambda).",
      "<code>simpson(lambda x: x * x, 0, 3, 1000)</code> approche l'intégrale ; <code>dichotomie</code> et <code>newton</code> cherchent une racine.",
      "Aussi : <code>derivee</code>, <code>moindres_carres</code>, <code>polynome_evaluer</code>, <code>moyenne_mobile</code>, <code>ecart_type</code>."],
     "analyse numerique scipy integration derivee derivee_seconde racine dichotomie newton interpolation moindres carres polynome moyenne mobile ecart type calcul scientifique data"),
    ("analyse_reseau", "ar", "web cli",
     "Validation d'adresses IP et CIDR, de ports, construction de commandes nmap et lecture des sorties XML ou grepable.",
     "est_adresse_ip, est_cidr, analyser_port, developper_ports, construire_commande, analyser_xml, analyser_grepable, ports_ouverts, resume_analyse, formater_rapport.",
     ["Inspiré de python-nmap, écrit en Frython pur ; aucune connexion réseau n'est ouverte.",
      "<code>construire_commande([\"192.168.1.0/24\"], \"22,80,443\")</code> prépare les arguments nmap ; <code>analyser_xml</code> et <code>analyser_grepable</code> lisent les résultats.",
      "Chaque hôte contient adresse, nom, etat et ports ; <code>resume_analyse</code> compte hôtes en ligne, ports ouverts et services."],
     "analyse reseau nmap python-nmap port scan adresse ip cidr xml grepable services securite web cli"),
    ("apprentissage", "ap", "data",
     "k plus proches voisins, k-moyennes, régression linéaire, matrice de confusion, exactitude et précision/rappel.",
     "distance_euclidienne, distance_manhattan, plus_proches_voisins, classer_knn, regression_knn, centroides, entrainer_lineaire, predire_lineaire, erreur_quadratique_moyenne, matrice_confusion, exactitude, precision_rappel, normaliser_colonnes, diviser_train_test.",
     ["Inspiré de scikit-learn, écrit en Frython pur sans dépendance externe.",
      "<code>classer_knn(exemples, etiquettes, requete, k)</code> classe par vote ; <code>centroides(points, k)</code> regroupe par k-moyennes.",
      "<code>diviser_train_test</code> mélange les données de façon reproductible avec une graine."],
     "apprentissage machine learning scikit-learn ia intelligence artificielle knn k plus proches voisins kmeans centroides regression lineaire matrice confusion precision rappel normaliser data"),
    ("arguments_cli", "ac", "cli",
     "Analyse d'arguments de ligne de commande : options longues, alias courts, valeurs, choix, options répétables et aide.",
     "analyser, decouper_ligne, formater_aide.",
     ["Inspiré d'argparse et click, écrit en Frython pur.",
      "Options <code>--nom valeur</code> ou <code>--nom=valeur</code>, alias <code>-n</code>, fin des options avec <code>--</code>, types <code>chaine</code>, <code>entier</code> et <code>decimal</code>.",
      "<code>formater_aide(specification, description, programme)</code> produit un texte d'aide aligné."],
     "arguments cli argparse click ligne commande option alias drapeau valeur choix aide terminal cli"),
    ("chiffrement", "cr", "crypto cli",
     "Base64, hexadécimal, César, Vigenère, XOR, SHA-256, signature à clé partagée et dérivation de clé.",
     "encoder_base64, decoder_base64, encoder_hexadecimal, decoder_hexadecimal, chiffrer_cesar, dechiffrer_cesar, chiffrer_vigenere, dechiffrer_vigenere, chiffrer_xor, dechiffrer_xor, hacher, signer, verifier_signature, deriver_cle, generer_cle.",
     ["Inspiré de cryptography, écrit en Frython pur ; SHA-256 vient du module natif empreintes.",
      "Chiffrements pédagogiques : César, Vigenère et XOR à clé répétée, accents et casse conservés.",
      "Ces algorithmes ne remplacent pas une bibliothèque cryptographique éprouvée pour protéger de vrais secrets."],
     "chiffrement cryptography crypto base64 hexadecimal cesar vigenere xor sha256 hacher signer signature deriver cle generer cle securite crypto cli"),
    ("donnees_fictives", "df", "data",
     "Générateur reproductible de fausses données françaises : noms, adresses, courriels, téléphones, sociétés, phrases et dates.",
     "Generateur, creer, prenom, nom, nom_complet, ville, code_postal, rue, adresse, email, telephone, societe, couleur, produit, prix, date_naissance, mot, phrase, paragraphe, adresse_ip, identifiant, personne, echantillon, reinitialiser.",
     ["Inspiré de Faker, écrit en Frython pur ; la classe <code>Generateur(graine)</code> donne la même suite avec la même graine.",
      "<code>personne()</code> renvoie un dictionnaire cohérent prenom, nom, email, telephone, adresse, ville et date_naissance.",
      "Les courriels utilisent le domaine réservé <code>.test</code> ; aucun vrai contact n'est généré."],
     "donnees fictives faker fausses donnees jeux de donnees test prenom nom adresse email telephone societe phrase date generateur data"),
    ("gabarits", "ga", "web cli",
     "Moteur de gabarits texte : variables, conditions, boucles et filtres pour générer du texte ou du HTML.",
     "rendre, valider, echapper_html.",
     ["Inspiré de Jinja2, écrit en Frython pur ; aucun code n'est évalué dynamiquement.",
      "Balises <code>{{ variable }}</code> et <code>{{ chemin.cle }}</code>, conditions <code>{% si %}</code> / <code>{% sinonsi %}</code> / <code>{% sinon %}</code>, boucles <code>{% pour %}</code>, commentaires <code>{# #}</code>.",
      "Filtres : <code>majuscule</code>, <code>minuscule</code>, <code>capitaliser</code>, <code>supprimer_espaces</code>, <code>longueur</code>, <code>arrondi(n)</code>, <code>defaut</code>, <code>joindre</code>, <code>tronquer</code>, <code>remplacer</code>, <code>echapper</code>."],
     "gabarits modele template jinja2 jinja rendre variable condition boucle filtre html texte web cli"),
    ("graphes", "gr", "data",
     "Graphes pondérés : parcours, plus courts chemins, composantes, cycles, tri topologique et matrice d'adjacence.",
     "creer_graphe, ajouter_sommet, ajouter_arete, ajouter_arc, depuis_aretes, sommets, voisins, poids, degre, aretes, arcs, parcours_largeur, parcours_profondeur, distances, chemin_court, dijkstra, chemin_pondere, composantes, est_connecte, contient_cycle, tri_topologique, matrice_adjacence.",
     ["Inspiré de networkx, écrit en Frython pur ; un graphe est un dictionnaire sommet → voisins pondérés.",
      "<code>chemin_court(graphe, depart, arrivee)</code> donne le plus court chemin non pondéré ; <code>chemin_pondere</code> et <code>dijkstra</code> tiennent compte des poids.",
      "<code>tri_topologique(graphe)</code> traite un graphe orienté sans cycle ; <code>composantes</code> et <code>contient_cycle</code> analysent la structure."],
     "graphes networkx graphe sommet arete parcours largeur profondeur dijkstra chemin court pondere composantes topologique cycle matrice adjacence data"),
    ("graphiques_texte", "gx", "cli data",
     "Graphiques en texte pour le terminal : barres horizontales et verticales, histogrammes, courbes, sparklines et nuages de points.",
     "barres_horizontales, barres_verticales, sparkline, courbe, nuage_points, histogramme, resume_serie.",
     ["Inspiré de matplotlib, écrit en Frython pur ; chaque fonction renvoie une chaîne prête à afficher.",
      "<code>barres_horizontales({\"janvier\": 120, \"février\": 80})</code> aligne étiquettes, barres et valeurs.",
      "<code>sparkline</code> produit une mini-courbe sur une ligne, <code>courbe</code> et <code>nuage_points</code> dessinent sur une grille."],
     "graphiques texte graphique matplotlib barres histogramme courbe sparkline nuage points terminal ascii cli data"),
    ("liens_web", "lw", "web cli",
     "Analyse, construction et normalisation d'adresses Web : schéma, hôte, port, chemin, paramètres et ancre.",
     "encoder_champ, decoder_champ, encoder_parametres, decoder_parametres, analyser, normaliser_chemin, construire, normaliser, sans_fragment, sans_parametres, resoudre, parametre, ajouter_parametre, hote, est_https, est_valide, resume.",
     ["Inspiré de requests et urllib.parse, écrit en Frython pur ; aucun accès réseau, tout travaille sur des chaînes.",
      "<code>analyser(url)</code> renvoie schéma, hôte, port, chemin, paramètres et fragment ; <code>construire(...)</code> assemble une adresse.",
      "<code>normaliser</code> met le schéma et l'hôte en minuscules, retire le port par défaut et trie les paramètres."],
     "liens web url adresse http https requests urllib parametres query ancre encodage pourcent normaliser lien web cli"),
    ("matrices", "ma", "data",
     "Calcul matriciel : produit, transposée, déterminant, inverse, résolution de systèmes et opérations de base.",
     "dimensions, est_carree, copier, zeros, uns, identite, diagonale, additionner, soustraire, multiplier_scalaire, multiplier, transposer, trace, produit_scalaire, norme, appliquer, mineur, determinant, cofacteur, inverse, resoudre, puissance, presque_egal, est_symetrique, est_egale, somme_ligne, somme_colonne, arrondir_matrice, formater.",
     ["Inspiré de numpy, écrit en Frython pur ; une matrice est une liste de listes de nombres.",
      "<code>multiplier(a, b)</code>, <code>transposer(a)</code>, <code>determinant(a)</code> et <code>inverse(a)</code> vérifient les dimensions.",
      "<code>resoudre(a, b)</code> résout un système linéaire carré ; <code>presque_egal</code> compare deux matrices avec tolérance."],
     "matrices numpy matrice produit transposee determinant inverse resoudre systeme gauss identite trace puissance norme data"),
    ("processeur", "pr", "cli data",
     "Émulateur de processeur à registres : instructions, mémoire, pile, appels et drapeaux, sans dépendance externe.",
     "Processeur, charger, lancer, lire_registre, ecrire_registre, lire_memoire, ecrire_memoire, empiler, depiler, lire_drapeau, etat, reinitialiser.",
     ["Inspiré d'Unicorn, écrit en Frython pur ; la classe <code>Processeur</code> simule huit registres, une mémoire, une pile et deux drapeaux.",
      "Instructions françaises avec alias anglais : <code>copier</code>/mov, <code>ajouter</code>/add, <code>comparer</code>/cmp, <code>sauter_si_egal</code>/je, <code>appeler</code>/call, <code>arreter</code>/hlt.",
      "Opérandes : entiers, registres ou <code>[adresse]</code> / <code>[registre]</code> pour la mémoire."],
     "processeur unicorn emulateur cpu registre instruction assembleur memoire pile appel saut drapeau cli data"),
    ("requetes_sql", "sq", "bdd data",
     "Construction et paramétrage de requêtes SQL en texte : SELECT, INSERT, UPDATE, DELETE, CREATE TABLE et conditions.",
     "entourer_identifiant, echapper_chaine, formater_valeur, conditions_sql, tri_sql, construire_select, construire_insertion, construire_mise_a_jour, construire_suppression, construire_creation, parametrer, parametrer_nomme.",
     ["Inspiré de sqlite3 et SQLAlchemy, écrit en Frython pur ; aucune base de données ni accès disque.",
      "<code>construire_select(\"clients\", [\"nom\"], {\"ville\": \"Lyon\"}, \"nom ASC\", 10)</code> assemble la requête avec WHERE, ORDER BY et LIMIT.",
      "<code>parametrer</code> remplace les marqueurs <code>?</code> et <code>parametrer_nomme</code> les marqueurs <code>:nom</code>, hors chaînes."],
     "requetes sql sqlite sqlite3 sqlalchemy base de donnees bdd select insert update delete create table where order by parametres echapper bdd data"),
    ("schemas", "sc", "data",
     "Validation de dictionnaires par schéma : types, bornes, choix, listes, champs personnalisés et erreurs détaillées.",
     "champ_chaine, champ_entier, champ_decimal, champ_booleen, champ_choix, champ_liste, champ_dictionnaire, champ_personnalise, construire_modele, valider, valider_ou_lever, formater_erreurs.",
     ["Inspiré de pydantic, écrit en Frython pur ; les champs numériques peuvent convertir une chaîne avec <code>forcer=Vrai</code>.",
      "<code>valider(modele, donnees)</code> renvoie <code>{valide, donnees, erreurs}</code> avec un message par champ invalide.",
      "<code>valider_ou_lever</code> lève <code>ErreurValeur</code> ; <code>formater_erreurs</code> produit un texte lisible."],
     "schemas pydantic validation modele schema champ chaine entier decimal booleen choix liste personnalise valider erreurs data"),
    ("tableaux_donnees", "td", "data",
     "Tableaux de données : colonnes, sélection, filtres, tri, regroupement, jointure et tableau croisé.",
     "colonnes, tete, queue, selectionner, retirer_colonnes, renommer_colonne, ajouter_colonne, filtrer, filtrer_fonction, trier_par, grouper_par, compter_valeurs, unique, somme_colonne, moyenne_colonne, minimum_colonne, maximum_colonne, resumer, resumer_groupe, statistiques, joindre, pivoter, formater.",
     ["Inspiré de pandas, écrit en Frython pur ; un tableau est une liste de lignes (dictionnaires).",
      "<code>filtrer</code>, <code>trier_par</code>, <code>grouper_par</code>, <code>joindre</code> et <code>pivoter</code> reproduisent les opérations courantes sans copie complète inutile.",
      "<code>formater(table, colonnes)</code> aligne les colonnes en texte pour l'affichage."],
     "tableaux donnees pandas tableau colonnes filtrer trier grouper joindre pivoter statistiques formater data"),
    ("cache_lru", "cl", "data",
     "Cache en mémoire à éviction LRU (least recently used) et mémorisation de fonctions.",
     "CacheLRU, ranger, obtenir, obtenir_ou, contient, taille, est_vide, retirer, vider, cles, statistiques, instantane, memoise.",
     ["Cache LRU de capacité fixe avec compteurs de succès, manques et évictions.",
      "<code>ranger(cle, valeur)</code> évince la clé la moins récemment utilisée quand le cache est plein.",
      "<code>memoise(fonction, capacite)</code> renvoie une version mémorisée de la fonction."],
     "cache lru eviction memoise statistiques obtenir ranger retirer cles data"),
    ("diff_texte", "dt", "data",
     "Différences entre deux textes par lignes, mots ou caractères : opérations, similarité et diff unifié.",
     "difference, similarite, plus_longue_sous_sequence, format_unifie, resume.",
     ["<code>difference(a, b, mode)</code> renvoie les opérations egal, supprimer et ajouter.",
      "<code>format_unifie(a, b, contexte, nom_a, nom_b)</code> produit un diff unifié avec hunks @@.",
      "Limite de 1 000 000 de cases pour la plus longue sous-séquence commune."],
     "diff texte difference similarite lcs format unifie lignes mots caracteres data"),
    ("etats", "et", "cli data",
     "Machines à états finis : transitions, gardes, actions, historique et diagramme Mermaid.",
     "MachineEtats, ajouter_etat, ajouter_transition, declencher, peut_declencher, evenements_possibles, etat_courant, etats, transitions, historique, reinitialiser, etats_atteignables, verifier, diagramme_mermaid.",
     ["<code>MachineEtats(etat_initial, nom)</code> crée une machine déterministe.",
      "Une garde et une action reçoivent le contexte ; si l'action échoue, l'état ne change pas.",
      "<code>diagramme_mermaid()</code> produit un diagramme stateDiagram-v2."],
     "etats machine etats finis transition garde action historique mermaid cli data"),
    ("planificateur", "pl", "cli data",
     "Expressions cron à 5 champs : analyse, description en français, correspondance et prochaines dates.",
     "analyser, decrire, correspond, prochaines, prochaine.",
     ["Syntaxe cron : *, listes, plages, pas /n et alias @quotidien, @horaire, @hebdomadaire, @mensuel, @annuel.",
      "<code>prochaine(expression, depart)</code> renvoie la première date AAAA-MM-JJ HH:MM.",
      "<code>decrire(expression)</code> produit une phrase lisible en français."],
     "planificateur cron planification date heure tache analyser decrire prochaine cli data"),
    ("suggestions", "sg", "cli data",
     "Distance d'édition de Levenshtein, similarité et propositions de correction.",
     "distance, ratio, proches, meilleur, vouliez_vous_dire.",
     ["<code>distance(a, b)</code> calcule la distance de Levenshtein.",
      "<code>proches(terme, candidats, nombre, seuil)</code> classe les candidats par score.",
      "<code>vouliez_vous_dire</code> renvoie une phrase prête à afficher."],
     "suggestions levenshtein distance similarite correction faute frappe proches cli data"),
    ("version_semantique", "vs", "cli data",
     "Versions sémantiques : analyse, comparaison, plages, tri et incréments.",
     "analyser, formater, comparer, comparer_texte, est_stable, satisfait, augmenter, trier, derniere.",
     ["Plages avec virgules (ET), || (OU), =, !=, >, >=, <, <=, ^, ~ et jokers * x X.",
      "<code>augmenter(version, niveau)</code> incrémente majeur, mineur ou correction.",
      "<code>trier(versions)</code> classe du plus récent au plus ancien."],
     "version semantique semver comparer satisfait plage trier augmenter cli data"),
    ("iterateurs", "it", "data cli",
     "Combinaisons, permutations, fenêtres glissantes, chaînage et groupement de séquences.",
     "generer_chaines, enchainer, zipper_long, grouper, fenetre, paires, accumuler, produit_cartesien, combinaisons, permutations, groupes_consecutifs, partitionner, uniques, aplatir, cycle, compter.",
     ["Inspiré d'itertools et more-itertools, écrit en Frython pur ; les fonctions « generer_ » sont des générateurs paresseux.",
      "<code>fenetre(elements, taille)</code> produit des fenêtres glissantes ; <code>grouper</code> découpe en blocs fixes.",
      "Fonctions : combinaisons, permutations, produit_cartesien, partitionner, uniques, aplatir, compter, premier."],
     "iterateurs itertools more-itertools combinaisons permutations fenetre glissante chainage groupement partitionner uniques data cli"),
    ("fonctionnels", "fn", "cli data",
     "Outils fonctionnels : réduction, composition, application partielle et regroupement.",
     "identite, constant, reduire, partielle, composer, pipe, appliquer, grouper_par, compter_par, indexer_par, uniques_par, complement, appliquer_paires, filtre_map.",
     ["Inspiré de functools et toolz, écrit en Frython pur ; les fonctions renvoyées se composent avec <code>composer</code> et <code>pipe</code>.",
      "<code>reduire(fonction, elements, accumulateur)</code> ; <code>partielle(fonction, *args)</code> fixe des arguments.",
      "Utilitaires de regroupement : grouper_par, compter_par, indexer_par, uniques_par, filtre_map."],
     "fonctionnels functools toolz reduire composer pipe partielle appliquer grouper_par compter_par indexer_par cli data"),
    ("tas", "ta", "data",
     "Files de priorité binaires et sélection des k plus grands ou plus petits éléments.",
     "Tas, tasifier, tri_tas, n_plus_grands, n_plus_petits, fusionner.",
     ["Inspiré de heapq, écrit en Frython pur ; la classe <code>Tas</code> gère un tas min ou max avec <code>ajouter</code>, <code>extraire</code> et <code>remplacer</code>.",
      "<code>n_plus_grands(elements, n)</code> et <code>n_plus_petits</code> gardent un tas de taille n en O(N log n).",
      "<code>tri_tas(elements, inverse)</code> trie une liste par tas."],
     "tas heapq file priorite tas binaire tri_tas n_plus_grands n_plus_petits fusionner data"),
    ("bissection", "bi", "data",
     "Recherche dichotomique, insertion et extraction par plage dans une liste triée.",
     "indice_gauche, indice_droite, recherche, contient, inserer, inserer_gauche, inserer_droite, plage, extraire_plage, compter_plage, premier_superieur, dernier_inferieur, fusionner.",
     ["Inspiré de bisect, écrit en Frython pur ; recherche et insertion en O(log n) sur une liste triée.",
      "<code>plage(liste, bas, haut)</code> et <code>compter_plage</code> isolent les valeurs d'un intervalle.",
      "<code>fusionner(liste_a, liste_b)</code> combine deux listes triées en O(n + m)."],
     "bissection bisect recherche dichotomique insertion plage liste triee indice_gauche indice_droite fusionner data"),
    ("collections_triees", "cs", "data",
     "Listes, ensembles et dictionnaires triés par blocs avec opérations logarithmiques.",
     "ListeTriee, EnsembleTrie, DictionnaireTrie, ajouter, retirer, contient, plage, indice, tranche, union, intersection, ranger, obtenir, cles, plage_cles.",
     ["Inspiré de sortedcontainers, écrit en Frython pur ; les listes sont découpées en blocs de 512 éléments.",
      "<code>ListeTriee</code> accepte les doublons ; <code>EnsembleTrie</code> et <code>DictionnaireTrie</code> gardent les clés triées.",
      "Recherche, insertion et suppression en O(log n), parcours par plages et clés ordonnées."],
     "collections triees sortedcontainers liste triee ensemble trie dictionnaire trie blocs plage union intersection data"),
    ("compteurs", "cp", "data",
     "Multiensembles, fréquences et classements : compteur, union, intersection et soustraction.",
     "Compteur, compter, plus_communs, frequences, ajouter, retirer, total, union, intersection, soustraction.",
     ["Inspiré de collections.Counter, écrit en Frython pur ; un <code>Compteur</code> accepte listes, chaînes ou dictionnaires.",
      "<code>plus_communs(n)</code> classe les éléments les plus fréquents ; <code>moins_communs</code> les plus rares.",
      "Opérations : ajouter, retirer, mettre_a_jour, soustraire, union, intersection, addition et soustraction."],
     "compteurs counter collections multiensemble frequences plus_communs classement data"),
    ("file_double", "fd", "data",
     "File à deux extrémités (deque) à tampon circulaire, ajouts et retraits en O(1).",
     "FileDouble, ajouter, ajouter_gauche, retirer, retirer_gauche, sommet_droite, sommet_gauche, obtenir, modifier, rotationner, inverser, liste, taille.",
     ["Inspiré de collections.deque, écrit en Frython pur ; le tampon circulaire évite les décalages coûteux.",
      "<code>FileDouble(elements, maxlen)</code> accepte une taille maximale et <code>rotationner(pas)</code> tourne en place en O(n) par triple inversion.",
      "Opérations : ajouter et retirer des deux côtés, sommet, obtenir, modifier, inverser, copier."],
     "file double deque tampon circulaire ajouter_gauche retirer rotationner data"),
    ("hasard", "ha", "data",
     "Générateur pseudo-aléatoire déterministe xorshift32 : entiers, flottants, choix et mélanges.",
     "Generateur, graine, flottant, entier, choix, choix_poids, melanger, echantillon, gaussienne, octets, probabilite, uniforme.",
     ["Inspiré de random, écrit en Frython pur ; <code>Generateur(graine)</code> accepte un entier ou une chaîne et produit la même suite.",
      "<code>entier(bas, haut)</code> est sans biais de modulo et <code>echantillon</code> tire sans remise en O(n).",
      "<code>melanger(liste)</code> applique Fisher-Yates sur place."],
     "hasard random generateur graine xorshift entier flottant choix melanger echantillon gaussienne data"),
    ("texte_toml", "tl", "data cli",
     "Lecture et écriture de texte TOML : tables, tableaux de tables, clés pointées, dates en chaînes.",
     "analyser, formater.",
     ["Inspiré de tomllib et tomli, écrit en Frython pur ; le texte TOML est analysé sans accès disque.",
      "Gère tables <code>[a.b]</code>, tableaux <code>[[a]]</code>, clés pointées, chaînes multilignes, entiers hexadécimaux et tables inline.",
      "Les erreurs indiquent la ligne et la colonne ; <code>formater(donnees)</code> produit un TOML trié et relisible."],
     "texte toml tomllib tomli analyser formater tables cles configuration data cli"),
    ("xml_simple", "xs", "data web",
     "Arbre XML, recherche par chemin et sérialisation, avec refus de DOCTYPE et ENTITY et profondeur limitée à 128.",
     "analyser, Noeud, formater, decoder_entites, encoder_entites, trouver, trouver_tout, texte_complet, vers_texte.",
     ["Inspiré de xml.etree.ElementTree, écrit en Frython pur ; aucune lecture disque et aucun accès réseau.",
      "<code>trouver(chemin)</code> accepte <code>titre</code>, <code>a/b</code>, <code>//titre</code>, <code>.//titre</code> et <code>..</code>.",
      "Entités prédéfinies et numériques décodées ; CDATA, commentaires et instructions XML pris en charge ; profondeur limitée à 128 niveaux."],
     "xml xml_simple elementtree analyser noeud trouver chemin formater entites cdata data web"),
    ("compression", "cm", "data cli",
     "Compression de texte sans perte par LZ77 et RLE, avec mesure du taux de compression.",
     "compresser, decompresser, compresser_rle, decompresser_rle, taux_compression, compter_jetons.",
     ["Inspiré de zlib, écrit en Frython pur ; le compresseur LZ77 utilise une table de hachage des sous-chaînes.",
      "<code>compresser(texte)</code> renvoie des jetons (caractère seul ou paire distance/longueur) ; <code>decompresser</code> reconstruit le texte.",
      "<code>compresser_rle</code> code les plages répétées ; <code>taux_compression</code> indique le gain."],
     "compression zlib lz77 rle compresser decompresser taux jetons data cli"),
    ("structure_binaire", "sb", "data",
     "Encodage et décodage binaire : entiers, varints, zigzag, flottants IEEE 754 et hexadécimal.",
     "encoder_entier, decoder_entier, encoder_entiers, decoder_entiers, encoder_varint, decoder_varint, encoder_zigzag, decoder_zigzag, encoder_flottant32, decoder_flottant32, encoder_flottant64, decoder_flottant64, hexadecimal, depuis_hexadecimal.",
     ["Inspiré de struct, écrit en Frython pur ; tout est calculé octet par octet sur des listes d'octets.",
      "Entiers signés ou non, grand ou petit boutisme, varints LEB128, zigzag et flottants IEEE 754 32/64 bits.",
      "<code>hexadecimal</code> et <code>depuis_hexadecimal</code> convertissent entre octets et texte hexadécimal."],
     "structure binaire struct encoder decoder entier varint zigzag flottant ieee754 hexadecimal data"),
    ("affichage_joli", "aj", "cli",
     "Affichage indenté et largeur contrôlée des listes, tuples, dictionnaires et ensembles.",
     "joli, formater.",
     ["Inspiré de pprint, écrit en Frython pur ; une structure qui tient dans la largeur reste sur une ligne.",
      "<code>joli(valeur, largeur, retrait, profondeur, trier_cles, compact)</code> contrôle la mise en page.",
      "<code>profondeur</code> remplace les niveaux trop profonds par <code>...</code>."],
     "affichage joli pprint joli formater indentation largeur dictionnaire liste cli"),
    ("journal", "jo", "cli data",
     "Journalisation structurée à niveaux : gestionnaires mémoire, rappels, formateurs et hiérarchie.",
     "Journal, Enregistrement, Formateur, GestionnaireMemoire, GestionnaireRappel, nom_niveau, obtenir, reinitialiser.",
     ["Inspiré de logging, écrit en Frython pur ; aucun accès disque ni réseau n'est utilisé.",
      "Niveaux : DEBUG, INFORMATION, AVERTISSEMENT, ERREUR, CRITIQUE ; <code>Journal(nom, niveau)</code> crée un journal nommé.",
      "<code>GestionnaireMemoire</code> garde les lignes en mémoire et <code>GestionnaireRappel</code> appelle une fonction à chaque enregistrement."],
     "journal logging niveaux journal gestionnaire memoire rappel formateur enregistrement debug information erreur cli data"),
    ("nombres_decimaux", "nd", "data",
     "Arithmétique décimale exacte pour l'argent et les mesures, arrondis contrôlés et partage équitable.",
     "NombreDecimal (ajouter, soustraire, multiplier, diviser, arrondir, quantizer, comparer, partager, vers_flottant), analyser, convertir, formater.",
     ["Inspiré de decimal, écrit en Frython pur ; un <code>NombreDecimal</code> garde un entier et une échelle, sans erreur d'arrondi binaire.",
      "Modes d'arrondi : <code>demi_pair</code>, <code>demi_superieur</code>, <code>plancher</code>, <code>plafond</code> et <code>troncature</code>.",
      "<code>NombreDecimal.partager(nombre, echelle)</code> répartit un montant sans perdre de centime."],
     "nombres decimaux decimal argent mesures arrondi quantizer partager exact data"),
    ("formules", "fo", "data",
     "Calcul sûr d'expressions mathématiques préparées en notation polonaise inversée (RPN).",
     "preparer, Formule, calculer, variables, rpn.",
     ["Inspiré d'asteval, simpleeval et numexpr, écrit en Frython pur ; aucune évaluation dynamique.",
      "<code>preparer(texte)</code> renvoie une <code>Formule</code> avec pliage des constantes ; <code>calculer(texte, variables)</code> prépare et calcule.",
      "Opérateurs, comparaisons, fonctions mathématiques et constantes <code>pi</code>, <code>e</code>, <code>tau</code>, <code>Vrai</code>, <code>Faux</code>."],
     "formules asteval simpleeval numexpr expression mathematique rpn calculer preparer data"),
    ("chemins_json", "cj", "data",
     "Interrogation et modification de données JSON par chemin : clés, indices, jokers et filtres.",
     "analyser_chemin, analyser_filtre, interroger, premier, modifier.",
     ["Inspiré de jsonpath-ng, écrit en Frython pur ; aucune évaluation dynamique.",
      "Syntaxe : <code>$</code>, <code>.nom</code>, <code>['nom']</code>, <code>[0]</code>, tranches, jokers <code>.*</code> et <code>[*]</code>, descente <code>..nom</code>.",
      "<code>interroger(donnees, chemin)</code> renvoie toutes les valeurs ; <code>modifier</code> remplace les valeurs ciblées."],
     "chemins json jsonpath jsonpath-ng interroger modifier chemin filtre joker json data"),
    ("diff_donnees", "dd", "data",
     "Différences profondes entre dictionnaires, listes et valeurs, similarité et correctifs.",
     "comparer, similarite, appliquer_correctif.",
     ["Inspiré de deepdiff, écrit en Frython pur ; les chemins utilisent la notation <code>a.b[2]</code>.",
      "<code>comparer(ancien, nouveau)</code> renvoie <code>ajoutes</code>, <code>retires</code>, <code>changes</code>, <code>identique</code> et <code>nombre</code>.",
      "<code>appliquer_correctif(donnees, rapport)</code> applique un rapport sur une copie profonde."],
     "diff donnees deepdiff comparer similarite correctif ajoutes retires changes json data"),
    ("similarite", "si", "data cli",
     "Distances et similarités entre chaînes : Levenshtein bit-parallèle, Damerau-Levenshtein, Jaro-Winkler, n-grammes et Soundex.",
     "levenshtein, damerau_levenshtein, hamming, jaro, jaro_winkler, dice, jaccard, cosine, ratio, soundex, proches.",
     ["Inspiré de rapidfuzz, textdistance et jellyfish, écrit en Frython pur ; Myers bit-parallèle pour Levenshtein (repli DP au-delà de 30 caractères).",
      "<code>ratio(a, b)</code> normalise la similarité entre 0.0 et 1.0 ; <code>proches(texte, candidats)</code> classe les plus proches.",
      "Comparaisons par n-grammes : dice, jaccard et cosine ; code phonétique avec <code>soundex</code>."],
     "similarite rapidfuzz textdistance jellyfish levenshtein damerau jaro winkler hamming dice jaccard cosine soundex data cli"),
    ("filtres_probabilistes", "fp", "data",
     "Filtre de Bloom, filtre compteur, Count-Min Sketch, HyperLogLog et MinHash.",
     "FiltreBloom, FiltreBloomCompteur, EsquisseCompteur, HyperLogLog, MinHash.",
     ["Inspiré de pybloom et datasketch, écrit en Frython pur ; structures compactes pour grands ensembles.",
      "<code>FiltreBloom(capacite, taux)</code> : ajouter, ajouter_tout, contient, union, intersection et probabilité de faux positif.",
      "<code>HyperLogLog(precision)</code> estime les cardinalités ; <code>MinHash</code> estime la similarité de Jaccard."],
     "filtres probabilistes bloom pybloom datasketch count-min sketch hyperloglog minhash cardinalite data"),
    ("arbre_prefixes", "ap", "data cli",
     "Arbre de préfixes (trie) pour recherche, autocomplétion et plus long préfixe.",
     "ArbrePrefixes, ranger, obtenir, contient, retirer, plus_long_prefixe, cles_prefixe, completer, cles, compter_prefixe.",
     ["Inspiré de pygtrie, écrit en Frython pur ; chaque nœud stocke ses enfants dans un dictionnaire.",
      "<code>cles_prefixe(prefixe)</code> et <code>completer(prefixe)</code> renvoient les clés triées qui commencent par le préfixe.",
      "<code>plus_long_prefixe(cle)</code> renvoie le préfixe connu le plus long et sa valeur."],
     "arbre prefixes trie pygtrie autocompletion prefixe completer recherche data cli"),
    ("automate_mots", "am", "data cli",
     "Recherche et remplacement simultanés de plusieurs mots par automate Aho-Corasick.",
     "Automate, rechercher, compter_occurrences, ajouter, construire, chercher, compter, contient, premier, remplacer.",
     ["Inspiré de pyahocorasick, écrit en Frython pur ; un seul passage sur le texte trouve tous les motifs.",
      "<code>chercher(texte)</code> renvoie <code>(debut, fin_exclue, motif, valeur)</code> pour chaque occurrence.",
      "<code>remplacer(texte, remplacement)</code> préfère le motif le plus long à chaque position."],
     "automate mots aho-corasick pyahocorasick rechercher remplacer plusieurs motifs data cli"),
    ("encodage_texte", "en", "data cli",
     "Décodage, encodage, détection et réparation de texte : UTF-8, UTF-16, ASCII, Latin-1 et Windows-1252.",
     "decoder_octets, encoder_texte, decoder_utf8, decoder_utf16, decoder_cp1252, decoder_latin1, decoder_ascii, detecter_encodage, valider_utf8, reparer_mojibake, nettoyer_texte, analyser_octets.",
     ["Inspiré de chardet et ftfy, écrit en Frython pur ; aucune dépendance externe.",
      "<code>decoder_octets(donnees)</code> détecte l'encodage si besoin ; <code>reparer_mojibake(texte)</code> corrige « FranÃ§ais ».",
      "<code>detecter_encodage</code>, <code>valider_utf8</code> et <code>analyser_octets</code> inspectent une suite d'octets."],
     "encodage texte chardet ftfy utf8 utf16 cp1252 latin1 ascii mojibake decoder encoder data cli"),
    ("formats_humains", "fh", "data cli",
     "Tailles, durées, nombres, prix et listes lisibles en français.",
     "taille_octets, duree, date_relative, nombre_compact, separateur_milliers, prix, pourcentage, ordinal, pluriel, liste_francaise.",
     ["Inspiré de humanize, écrit en Frython pur ; les nombres utilisent la virgule française.",
      "<code>taille_octets(1536)</code> renvoie « 1,5 Ko » ; <code>duree(3725)</code> renvoie « 1 heure 2 minutes 5 secondes ».",
      "<code>liste_francaise([\"pain\", \"lait\"])</code> renvoie « pain et lait » ; <code>date_relative(300)</code> donne « il y a 5 minutes »."],
     "formats humains humanize taille octets duree nombre prix pourcentage liste francaise data cli"),
    ("jours_feries", "jf", "data cli",
     "Jours fériés français, Alsace-Moselle, ponts et jours ouvrés.",
     "paques, feries, nom_ferie, est_ferie, est_weekend, est_jour_ouvre, jour_semaine, nom_jour, ajouter_jours_ouvres, jours_ouvres_entre, prochain_ferie, ponts, jours_dans_mois, est_bissextile, iso.",
     ["Inspiré de holidays et workalendar, écrit en Frython pur ; calcul grégorien sans table externe.",
      "<code>feries(annee)</code> renvoie les fériés triés ; <code>alsace_moselle=Vrai</code> ajoute Vendredi saint et 26 décembre.",
      "<code>ajouter_jours_ouvres</code> et <code>jours_ouvres_entre</code> sautent week-ends et fériés ; <code>ponts</code> propose les jours de pont."],
     "jours feries holidays workalendar paques ponts jours ouvres alsace moselle week-end data cli"),
    ("nombres_lettres", "nl", "data cli",
     "Nombres entiers, ordinaux et montants écrits en toutes lettres en français.",
     "en_lettres, ordinal, montant_en_lettres.",
     ["Inspiré de num2words, écrit en Frython pur ; règles françaises de 0 à 999 999 999 999 999.",
      "<code>en_lettres(80)</code> renvoie « quatre-vingts » ; <code>ordinal(21)</code> renvoie « vingt et unième ».",
      "<code>montant_en_lettres(1234.56)</code> écrit un montant avec devise et centimes."],
     "nombres lettres num2words en_lettres ordinal montant devise centimes data cli"),
    ("tableau_bits", "tb", "data",
     "Tableaux de bits compacts par mots de 32 bits pour ensembles d'entiers et drapeaux.",
     "TableauBits, depuis_chaine, taille, obtenir, definir, basculer, compter, intersection, union, difference_symetrique, difference, inverser, positions, premier, vers_chaine.",
     ["Inspiré de bitarray et bitset, écrit en Frython pur ; les opérations bit à bit traitent 32 bits par étape.",
      "<code>TableauBits(taille, initial)</code> accepte un texte de <code>0</code>/<code>1</code> ou une liste de booléens.",
      "<code>compter</code>, <code>positions</code>, <code>premier</code> et les opérations d'ensemble sont vectorisés."],
     "tableau bits bitarray bitset compact 32 bits drapeaux ensemble intersection union difference data"),
    ("telephones", "te", "data cli",
     "Analyse, validation et formatage de numéros de téléphone internationaux.",
     "analyser, normaliser, formater, est_valide, indicatif, regions, Numero, e164, national, international.",
     ["Inspiré de phonenumbers, écrit en Frython pur ; tables intégrées pour plusieurs régions, sans accès disque.",
      "<code>normaliser(texte)</code> renvoie le format E.164 ; <code>formater(texte, style)</code> accepte international, national ou e164.",
      "Séparateurs espaces, points, tirets, parenthèses et barres obliques ; préfixe <code>00</code> converti en <code>+</code>."],
     "telephones phonenumbers numero telephone e164 international national validation format data cli"),
    ("jetons", "je", "crypto web",
     "Jetons JWT signés en HS256 et vérifiés sans dépendance : SHA-256, HMAC et base64url intégrés.",
     "signer, verifier, est_valide.",
     ["Inspiré de PyJWT et jose, écrit en Frython pur ; seul HS256 est accepté et l'algorithme <code>none</code> est refusé.",
      "<code>signer(charge, cle, options)</code> signe un dictionnaire en JWT HS256 ; <code>verifier</code> contrôle la signature, <code>exp</code>, <code>nbf</code>, <code>iss</code>, <code>aud</code> et <code>exiger</code>.",
      "Signature comparée à temps constant ; erreurs explicites <code>ErreurValeur</code>."],
     "jetons jwt hs256 pyjwt jose signer verifier signature jeton hmac sha256 crypto web"),
    ("motifs_noms", "mn", "cli data",
     "Correspondance de noms avec jokers *, ?, classes [abc] et [a-z], et classes inversées.",
     "preparer, Motif, correspond, filtrer, compter, premier, valide, est_valide.",
     ["Inspiré de fnmatch et wcmatch, écrit en Frython pur ; un <code>Motif</code> préparé est réutilisable.",
      "<code>preparer(motif, insensible_casse)</code> renvoie un <code>Motif</code> avec <code>correspond</code>, <code>filtrer</code> et <code>compter</code>.",
      "Jokers : <code>*</code>, <code>?</code>, <code>[abc]</code>, <code>[a-z]</code>, <code>[!abc]</code> et <code>[^abc]</code>."],
     "motifs noms fnmatch wcmatch joker wildcard correspond filtrer preparer noms cli data"),
    ("pytorch", "py", "data",
     "Tenseurs, différentiation automatique, couches, softmax, SGD et petits réseaux de neurones (non officiel, écrit par Artleboss2).",
     "Tenseur, tenseur, zeros, uns, aleatoire, forme, vers_liste, detacher, effacer_grad, ajouter, soustraire, multiplier, produit_matriciel, transposee, somme, moyenne, relu, softmax, log_softmax, entropie_croisee, retropropager, Lineaire, ReLU, Sequence, SGD, entrainer, probabilites, predire, exactitude, encoder_etiquettes.",
     ["<strong>Paquet non officiel</strong> écrit par Arthur Godart (@Artleboss2), sans affiliation ni approbation du projet PyTorch officiel ; ce n'est pas le dépôt PyTorch.",
      "Tenseurs à deux dimensions avec gradient automatique (<code>requires_grad=Vrai</code>), couches <code>Lineaire</code>, <code>ReLU</code>, <code>Sequence</code>, optimiseur <code>SGD</code> avec momentum et pénalité L2.",
      "Exemple : <code>frython --install pytorch</code> puis <code>importer pytorch</code> ; la démonstration du dépôt entraîne un petit réseau sur XOR et une classification."],
     "pytorch tenseurs autograd gradient reseau neurones softmax entropie croisee sgd lineaire relu data non officiel"),
    ("transformers", "tf", "data",
     "Tokenizer BPE, attention masquée, blocs transformeurs et classeur de texte (non officiel, écrit par Artleboss2).",
     "Tokenizer, entrainer_tokenizer, encodage_positionnel, softmax_lignes, masque_causal, poids_attention, attention, normalisation_couche, poids_bloc, attention_multi_tetes, bloc_encodeur, ModeleTexte, ClasseurTexte.",
     ["<strong>Paquet non officiel</strong> écrit par Arthur Godart (@Artleboss2), sans affiliation ni approbation du projet Hugging Face Transformers officiel ; ce n'est pas le dépôt officiel.",
      "Tokenizer BPE entraînable, attention causale masquée, bloc encodeur avec attention multi-têtes et normalisation, et <code>ClasseurTexte</code> pour classer de courtes phrases.",
      "Exemple : <code>frython --install transformers</code> puis <code>importer transformers</code> ; la démonstration classe des phrases et prédit des mots."],
     "transformers hugging face tokenizer bpe attention masquee multi tetes encodeur transformeur classification texte data non officiel"),
    ("scikit_learn", "sk", "data",
     "Arbre CART, forêt aléatoire, Bayes, régressions, KMeans, Pipeline et validation croisée (non officiel, écrit par Artleboss2).",
     "Normaliseur, KPlusProchesVoisins, NaifBayesMultinomial, ArbreDecision, ForetAleatoire, RegressionLineaire, RegressionLogistique, KMeans, Pipeline, exactitude_score, matrice_confusion, precision_score, rappel_score, f1_score, erreur_quadratique_moyenne, r2_score, diviser_apprentissage_test, valider_croisee.",
     ["<strong>Paquet non officiel</strong> écrit par Arthur Godart (@Artleboss2), sans affiliation ni approbation du projet scikit-learn officiel ; ce n'est pas le dépôt scikit-learn.",
      "Apprentissage supervisé et non supervisé : k plus proches voisins, Bayes multinomial, arbre CART, forêt aléatoire, régressions, KMeans, <code>Pipeline</code>, métriques et validation croisée.",
      "Exemple : <code>frython --install scikit_learn</code> puis <code>importer scikit_learn</code> ; distinct du paquet <code>apprentissage</code>, plus complet."],
     "scikit learn sklearn arbre cart foret aleatoire bayes regression logistique lineaire kmeans pipeline validation croisee metriques data non officiel"),
    ("langgraph", "lg", "data cli",
     "Graphes d'états, routage conditionnel, branches parallèles, points de contrôle et reprise (non officiel, écrit par Artleboss2).",
     "DEBUT, FIN, reducteur_remplacer, reducteur_ajouter, reducteur_unique, reducteur_fusionner, reducteur_additionner, reducteur_maximum, reducteur_minimum, Memoire, GrapheEtat, GrapheCompile, invoke, reprendre, flux, point, diagramme_mermaid.",
     ["<strong>Paquet non officiel</strong> écrit par Arthur Godart (@Artleboss2), sans affiliation ni approbation du projet LangGraph officiel ; ce n'est pas le dépôt LangGraph.",
      "Nœuds, arêtes, routage conditionnel, branches parallèles, réducteurs d'état, suspension avant un nœud, mémoire de points de contrôle en RAM et reprise d'un fil.",
      "Exemple : <code>frython --install langgraph</code> puis <code>importer langgraph</code> ; <code>GrapheEtat(...).finaliser().invoke(etat)</code> et diagramme Mermaid."],
     "langgraph graphe etats noeuds aretes conditionnel parallele reducteur memoire point controle reprise interruption mermaid agents data cli non officiel"),
]

_PAQUETS_15_NOUVEAUX = {
    "analyse_numerique", "analyse_reseau", "apprentissage", "arguments_cli", "chiffrement",
    "donnees_fictives", "gabarits", "graphes", "graphiques_texte", "liens_web", "matrices",
    "processeur", "requetes_sql", "schemas", "tableaux_donnees",
    "cache_lru", "diff_texte", "etats", "planificateur", "suggestions", "version_semantique",
}

_PAQUETS_30_NOUVEAUX = {
    "affichage_joli", "arbre_prefixes", "automate_mots", "bissection", "chemins_json",
    "collections_triees", "compression", "compteurs", "diff_donnees", "encodage_texte",
    "file_double", "filtres_probabilistes", "fonctionnels", "formats_humains", "formules",
    "hasard", "iterateurs", "jetons", "journal", "jours_feries", "motifs_noms",
    "nombres_decimaux", "nombres_lettres", "similarite", "structure_binaire", "tableau_bits",
    "tas", "telephones", "texte_toml", "xml_simple",
}
_PAQUETS_15_NOUVEAUX |= _PAQUETS_30_NOUVEAUX
_PAQUETS_NON_OFFICIELS = {"pytorch", "transformers", "scikit_learn", "langgraph"}
_PAQUETS_15_NOUVEAUX |= _PAQUETS_NON_OFFICIELS

for _p in FRYFRI_PAQUETS:
    _nom, _icone, _categorie, _resume, _api, _readme, _recherche = _p
    _est_nouveau = _nom in _PAQUETS_15_NOUVEAUX
    _non_officiel = _nom in _PAQUETS_NON_OFFICIELS
    _date_maj = "26 déc. 2026" if (_nom in _PAQUETS_30_NOUVEAUX or _non_officiel) else ("25 déc. 2026" if _est_nouveau else "21 déc. 2026")
    if _non_officiel:
        _badge = "Non officiel · dépôt fryfri"
        _statut = "Paquet non officiel du dépôt Artleboss2/fryfri, écrit par Arthur Godart (@Artleboss2) en Frython pur (aucun appel Python), sans affiliation avec le projet officiel ; installé par frython --install NOM (sans .fy)."
        _histoire = [_date_maj + " — nouveau paquet non officiel écrit par Artleboss2, publié dans le dépôt fryfri."]
    else:
        _badge = "Vérifié · dépôt fryfri"
        _statut = "Paquet du dépôt Artleboss2/fryfri, écrit en Frython pur (aucun appel Python), installé par frython --install NOM (sans .fy)."
        _histoire = [_date_maj + " — nouveau paquet 100 % Frython publié dans le dépôt fryfri." if _est_nouveau else "2.4.0 (21 déc. 2026) — nouveau paquet 100 % Frython publié dans le dépôt fryfri."]
    PACKAGES.append({
        "id": _nom,
        "name": _nom,
        "version": VERSION,
        "badge": _badge,
        "icon": _icone,
        "category": _categorie,
        "license": "MIT",
        "downloads": "Dépôt fryfri",
        "updated": _date_maj,
        "summary": _resume,
        "search": _recherche + " paquet fryfri " + _nom,
        "status": _statut,
        "install": "# Paquet du dépôt Artleboss2/fryfri (nom sans .fy)\nfrython --install " + _nom + "\n\nimporter " + _nom,
        "api": _api,
        "readme": _readme,
        "deps": "Aucune dépendance externe — paquet .fy autonome écrit en Frython pur (aucun appel Python).",
        "history": _histoire,
    })

PKG_MAP = {
    p["id"]: {
        "badge": p["badge"], "name": p["name"], "summary": p["summary"], "version": p["version"],
        "icon": p["icon"], "category": p["category"], "downloads": p["downloads"], "updated": p["updated"],
        "search": p["search"], "license": p["license"], "status": p["status"], "install": p["install"],
        "api": p["api"], "readme": p["readme"], "deps": p["deps"], "history": p["history"],
        "report": REPORT_URL,
    }
    for p in PACKAGES
}

PKG_FILTERS = [("all", "Tous"), ("data", "Data"), ("crypto", "Crypto"), ("cli", "CLI"), ("web", "Web"), ("bdd", "Base de données"), ("gui", "GUI"), ("tests", "Tests")]


def build_packages():
    pills = "".join(
        '<button class="filter-pill%s" type="button" data-pkg-filter="%s">%s</button>'
        % (" is-active" if k == "all" else "", k, e(lbl))
        for k, lbl in PKG_FILTERS
    )
    STATIC_BADGES = ("Vérifié · module natif", "Vérifié · paquet officiel")
    cards = []
    for p in PACKAGES:
        if p["badge"] not in STATIC_BADGES:
            continue
        cards.append(
            f"""<button class="pkg-card reveal" type="button" data-pkg-open="{p['id']}" data-pkg-name="{e(p['name'])}" data-pkg-card data-category="{e(p['category'])}" data-search="{e(p['search'])}" aria-label="Voir le détail de {e(p['name'])}">
  <div class="pkg-card-top"><span class="pkg-icon" aria-hidden="true">{e(p['icon'])}</span><span class="badge badge-success">{icon('shield', 11)} {e(p['badge'])}</span></div>
  <h3>{e(p['name'])} <span class="small muted">v{e(p['version'])}</span></h3>
  <p>{e(p['summary'])}</p>
  <div class="pkg-meta">
    <span class="verified">{icon('shield', 11)} Vérifié</span>
    <span>{e(p['license'])}</span>
    <span>{e(p['downloads'])}</span>
    <span>{e(p['updated'])}</span>
  </div>
</button>"""
        )

    cmd_install = r"""frython --install geometrie        # paquet du dépôt fryfri, nom sans .fy
frython --ajouter-paquet .\mon_paquet   # paquet local : dossier avec __init__.fy ou fichier .fy
frython --paquets                       # liste les paquets installés et les chemins
frython --retirer-paquet mon_paquet     # retire un enfant direct de ~/.frython/paquets"""

    nb_bibliotheque = sum(1 for p in PACKAGES if p["badge"] == "Vérifié · paquet officiel")
    nb_fryfri = len(PACKAGES) - NB_MODULES_NATIFS - nb_bibliotheque
    nb_paquets = nb_bibliotheque + nb_fryfri
    noms_fryfri = sorted(p[0] for p in FRYFRI_PAQUETS)
    nouveaux_noms = [n for n in noms_fryfri if n in _PAQUETS_15_NOUVEAUX]
    liste_nouveaux = ", ".join("<code>%s</code>" % n for n in nouveaux_noms)
    tous_liens = ", ".join("<code>%s</code>" % n for n in noms_fryfri)
    live_css = (
        ".pkg-live-bar{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px;margin:18px 0 14px}"
        ".pkg-live-status{margin:0;font-size:.9rem;color:var(--text-2);flex:1;min-width:220px}"
        ".pkg-live-message{margin:0;color:var(--text-2);font-size:.9rem}"
        ".pkg-live-message a{color:var(--primary-bright)}"
        "@media (max-width:640px){.pkg-live-bar{align-items:flex-start;flex-direction:column}}"
    )
    body = page_hero(
        "Registre de packages",
        f"Le catalogue des briques Frython : 5 modules natifs vérifiés, {nb_bibliotheque} paquets officiels .fy livrés dans bibliotheque/ et {nb_fryfri} paquets du dépôt fryfri (100 % Frython, dont 4 non officiels) plus l'exemple. Le registre communautaire n'est pas encore ouvert — aucune statistique fictive ici.",
        [("Accueil", ""), ("Packages", None)],
        meta_html=f'<span class="badge badge-warning">Registre communautaire en préparation</span><span class="badge">{len(PACKAGES)} entrées au catalogue</span><span class="badge badge-muted">Frython {VERSION}</span>',
        rel="../",
    ) + f"""
<div class="container">
  {callout("info", "<p><strong>Ce catalogue est réel.</strong> Le registre communautaire n'est pas ouvert. Les 5 modules natifs et les " + str(nb_bibliotheque) + " paquets officiels livrés dans Frython gardent une carte fixe ; les " + str(nb_fryfri + 1) + " autres entrées du dépôt <code>fryfri</code> — " + str(nb_fryfri) + " paquets 100 % Frython (dont " + str(len(nouveaux_noms)) + " nouveaux, installés avec <code>frython --install NOM</code>, sans <code>.fy</code>, et 4 paquets non officiels écrits par Artleboss2 : <code>pytorch</code>, <code>transformers</code>, <code>scikit_learn</code>, <code>langgraph</code>) et l'exemple — sont ajoutées et retirées automatiquement depuis GitHub. Seule la catégorie GUI n'a pas encore de paquet.</p>")}

  <section class="section" id="paquets-en-direct" data-repo-live data-repo="Artleboss2/fryfri" data-branch="main">
    <div class="section-head">
      <div class="eyebrow">Catalogue en direct</div>
      <h2>Les cartes des paquets du dépôt <code>fryfri</code></h2>
      <p>Les cartes des paquets du dépôt <a href="https://github.com/Artleboss2/fryfri/tree/main/paquets" target="_blank" rel="noopener">Artleboss2/fryfri</a> sont lues à l'instant dans le dépôt : un paquet ajouté ou retiré apparaît ou disparaît sans reconstruire le site. Cliquez sur une carte pour ouvrir sa fiche ; un paquet sans fiche détaillée ouvre son dossier GitHub.</p>
    </div>
    <div class="pkg-live-bar">
      <p class="pkg-live-status" data-repo-live-status aria-live="polite">Chargement des paquets du dépôt…</p>
      <button class="btn btn-secondary btn-sm" type="button" data-repo-live-refresh>Actualiser</button>
    </div>
    <div class="pkg-toolbar">
      <div class="pkg-search">{icon('search', 15)}<input type="search" placeholder="Rechercher un module, une fonction…" data-pkg-search aria-label="Rechercher dans le catalogue"></div>
      <div class="search-filters" role="group" aria-label="Filtrer par catégorie">{pills}</div>
    </div>
    <div class="pkg-grid" data-reveal-group data-repo-live-grid>
      {''.join(cards)}
      <div class="pkg-empty" data-pkg-empty hidden>Aucun paquet dans cette catégorie pour le moment. Le registre communautaire n'est pas encore ouvert : seuls les modules natifs et les paquets officiels (bibliothèque et dépôt fryfri) sont proposés.</div>
    </div>
    <p class="small muted mt-2">Cliquez sur une carte pour afficher la fiche d'un paquet (README, commande d'installation, dépendances et historique). Les cartes des paquets du dépôt sont relues à chaque visite, avec un cache de session de cinq minutes ; les paquets sans fiche détaillée renvoient vers GitHub. Badge « Vérifié » : contenu officiel livré avec Frython {VERSION}, pas une validation de tiers.</p>
    <noscript><p class="callout callout-info">JavaScript est désactivé : les cartes des paquets du dépôt <code>fryfri</code> ne peuvent pas se charger. Les modules natifs et les paquets officiels restent affichés ; consultez directement le <a href="https://github.com/Artleboss2/fryfri/tree/main/paquets">dépôt fryfri</a> pour le reste.</p></noscript>
  </section>

  <section class="section" id="installer-paquet">
    <div class="section-head">
      <div class="eyebrow">Paquets .fy</div>
      <h2>Un paquet, c'est un dossier avec <code>__init__.fy</code>.</h2>
      <p>Frython charge des modules <code>.fy</code> et des paquets de dossiers, imbriqués sur plusieurs niveaux, avec un cache de modules. Les paquets Python externes (pip) ne sont pas chargeables.</p>
    </div>
    {code_block(cmd_install, "powershell", "PowerShell")}
    <p><code>frython --install NOM</code> installe un paquet du dépôt <code>Artleboss2/fryfri</code> par son nom seul, sans <code>.fy</code> ; un argument en <code>.fy</code> ou un chemin est refusé et renvoie vers <code>frython --ajouter-paquet</code> pour un paquet local. Le dépôt compte {nb_paquets + 1} paquets : les 13 paquets officiels, <code>exemple</code> et {nb_fryfri} paquets 100 % Frython, dont les {len(nouveaux_noms)} nouveaux ({liste_nouveaux}), tous écrits en Frython pur, sans aucun appel Python. Les {nb_fryfri} paquets du dépôt présents dans le catalogue : {tous_liens}. Les paquets <code>pytorch</code>, <code>transformers</code>, <code>scikit_learn</code> et <code>langgraph</code> sont non officiels : ils sont écrits par Artleboss2, sans affiliation avec les projets officiels.</p>
    {callout("warning", "<p><strong>Limites.</strong> Les packages namespace et les modules <code>.py</code> compatibles sont pris en charge depuis la 2.3.0. Pas d'API <code>Thread</code> générique (le multithread passe par <code>parallelisme.*</code>), paquets Python externes exigeant CPython ou des extensions C non chargeables. Depuis la 2.2.1, <code>--retirer-paquet</code> n'accepte qu'un nom d'enfant direct de <code>~/.frython/paquets</code>.</p>")}
    <div class="two-col mt-3">
      <div class="dl-card">
        <h3>{icon('package', 16)} Publier un paquet</h3>
        <p>Le registre communautaire n'est pas encore ouvert : aucune publication ni compte développeur n'est disponible. En attendant, partagez votre module sur GitHub et signalez-le dans les <a href="{ISSUES}" target="_blank" rel="noopener">issues</a>.</p>
      </div>
      <div class="dl-card">
        <h3>{icon('alert', 16)} Signaler un abus ou une faille</h3>
        <p>Pour un problème de sécurité dans Frython ou l'un de ses modules, consultez la <a href="../security/">politique de sécurité</a> et évitez de publier un exploit dans une issue publique.</p>
      </div>
    </div>
  </section>
</div>

<div class="modal-overlay" id="pkg-modal" hidden>
  <div class="pkg-modal" role="dialog" aria-modal="true" aria-label="Détail du paquet">
    <button class="modal-close" type="button" data-pkg-close aria-label="Fermer le détail">{icon('x', 15)}</button>
    <div id="pkg-modal-body"></div>
  </div>
</div>"""

    pkg_json = json.dumps(PKG_MAP, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")
    page = layout(
        title=f"Packages Frython™ — modules natifs, 13 paquets officiels et {nb_fryfri} paquets fryfri",
        desc=f"Catalogue officiel Frython {VERSION} : 5 modules natifs (regex, empreintes, fichiers, image, parallelisme), 13 paquets officiels .fy et {nb_fryfri + 1} entrées du dépôt fryfri ({nb_fryfri} paquets 100 % Frython, dont {len(nouveaux_noms)} nouveaux et 4 paquets non officiels, et exemple). Cartes des paquets du dépôt lues en direct depuis GitHub, recherche, catégories, README, commande d'installation, dépendances et historique.",
        path="packages/", rel="../", active="packages", body=body,
        extra_head="<style>" + live_css + "</style>\n<script>window.FRYTHON_PACKAGES = " + pkg_json + ";</script>",
        page_js='<script src="{rel}assets/js/packages-live.js?v=' + asset_rev("assets/js/packages-live.js") + '" defer></script>',
    )
    write("packages/index.html", page)

    add("packages", "Packages", "Registre de packages Frython", f"Catalogue vérifié des 5 modules natifs, des 13 paquets officiels .fy de la bibliothèque et des {nb_fryfri + 1} entrées du dépôt fryfri ({nb_fryfri} paquets 100 % Frython, dont {len(nouveaux_noms)} nouveaux et 4 paquets non officiels, et exemple). Cartes des paquets du dépôt lues en direct depuis GitHub.", "packages/", body="packages registre modules natifs paquets officiels bibliotheque fryfri en direct github statistiques geometrie probabilites chaines structures algorithmes fractions csv_simple dates validation markdown_simple unites pourcentages regex empreintes fichiers image parallelisme " + " ".join(noms_fryfri) + " analyse numerique scientifique scipy reseau nmap python-nmap scan apprentissage scikit-learn ia matrices numpy tableaux pandas graphes networkx gabarits jinja2 requetes sql sqlite sqlalchemy base de donnees arguments cli argparse click graphiques matplotlib chiffrement cryptography crypto schemas pydantic donnees fictives faker processeur unicorn emulateur liens web requests urllib cache lru version semantique diff texte suggestions levenshtein planificateur cron etats machine mermaid", tags="packages registre modules paquets en direct github")
    for p in PACKAGES:
        add("packages", "Packages › " + p["name"], f"{p['name']} — {p['badge']}", p["summary"], "packages/", body=p["search"] + " " + strip_html(" ".join(p["readme"])) + " " + p["api"], tags="package module " + p["category"])


# ---------------------------------------------------------------------------
# Communauté
# ---------------------------------------------------------------------------
def build_community():
    channels = [
        ("mail", "Contact général", "Questions générales, partenariats, demandes légales et protection des renseignements personnels : " + EMAIL_CONTACT + ".", "Écrire un e-mail", "mailto:" + EMAIL_CONTACT, ""),
        ("send", "Support technique", "Un souci pour installer ou utiliser Frython ? Écrivez à " + EMAIL_SUPPORT + " en précisant votre version (frython --version) et votre système.", "Écrire au support", "mailto:" + EMAIL_SUPPORT, ""),
        ("shield", "Sécurité", "Pour signaler une vulnérabilité de manière responsable : " + EMAIL_SECURITY + " (aucune clé PGP publiée à ce jour).", "Signaler une faille", "mailto:" + EMAIL_SECURITY, ""),
        ("github", "Issues GitHub", "Le canal public pour les bugs reproductibles et les demandes de fonctionnalités. Réponses publiques, sans compte séparé.", "Ouvrir les issues", ISSUES, ""),
        ("branch", "Dépôt & Pull Requests", "Code source Rust, exemples, tests et documentation. Les contributions passent par des pull requests relues par le mainteneur.", "Voir le dépôt", REPO, ""),
        ("rss", "Blog & flux RSS", "Notes de version, articles techniques et annonces du projet. Le flux RSS se lit dans n'importe quel agrégateur, sans inscription.", "Lire le blog", "../blog/", ""),
        ("award", "Releases GitHub", "Chaque version stable est publiée avec ses notes, l'installateur Windows, frython.exe et SHA256SUMS.txt.", "Voir les versions", RELEASES, ""),
        ("message", "Discord", "Aucun serveur Discord officiel n'est ouvert à ce jour. Ce canal sera annoncé ici lorsqu'il existera réellement.", "Bientôt", None, "is-muted"),
        ("globe", "Forum", "Pas de forum séparé pour le moment : les questions ouvertes se posent dans les GitHub Discussions.", "Bientôt", None, "is-muted"),
        ("users", "GitHub Discussions", "Questions ouvertes, idées, retours d'utilisation et partage de projets. Les bugs reproductibles et demandes de fonctionnalités restent dans les issues.", "Ouvrir les Discussions", DISCUSSIONS, ""),
        ("send", "Mastodon / X", "Aucun compte officiel sur les réseaux sociaux à ce jour. Le flux RSS et les releases sont les sources fiables.", "Bientôt", None, "is-muted"),
    ]
    channel_cards = []
    for ic, title, desc, cta, href, extra in channels:
        if href:
            cible = '' if href.startswith('mailto:') else ' target="_blank" rel="noopener"'
            fleche = 'arrow-right' if href.startswith('mailto:') else 'arrow-up-right'
            channel_cards.append(
                f'<a class="channel-card reveal" href="{href}"{cible}><div class="channel-icon">{icon(ic, 17)}</div><h3>{e(title)}</h3><p>{e(desc)}</p><span class="text-link">{e(cta)} {icon(fleche, 13)}</span></a>'
            )
        else:
            channel_cards.append(
                f'<div class="channel-card reveal {extra}"><div class="channel-icon">{icon(ic, 17)}</div><h3>{e(title)} <span class="badge badge-muted">Bientôt</span></h3><p>{e(desc)}</p></div>'
            )

    steps = [
        ("Forker et cloner", "Créez un fork du dépôt GitHub, puis clonez-le et créez une branche descriptive : <code>git checkout -b fonctionnalite/ma-fonctionnalite</code>."),
        ("Compiler et tester", "Rust stable requis. Compilez avec <code>cargo build --release</code> dans <code>natif/</code>, puis lancez les trois suites <code>tests_natif/test_langage.fy</code>, <code>test_rapide.fy</code> et <code>test_modules.fy</code>."),
        ("Proposer une modification", "Commits clairs, un changement par PR, tests et documentation mis à jour. Ouvrez la pull request et décrivez le problème résolu."),
        ("Proposer une RFC", "Pour une évolution du langage, ouvrez une issue préfixée <code>[RFC]</code> : motivation, syntaxe envisagée, compatibilité et alternatives. Les décisions sont publiques."),
    ]
    steps_html = "".join(
        f'<div class="step-card reveal"><span class="step-num">{i + 1}</span><h3>{t}</h3><p>{p}</p></div>' for i, (t, p) in enumerate(steps)
    )
    contrib_cmd = r"""git clone https://github.com/Artleboss2/frython.git
cd frython/natif
cargo build --release
./target/release/frython ../tests_natif/test_langage.fy
./target/release/frython ../tests_natif/test_rapide.fy
./target/release/frython ../tests_natif/test_modules.fy"""

    events_callout = callout("info", "<p><strong>Aucun meetup, atelier ou conférence officielle n'est programmé à ce jour.</strong> Le projet vient de publier Frython " + VERSION + " et n'a pas encore de communauté événementielle. Pour être informé, suivez les <a href='" + RELEASES + "' target='_blank' rel='noopener'>releases GitHub</a> ou le <a href='../feed.xml'>flux RSS</a> — nous n'annonçons pas d'événements fictifs.</p>")

    body = page_hero(
        "Communauté & gouvernance",
        "Un projet open source français, encore jeune et transparent sur ce qui existe. Voici les canaux réels, le parcours de contribution, la gouvernance actuelle et les jalons du projet.",
        [("Accueil", ""), ("Communauté", None)],
        meta_html=f'<span class="badge badge-success">E-mails officiels : {EMAIL_CONTACT}</span><span class="badge badge-success">Issues GitHub actives</span><span class="badge badge-success">Discussions GitHub actives</span><span class="badge badge-success">GitHub Sponsors ouvert</span><span class="badge">Licence MIT</span>',
        rel="../",
    ) + f"""
<div class="container">
  <section class="section" id="canaux" style="padding-top:20px">
    <div class="section-head">
      <div class="eyebrow">Canaux officiels</div>
      <h2>Où échanger dès aujourd'hui</h2>
      <p>Seuls les canaux marqués comme actifs sont opérés par le projet. Les autres sont listés avec la mention « Bientôt » pour éviter toute confusion.</p>
    </div>
    <div class="channel-grid" data-reveal-group>{''.join(channel_cards)}</div>
  </section>

  <section class="section" id="contribuer">
    <div class="section-head">
      <div class="eyebrow">Devenir contributeur</div>
      <h2>De l'idée à la pull request</h2>
      <p>Vous n'avez pas besoin d'être expert Rust : tester Frython sur vos scripts, corriger la documentation, proposer un exemple ou un paquet <code>.fy</code> sont déjà des contributions précieuses.</p>
    </div>
    <div class="steps-grid" data-reveal-group>{steps_html}</div>
    <div class="mt-4">{code_block(contrib_cmd, "shell", "terminal")}</div>
    <p class="small muted mt-2">Pour les données des gros benchmarks : <code>python benchmarks/preparer_donnees.py</code>. Les tests de l'ancien paquet Python 1.x se lancent avec <code>python -m unittest tests/test_frython.py -v</code>. Vous pouvez aussi consulter les <a href="{REPO}/issues" target="_blank" rel="noopener">issues ouvertes</a> et le <a href="../docs/#contribuer">guide de contribution</a>.</p>
  </section>

  <section class="section" id="gouvernance">
    <div class="section-head">
      <div class="eyebrow">Core Team &amp; gouvernance</div>
      <h2>Une gouvernance simple et lisible</h2>
      <p>Frython n'a ni fondation ni Core Team élargie à ce jour. Voici comment le projet est réellement organisé.</p>
    </div>
    <div class="two-col">
      <div class="dl-card">
        <h3>{icon('users', 16)} Mainteneur</h3>
        <p><strong>Arthur Godart</strong> (<a href="https://github.com/Artleboss2" target="_blank" rel="noopener">@Artleboss2</a>) est le créateur et l'unique mainteneur du projet. Il relit les contributions, publie les versions et arbitre les choix techniques.</p>
        <p class="small muted">Le projet est porté à titre personnel ; aucune entité juridique n'a été constituée.</p>
      </div>
      <div class="dl-card">
        <h3>{icon('scale', 16)} Décisions &amp; transparence</h3>
        <ul>
          <li>Les décisions techniques se prennent publiquement dans les issues, les pull requests et les Discussions GitHub.</li>
          <li>Les évolutions importantes passent par une RFC (<code>[RFC]</code>) pour documenter le pour et le contre.</li>
          <li>Les performances sont publiées avec leur méthodologie et la note de mesure sur les modules natifs.</li>
          <li>La licence MIT et le <a href="../legal/code-of-conduct/">code de conduite</a> s'appliquent à tous, mainteneur compris.</li>
        </ul>
      </div>
    </div>
    <div class="two-col mt-3">
      <div class="dl-card">
        <h3>{icon('shield', 16)} Sécurité &amp; conduite</h3>
        <p>Les failles se signalent de manière responsable à <a href="mailto:{EMAIL_SECURITY}">{EMAIL_SECURITY}</a> selon la <a href="../security/">politique de sécurité</a> (pas de clé PGP publiée à ce jour). Les comportements inacceptables sont traités via <a href="mailto:{EMAIL_CONTACT}">{EMAIL_CONTACT}</a> et le <a href="../legal/code-of-conduct/">code de conduite</a>.</p>
      </div>
      <div class="dl-card">
        <h3>{icon('sparkles', 16)} Avec les IA</h3>
        <p>Frython est pensé pour les assistants : <a href="../llms.txt">llms.txt</a> et <a href="../llms-full.txt">llms-full.txt</a> décrivent la syntaxe, les modules natifs et les limites réelles du langage.</p>
      </div>
    </div>
  </section>

  <section class="section" id="evenements">
    <div class="section-head">
      <div class="eyebrow">Événements &amp; jalons</div>
      <h2>Pas d'agenda chargé — des versions réelles</h2>
    </div>
    {events_callout}
    <div class="timeline mt-3">
      {''.join(f'<div class="timeline-item reveal"><span class="timeline-date">{e(c["date"])} · {e(c["tag"])}</span><div><h3><a href="{c["href"]}" target="_blank" rel="noopener">{e(c["title"])}</a></h3><p>{e(c["text"])}</p></div></div>' for c in CHANGELOG)}
    </div>
  </section>

  <section class="section" id="sponsors">
    <div class="section-head">
      <div class="eyebrow">Sponsors &amp; partenaires</div>
      <h2>GitHub Sponsors est ouvert.</h2>
      <p>Le programme GitHub Sponsors d'Arthur Godart (@Artleboss2) est actif. Aucun sponsor n'est encore affiché sur cette page et aucun partenaire n'est annoncé : les soutiens publics apparaissent directement sur GitHub Sponsors.</p>
    </div>
    <div class="dl-grid">
      <div class="dl-card is-recommended">
        <h3>{icon('heart', 16)} Soutenir le projet sans argent</h3>
        <p>Les gestes les plus utiles aujourd'hui :</p>
        <ul>
          <li>donner une étoile au <a href="{REPO}" target="_blank" rel="noopener">dépôt GitHub</a> et en parler autour de vous ;</li>
          <li>répondre aux questions dans les <a href="{DISCUSSIONS}" target="_blank" rel="noopener">Discussions GitHub</a> ;</li>
          <li>tester Frython sur vos scripts et ouvrir des issues précises ;</li>
          <li>corriger la documentation ou proposer un exemple en français.</li>
        </ul>
        <div class="dl-actions"><a class="btn btn-primary magnetic" href="{REPO}" target="_blank" rel="noopener">{icon('github', 15)} Voir le dépôt</a><a class="btn btn-ghost" href="{DISCUSSIONS}" target="_blank" rel="noopener">Ouvrir les Discussions</a></div>
      </div>
      <div class="dl-card">
        <span class="badge badge-success">Actif</span>
        <h3>{icon('award', 16)} GitHub Sponsors</h3>
        <p>Soutenez le développement de Frython par un don ponctuel ou mensuel via GitHub Sponsors. Le projet ne promet ni contrepartie commerciale ni exposition de logo automatique : les fonds soutiennent le temps de maintenance, les tests et la documentation.</p>
        <p class="small muted">Aucun palier de sponsoring n'est affiché ici. Consultez la page GitHub Sponsors du mainteneur pour les modalités à jour.</p>
        <div class="dl-actions"><a class="btn btn-primary magnetic" href="{SPONSORS}" target="_blank" rel="noopener">{icon('heart', 15)} Ouvrir GitHub Sponsors</a><span class="sponsor-embed">{SPONSOR_BUTTON}</span></div>
      </div>
    </div>
  </section>
</div>"""

    page = layout(
        title="Communauté Frython™ — canaux, contribution, gouvernance et sponsors",
        desc="Canaux officiels Frython (GitHub Issues, Discussions, Releases, RSS), parcours de contribution pas à pas, gouvernance, calendrier des jalons et GitHub Sponsors.",
        path="community/", rel="../", active="community", body=body,
    )
    write("community/index.html", page)

    add("community", "Communauté", "Communauté & gouvernance Frython", "Canaux officiels (GitHub Issues, Discussions, releases, RSS), contribution, gouvernance, jalons et GitHub Sponsors.", "community/", body="communauté community canaux discord forum discussions github issues contribuer contribution rfc gouvernance core team événements sponsors github sponsors dons soutien", tags="communauté contribuer gouvernance")
    add("community", "Communauté · Contribuer", "Devenir contributeur Frython", "Forker, compiler avec Cargo, lancer les tests natifs, ouvrir une pull request ou proposer une RFC.", "community/#contribuer", body="contribuer fork pull request rfc compiler cargo tests tester")
    add("community", "Communauté · Gouvernance", "Gouvernance et Core Team", "Arthur Godart mainteneur ; décisions publiques sur GitHub, RFC, code de conduite.", "community/#gouvernance", body="gouvernance core team mainteneur fondation décisions")
    add("community", "Communauté · Sponsors", "Sponsors et soutien", "GitHub Sponsors ouvert ; donner une étoile, participer aux Discussions, contribuer et partager.", "community/#sponsors", body="sponsors soutien github sponsors dons financement partenaires étoile github")


# ---------------------------------------------------------------------------
# Blog
# ---------------------------------------------------------------------------
def build_blog():
    pills = '<button class="filter-pill is-active" type="button" data-post-filter="all">Tous</button>' + "".join(
        '<button class="filter-pill" type="button" data-post-filter="%s">%s</button>' % (k, e(lbl)) for k, lbl in CATEGORIES
    )
    featured_code = code_block(
        '''frython --update
frython --install geometrie''',
        "powershell", "PowerShell", compact=True,
    )

    cards = []
    for a in ARTICLES:
        if a["featured"]:
            continue
        cards.append(
            f"""<a class="post-card reveal" href="{a['slug']}/" data-post-card data-category="{a['category']}">
  <div class="post-meta"><span class="cat">{e(a['category_label'])}</span><span>{e(a['date_fr'])}</span><span>{e(a['read_time'])}</span></div>
  <h3>{e(a['title'])}</h3>
  <p>{e(a['excerpt'])}</p>
  <span class="read">Lire l'article {icon('arrow-right', 13)}</span>
</a>"""
        )

    featured = f"""<article class="blog-featured reveal">
  <div>
    <div class="post-meta"><span class="cat">À la une · {e(FEATURED['category_label'])}</span><span>{e(FEATURED['date_fr'])}</span><span>{e(FEATURED['read_time'])}</span></div>
    <h2><a href="{FEATURED['slug']}/" style="color:inherit;text-decoration:none">{e(FEATURED['title'])}</a></h2>
    <p>{e(FEATURED['excerpt'])}</p>
    <a class="btn btn-primary magnetic" href="{FEATURED['slug']}/">{icon('book', 15)} Lire l'article</a>
  </div>
  <div class="spotlight-card" style="padding:8px">
    {featured_code}
    <p class="small muted" style="margin:10px 8px 4px">Téléchargeur natif 3.5.1 : WinHTTP sans curl, reprise Range, réessais et segments parallèles au-delà de 16 Mio.</p>
  </div>
</article>"""

    timeline = "".join(
        f'<div class="timeline-item reveal"><span class="timeline-date">{e(c["date"])} · {e(c["tag"])}</span><div><h3><a href="{c["href"]}" target="_blank" rel="noopener">{e(c["title"])}</a></h3><p>{e(c["text"])}</p></div></div>'
        for c in CHANGELOG
    )

    body = page_hero(
        "Blog, annonces &amp; changelog",
        "Notes de version, plongées d'ingénierie et tutoriels pour comprendre ce que Frython fait réellement — avec sa méthodologie, ses limites et ses chiffres.",
        [("Accueil", ""), ("Blog", None)],
        meta_html='<span class="badge badge-success">Flux RSS disponible</span><span class="badge">Publié par Arthur Godart</span>',
        rel="../",
    ) + f"""
<div class="container">
  {featured}

  <div class="pkg-toolbar">
    <div class="section-head" style="margin-bottom:0"><div class="eyebrow">Tous les articles</div><h2 style="margin:6px 0 0">Derniers articles</h2></div>
    <div class="search-filters" role="group" aria-label="Filtrer les articles par catégorie">{pills}</div>
  </div>
  <div class="post-grid" data-reveal-group>{''.join(cards)}</div>

  <div class="dl-grid mt-4" id="newsletter">
    <div class="dl-card is-recommended">
      <span class="badge badge-success">Flux RSS</span>
      <h3>Suivre les annonces sans compte</h3>
      <p>Le blog publie un flux RSS 2.0 standard, lisible dans n'importe quel agrégateur (Thunderbird, Feedly, NetNewsWire…). Aucun e-mail, aucun compte, aucun traceur : le flux est un simple fichier XML statique.</p>
      {code_block("../feed.xml", "text", "Flux RSS", compact=True)}
      <div class="dl-actions">
        <a class="btn btn-primary magnetic" href="../feed.xml">{icon('rss', 15)} S'abonner au flux RSS</a>
        <a class="btn btn-ghost" href="{RELEASES}" target="_blank" rel="noopener">Releases GitHub</a>
      </div>
    </div>
    <div class="dl-card">
      <span class="badge badge-muted">Bientôt</span>
      <h3>Lettre mensuelle</h3>
      <p>La newsletter mensuelle n'est pas encore ouverte : aucun service d'envoi, aucun formulaire et aucune base d'e-mails ne sont en place. Nous ne demandons donc aucune adresse et ne promettons pas de « double opt-in » qui n'existerait pas.</p>
      <p>Lorsqu'un service d'envoi sera choisi, cette page indiquera le prestataire, la politique de confidentialité et le mécanisme de confirmation par e-mail avant toute collecte.</p>
      <div class="dl-actions">
        <a class="btn btn-ghost btn-sm" href="../legal/privacy/">Politique de confidentialité</a>
        <a class="btn btn-ghost btn-sm" href="../legal/cookies/">Cookies</a>
      </div>
    </div>
  </div>

  <section class="section" id="changelog">
    <div class="section-head">
      <div class="eyebrow">Changelog</div>
      <h2>Notes de version &amp; migration</h2>
      <p>Chronologie des versions publiées. Pour migrer depuis la 3.4.x, remplacez le binaire ou relancez l'installateur : la 3.5.0 affine la mémoire (textes Rc<Box<str>>, listes compactes unifiées, benchmark texte) et allège frython.exe ; la 3.5.1 passe au téléchargement natif WinHTTP (sans curl), met à jour frython.exe et fryfri.exe ensemble et installe fryfri.exe automatiquement au besoin, sans rupture de syntaxe.</p>
    </div>
    <div class="timeline reveal">{timeline}</div>
  </section>
</div>"""

    jsonld = {
        "@context": "https://schema.org",
        "@type": "Blog",
        "name": "Blog Frython",
        "url": SITE + "blog/",
        "inLanguage": "fr-FR",
        "description": "Notes de version, ingénierie, tutoriels et sécurité autour du langage Frython.",
        "blogPost": [
            {"@type": "BlogPosting", "headline": a["title"], "url": SITE + a["path"], "datePublished": a["date_iso"]}
            for a in ARTICLES
        ],
    }
    page = layout(
        title="Blog Frython™ — annonces, ingénierie, tutoriels et changelog",
        desc=f"Articles Frython : sortie de la {VERSION}, palier entier et modules natifs, anatomie de la VM, analyse de journaux avec regex et threads, sécurité des paquets, feuille de route.",
        path="blog/", rel="../", active="blog", body=body, jsonld=jsonld,
    )
    write("blog/index.html", page)

    add("blog", "Blog", "Blog, annonces & changelog Frython", "Article à la une, grille filtrable par catégorie, flux RSS, newsletter à venir et chronologie des versions.", "blog/", body="blog annonces changelog releases ingénierie tutoriel sécurité communauté flux rss newsletter", tags="blog changelog")
    add("blog", "Blog · Changelog", "Changelog — versions 2.0.0 à 3.5.1", "Notes de version de Frython 3.5.1 (téléchargeur natif WinHTTP sans curl, reprise et segments parallèles, mise à jour de frython.exe et fryfri.exe, secours automatique de fryfri.exe), 3.5.0 (mémoire affinée : textes Rc<Box<str>>, benchmark texte, listes compactes unifiées, CI garde-fou), 3.4.0 (listes compactes, valeurs 16 octets, tri en place) et 2.4.0, 2.3.0, 2.2.1, 2.2.0, 2.1.1, 2.1.0 et 2.0.0 avec points de migration.", "blog/#changelog", body="changelog versions 3.5.1 3.5.0 3.4.0 2.4.0 2.3.0 2.2.1 2.2.0 2.1.1 2.1.0 2.0.0 migration notes mémoire textes listes compactes", tags="changelog versions")
    add("blog", "Blog · RSS", "Flux RSS et lettre mensuelle", "S'abonner au flux RSS 2.0 du blog Frython ; la newsletter n'est pas encore ouverte.", "blog/#newsletter", body="rss flux newsletter lettre mensuelle double opt-in", tags="rss newsletter")

    for a in ARTICLES:
        toc_items = [(s["id"], s["title"]) for s in a["sections"]]
        sections_html = "".join(
            '<h2 id="%s">%s</h2>%s' % (s["id"], e(s["title"]), s["html"]) for s in a["sections"]
        )
        article_body = f"""
<div class="article-shell">
  <div class="article-layout">
    <article>
      <header class="article-header">
        <div class="post-meta"><span class="cat">{e(a['category_label'])}</span><span>{e(a['date_fr'])}</span><span>{e(a['read_time'])} de lecture</span></div>
        <h1>{e(a['title'])}</h1>
        <p class="lead">{e(a['lead'])}</p>
        <div class="post-meta"><span>Par Arthur Godart, mainteneur Frython</span><span>·</span><a href="../">Retour au blog</a></div>
      </header>
      <div class="article-body">{sections_html}</div>
      <div class="dl-actions mt-4">
        <a class="btn btn-secondary btn-sm" href="../">{icon('arrow-left', 14)} Tous les articles</a>
        <a class="btn btn-ghost btn-sm" href="{ISSUES}" target="_blank" rel="noopener">Réagir sur GitHub</a>
      </div>
    </article>
    <aside class="docs-toc" aria-label="Sommaire de l'article">
      <h3>Sur cette page</h3>
      {toc_nav(toc_items)}
      <a class="edit-link" href="{REPO}/issues/new" target="_blank" rel="noopener">{icon('message', 13)} Suggérer une correction</a>
    </aside>
  </div>
</div>"""
        jsonld_article = {
            "@context": "https://schema.org",
            "@type": "BlogPosting",
            "headline": a["title"],
            "description": a["excerpt"],
            "datePublished": a["date_iso"],
            "dateModified": a["date_iso"],
            "inLanguage": "fr-FR",
            "author": {"@type": "Person", "name": "Arthur Godart", "url": "https://github.com/Artleboss2"},
            "publisher": {"@type": "Organization", "name": "Frython", "logo": {"@type": "ImageObject", "url": SITE + "assets/img/icone-512.png"}},
            "mainEntityOfPage": SITE + a["path"],
            "articleSection": a["category_label"],
        }
        page = layout(
            title=a["title"] + " — Blog Frython™",
            desc=a["excerpt"],
            path=a["path"], rel="../../", active="blog", body=article_body,
            jsonld=jsonld_article, og_type="article",
        )
        write(a["path"] + "index.html", page)
        add("blog", "Blog › " + a["category_label"], a["title"], a["excerpt"], a["path"], body=strip_html(sections_html), tags="blog " + a["category"] + " " + a["title"])
