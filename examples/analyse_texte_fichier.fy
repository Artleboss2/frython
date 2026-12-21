# analyse_texte_fichier.fy — Analyser un fichier texte avec fichiers et chaines

importer fichiers
importer chaines

texte = """Frython est un langage de programmation français.
Il est écrit en Rust et ne nécessite pas Python.
Frython est rapide, natif et agréable à apprendre.
Les paquets .fy permettent de réutiliser du code français.
"""

chemin = fichiers.joindre(fichiers.dossier_temporaire(), "frython_analyse_texte.txt")
fichiers.ecrire_texte(chemin, texte)

contenu = fichiers.lire_texte(chemin)
lignes = [l pour l in contenu.diviser("\n") si l.supprimer_espaces() != ""]

afficher("=== Fichier analysé ===")
afficher("Chemin :", fichiers.nom(chemin))
afficher("Octets :", fichiers.taille(chemin))
afficher("Lignes non vides :", longueur(lignes))
afficher("Mots :", chaines.compter_mots(contenu))
afficher("Caractères :", longueur(contenu))
afficher("Voyelles :", chaines.compter_voyelles(contenu))
afficher("Consonnes :", chaines.compter_consonnes(contenu))

afficher("\n=== Mots les plus fréquents ===")
mots = []
pour mot dans contenu.minuscule().diviser():
    propre = "".joindre([c pour c in mot si c.est_alpha()])
    si longueur(propre) > 2:
        mots.ajouter(propre)
frequences = {}
pour mot dans mots:
    frequences[mot] = frequences.obtenir(mot, 0) + 1
classement = trier(frequences.elements(), key=lambda paire: (-paire[1], paire[0]))
pour mot, nombre dans classement[:5]:
    afficher(f"  {mot:<10} {nombre}")

afficher("\n=== Lignes transformées ===")
pour ligne dans lignes:
    afficher("  •", chaines.tronquer(ligne, 50))

afficher("\nSlug du premier mot-clé :", chaines.slugifier("Programmation française"))
fichiers.effacer(chemin)
