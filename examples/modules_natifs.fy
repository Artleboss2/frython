# Modules natifs Frython : regex, empreintes, fichiers, image, parallélisme
importer regex
importer empreintes
importer fichiers
importer parallelisme

# Expressions régulières
afficher(regex.trouver_tous("\\d+", "1, 22, 333"))
afficher(regex.remplacer("(\\w+)@(\\w+)", "alice@test", "$2/$1"))

# Empreinte SHA-256
afficher(empreintes.sha256("Frython"))

# Fichier temporaire et lecture ligne par ligne
base = fichiers.dossier_temporaire()
exemple = fichiers.joindre(base, "exemple_frython.txt")
fichiers.ecrire_texte(exemple, "ligne un\nligne deux\n")
f = ouvrir(exemple)
pour ligne dans f:
    afficher("Lu :", ligne.supprimer_espaces())
f.fermer()
fichiers.effacer(exemple)

# Paquet d'exemple livré avec Frython
importer statistiques
afficher("Moyenne :", statistiques.moyenne([2, 4, 6]))
afficher("Coeurs :", parallelisme.nb_coeurs())
