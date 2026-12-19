# Benchmark : indexation SHA-256 de 50 000 fichiers en parallèle + doublons
importer fichiers
importer parallelisme

tmp = fichiers.dossier_temporaire()
base = fichiers.joindre(tmp, "frython_bench")
source = fichiers.joindre(base, "fichiers")
chemins = fichiers.parcourir(source)
empreintes = parallelisme.empreintes_fichiers(chemins)
vus = ensemble()
doublons = 0
pour h dans empreintes.values():
    si h dans vus:
        doublons += 1
    sinon:
        vus.add(h)
afficher(longueur(empreintes), doublons)
