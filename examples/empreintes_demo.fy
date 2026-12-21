# empreintes_demo.fy — SHA-256 natif et hachage parallèle de fichiers

importer empreintes
importer parallelisme
importer fichiers

afficher("=== SHA-256 de chaînes ===")
afficher("sha256('abc') :", empreintes.sha256("abc"))
afficher("sha256('')    :", empreintes.sha256(""))
afficher("sha256('Frython') :", empreintes.sha256("Frython"))
affirmer(empreintes.sha256("abc") == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")

afficher("\n=== Fichiers temporaires ===")
dossier = fichiers.dossier_temporaire()
chemins = []
pour nom, contenu dans [("un.txt", "Bonjour\n"), ("deux.txt", "Frython\n"), ("trois.txt", "SHA-256\n")]:
    chemin = fichiers.joindre(dossier, "frython_empreinte_" + nom)
    fichiers.ecrire_texte(chemin, contenu)
    chemins.ajouter(chemin)
    afficher(f"  {nom} : {empreintes.sha256_fichier(chemin)}")

afficher("\n=== Empreintes en parallèle ===")
resultats = parallelisme.empreintes_fichiers(chemins)
afficher("Nombre de fichiers :", longueur(resultats))
pour chemin, empreinte dans resultats.elements():
    afficher(f"  {fichiers.nom(chemin)} → {empreinte[:16]}…")

afficher("\n=== Détection de doublons ===")
meme = fichiers.joindre(dossier, "frython_empreinte_copie.txt")
fichiers.ecrire_texte(meme, "Bonjour\n")
chemins.ajouter(meme)
resultats = parallelisme.empreintes_fichiers(chemins)
vus = {}
doublons = []
pour chemin, empreinte dans resultats.elements():
    si empreinte dans vus:
        doublons.ajouter((fichiers.nom(vus[empreinte]), fichiers.nom(chemin)))
    sinon:
        vus[empreinte] = chemin
afficher("Doublons détectés :", doublons)

pour chemin dans chemins:
    fichiers.effacer(chemin)

afficher("\nCœurs disponibles :", parallelisme.nb_coeurs())
