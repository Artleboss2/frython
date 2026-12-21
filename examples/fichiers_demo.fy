# fichiers_demo.fy — Explorer et manipuler des fichiers avec le module natif fichiers

importer fichiers

base = fichiers.joindre(fichiers.dossier_temporaire(), "frython_dossier_demo")
fichiers.effacer(base)
fichiers.creer_dossier(base)
sous_dossier = fichiers.joindre(base, "notes")
fichiers.creer_dossier(sous_dossier)

fichiers.ecrire_texte(fichiers.joindre(base, "lisez_moi.txt"), "Bienvenue dans Frython !\n")
fichiers.ecrire_texte(fichiers.joindre(base, "donnees.csv"), "nom,age\nAlice,30\nBob,25\n")
fichiers.ecrire_texte(fichiers.joindre(sous_dossier, "journal.txt"), "ligne 1\nligne 2\n")

afficher("=== Contenu du dossier ===")
afficher("lister(base) :", fichiers.lister(base))
afficher("lister(notes) :", fichiers.lister(sous_dossier))
afficher("parcourir(base) :", fichiers.parcourir(base))

afficher("\n=== Informations sur un fichier ===")
chemin = fichiers.joindre(base, "lisez_moi.txt")
afficher("Chemin :", chemin)
afficher("Nom :", fichiers.nom(chemin))
afficher("Extension :", fichiers.extension(chemin))
afficher("Dossier parent :", fichiers.dossier_parent(chemin))
afficher("Existe :", fichiers.existe(chemin))
afficher("Taille :", fichiers.taille(chemin), "octets")
afficher("Contenu :", fichiers.lire_texte(chemin).supprimer_espaces())

afficher("\n=== Modification ===")
fichiers.ecrire_texte(chemin, "Contenu modifié.\n")
afficher("Nouveau contenu :", fichiers.lire_texte(chemin).supprimer_espaces())
afficher("Taille après modification :", fichiers.taille(chemin), "octets")

afficher("\n=== Nettoyage ===")
fichiers.effacer(base)
afficher("Le dossier existe encore ?", fichiers.existe(base))
