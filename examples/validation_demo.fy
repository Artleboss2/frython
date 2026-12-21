# validation_demo.fy — Valider des données avec le paquet validation

importer validation

afficher("=== E-mails ===")
pour email dans ["contact@frython.dev", "support@frython.dev", "pas-un-email", "a@b", "alice+test@exemple.ca"]:
    afficher(f"  {email:<26} → {validation.est_email(email)}")

afficher("\n=== Nombres ===")
pour texte dans ["42", "-7", "3.14", "3,14", "abc", "1 234"]:
    afficher(f"  {texte!r:<10} entier={validation.est_entier(texte)} décimal={validation.est_decimal(texte)}")

afficher("Nettoyage de '-1 234' :", validation.nettoyer_entier("-1 234"))

afficher("\n=== Identifiants, codes postaux, téléphones ===")
afficher("identifiant valide :", validation.est_identifiant("mon_identifiant_2"))
afficher("identifiant invalide :", validation.est_identifiant("2eme"))
afficher("code postal H2X 1Y4 :", validation.est_code_postal_canadien("H2X 1Y4"))
afficher("code postal 12345 :", validation.est_code_postal_canadien("12345"))
afficher("téléphone :", validation.est_telephone("+1 (514) 555-1234"))
afficher("URL :", validation.est_url_http("https://frython.vercel.app/docs/"))
afficher("Chiffres extraits de '12 et 345' :", validation.extraire_chiffres("12 et 345"))

afficher("\n=== Mots de passe ===")
pour mdp dans ["Frython2026!", "motdepasse", "Motdepasse1", "abc123!"]:
    score = validation.evaluer_mot_de_passe(mdp)
    solide = validation.mot_de_passe_solide(mdp)
    afficher(f"  {mdp:<14} score={score}/5 solide={solide}")

afficher("\n=== Formulaire fictif ===")
formulaire = {"email": "alice@exemple.ca", "age": "30", "code_postal": "H2X 1Y4"}
erreurs = []
si non validation.est_email(formulaire["email"]):
    erreurs.ajouter("e-mail invalide")
si non validation.est_entier(formulaire["age"]):
    erreurs.ajouter("âge invalide")
si non validation.est_code_postal_canadien(formulaire["code_postal"]):
    erreurs.ajouter("code postal invalide")
afficher("Formulaire valide ?", longueur(erreurs) == 0)
afficher("Erreurs :", erreurs)
