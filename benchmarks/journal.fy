# Benchmark : analyseur de journal serveur massif (regex + threads natifs)
importer fichiers
importer parallelisme

tmp = fichiers.dossier_temporaire()
chemin = fichiers.joindre(fichiers.joindre(tmp, "frython_bench"), "journal.log")
motif = "^(\\d+\\.\\d+\\.\\d+\\.\\d+) - - \\[[^\\]]+\\] \"(?:GET|POST) [^\"]*\" (\\d{3})"
resultat = parallelisme.analyser_journal(chemin, motif, 1, 2, 404)
afficher(resultat["lignes"], resultat["erreurs"], longueur(resultat["top"]))
