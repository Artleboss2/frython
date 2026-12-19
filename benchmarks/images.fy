# Benchmark : filtres d'images par lot (pixels en niveaux de gris, threads natifs)
importer fichiers
importer parallelisme

tmp = fichiers.dossier_temporaire()
base = fichiers.joindre(tmp, "frython_bench")
source = fichiers.joindre(base, "images_src")
sortie = fichiers.joindre(base, "images_out")
tous = fichiers.parcourir(source)
chemins = []
pour c dans tous:
    si fichiers.extension(c) == "ppm":
        chemins.append(c)
n = parallelisme.traiter_images(chemins, "gris", sortie)
afficher(n)
