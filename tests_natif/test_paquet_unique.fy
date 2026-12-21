# Test du format de paquet installé par fryfri : paquet_unique/paquet_unique.fy
importer paquet_unique
importer fichiers

affirmer(paquet_unique.doubler(21) == 42)
affirmer(paquet_unique.salutation == "bonjour")
affirmer(paquet_unique.nom == "paquet_unique")
affirmer(longueur(fichiers.dossier_personnel()) > 0)

afficher("Test du paquet unique (format fryfri) OK ✅")
