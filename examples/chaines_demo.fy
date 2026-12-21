# chaines_demo.fy — Analyse et transformation de textes avec le paquet chaines

importer chaines

phrase = "Le langage Frython est un langage clair et rapide."
afficher("Phrase :", phrase)
afficher("Inversée :", chaines.inverser(phrase))
afficher("Nombre de mots :", chaines.compter_mots(phrase))
afficher("Voyelles :", chaines.compter_voyelles(phrase))
afficher("Consonnes :", chaines.compter_consonnes(phrase))
afficher("Mot le plus long :", chaines.mot_le_plus_long(phrase))
afficher("Sigle :", chaines.sigle(phrase))
afficher("Palindrome « Engage le jeu que je le gagne » :", chaines.est_palindrome("Engage le jeu que je le gagne"))

afficher("\n=== Fréquences des lettres ===")
freq = chaines.frequences_lettres("Frython est fantastique")
pour lettre, compte dans trier(freq.elements(), key=lambda paire: (-paire[1], paire[0]))[:5]:
    afficher(f"  {lettre} : {compte}")

afficher("\n=== Transformations ===")
titre = "  Déjà vu : l'été à Montréal !  "
afficher("Original :", titre)
afficher("Espaces normalisés :", chaines.normaliser_espaces(titre))
afficher("Sans accents :", chaines.sans_accents(titre))
afficher("Slug :", chaines.slugifier(titre))
afficher("Camel case :", chaines.camel_case(titre))
afficher("Snake case :", chaines.serpent_case(titre))
afficher("Répété :", chaines.repeter("ab", 3))
afficher("Tronqué :", chaines.tronquer(phrase, 25))
afficher("Censuré :", chaines.censurer("mot de passe", "passe"))
afficher(chaines.encadrer("Frython"))
