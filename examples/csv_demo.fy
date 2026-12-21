# csv_demo.fy — Lire et écrire des CSV avec le paquet csv_simple

importer csv_simple
importer fichiers

texte_csv = "nom,ville,note\nAlice,\"Montréal, QC\",15\nBob,\"Québec\",12\nChloé,\"Sherbrooke\",17\n"

afficher("=== Analyse d'un texte CSV ===")
personnes = csv_simple.analyser_texte(texte_csv)
pour personne dans personnes:
    afficher(f"  {personne['nom']:<8} {personne['ville']:<15} note={personne['note']}")

afficher("\n=== Sans en-tête ===")
brut = csv_simple.analyser_texte("a,b,c\n1,2,3\n", ",", Faux)
afficher(brut)

afficher("\n=== Calculs sur les données ===")
total = 0
pour personne dans personnes:
    total += entier(personne["note"])
moyenne = total / longueur(personnes)
afficher(f"Moyenne des notes : {moyenne:.2f}")

afficher("\n=== Export CSV échappé ===")
lignes = [["produit", "description", "prix"]]
lignes.ajouter(["pomme", "Une pomme, juteuse", "1.25"])
lignes.ajouter(["poire", "Poire \"bio\"", "1.50"])
export = csv_simple.vers_csv(lignes)
afficher(export)

afficher("\n=== Aller-retour par fichier temporaire ===")
chemin = fichiers.joindre(fichiers.dossier_temporaire(), "frython_csv_demo.csv")
csv_simple.ecrire_dicts(chemin, personnes, ["nom", "ville", "note"])
relu = csv_simple.lire_fichier(chemin)
afficher("Lignes relues :", longueur(relu))
afficher("Première ville :", relu[0]["ville"])
fichiers.effacer(chemin)

afficher("\n=== Générer un CSV de notes ===")
notes = []
pour i dans intervalle(1, 6):
    notes.ajouter({"eleve": f"Élève {i}", "note": 10 + i})
afficher(csv_simple.dicts_vers_csv(notes, ["eleve", "note"]))
