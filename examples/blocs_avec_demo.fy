# blocs_avec_demo.fy — Blocs avec (with), gestionnaires de contexte et fichiers

importer fichiers

afficher("=== Gestionnaire de contexte personnalisé ===")
classe Chronometre:
    déf __init__(soi, nom):
        soi.nom = nom
        soi.duree = 0.0

    déf __enter__(soi):
        soi.duree = 0.0
        afficher(f"[{soi.nom}] début")
        retourner soi

    déf __exit__(soi, type_erreur, valeur, trace):
        afficher(f"[{soi.nom}] fin")
        retourner Faux

avec Chronometre("traitement") comme chrono:
    afficher("Travail en cours...")
    resultat = somme(intervalle(1000))

afficher("Résultat :", resultat)

afficher("\n=== Écriture et lecture d'un fichier temporaire ===")
base = fichiers.dossier_temporaire()
chemin = fichiers.joindre(base, "frython_blocs_avec.txt")

avec ouvrir(chemin, "w") comme fichier:
    fichier.ecrire("ligne un\n")
    fichier.ecrire("ligne deux\n")
    fichier.ecrire("ligne trois\n")

avec ouvrir(chemin, "r") comme fichier:
    contenu = fichier.lire()

afficher("Contenu relu :")
afficher(contenu)

afficher("Nombre de lignes :", longueur(contenu.diviser("\n")) - 1)

avec ouvrir(chemin, "a") comme fichier:
    fichier.ecrire("ligne quatre\n")

lignes = []
avec ouvrir(chemin, "r") comme fichier:
    pour ligne dans fichier:
        lignes.ajouter(ligne.supprimer_espaces())

afficher("Lignes :", lignes)
fichiers.effacer(chemin)

afficher("\n=== Gestionnaire qui attrape une erreur ===")
classe Securise:
    déf __enter__(soi):
        return soi

    déf __exit__(soi, type_erreur, valeur, trace):
        si type_erreur != Rien:
            afficher("Erreur interceptée par le contexte :", valeur)
            retourner Vrai
        retourner Faux

avec Securise() comme _:
    lever ErreurValeur("exemple d'erreur")
afficher("Le programme continue après le bloc.")
