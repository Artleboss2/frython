# journal_analyse_demo.fy — Analyse d'un journal HTTP avec regex et threads natifs

importer fichiers
importer parallelisme
importer empreintes

lignes = [
    "10.0.0.1 - - [12/Dec/2026:10:00:00] \"GET /index.html HTTP/1.1\" 200 512",
    "10.0.0.2 - - [12/Dec/2026:10:00:01] \"GET /absent HTTP/1.1\" 404 128",
    "10.0.0.1 - - [12/Dec/2026:10:00:02] \"POST /api HTTP/1.1\" 500 64",
    "10.0.0.3 - - [12/Dec/2026:10:00:03] \"GET /absent2 HTTP/1.1\" 404 128",
    "10.0.0.2 - - [12/Dec/2026:10:00:04] \"GET /page HTTP/1.1\" 200 256",
    "10.0.0.1 - - [12/Dec/2026:10:00:05] \"GET /absent HTTP/1.1\" 404 128",
    "10.0.0.4 - - [12/Dec/2026:10:00:06] \"GET /contact HTTP/1.1\" 200 1024",
]

chemin = fichiers.joindre(fichiers.dossier_temporaire(), "frython_demo_acces.log")
fichiers.ecrire_texte(chemin, "\n".joindre(lignes) + "\n")

motif = "^(\\d+\\.\\d+\\.\\d+\\.\\d+) .* \"(?:GET|POST) [^\"]*\" (\\d{3})"

afficher("=== Analyse du journal ===")
resultat = parallelisme.analyser_journal(chemin, motif, 1, 2, 404)
afficher("Lignes analysées :", resultat["lignes"])
afficher("Erreurs 404 :", resultat["erreurs"])
afficher("Threads utilisés :", resultat["threads"])
afficher("\nRequêtes par IP :")
pour ip, nombre dans trier(resultat["ips"].elements(), key=lambda paire: (-paire[1], paire[0])):
    afficher(f"  {ip:<12} {nombre}")
afficher("\nTop IP :")
pour ip, nombre dans resultat["top"]:
    afficher(f"  {ip} ({nombre})")

afficher("\n=== Empreinte du fichier ===")
afficher(empreintes.sha256_fichier(chemin))
afficher("Taille :", fichiers.taille(chemin), "octets")

fichiers.effacer(chemin)
