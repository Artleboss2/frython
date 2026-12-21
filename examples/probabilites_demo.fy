# probabilites_demo.fy — Combinatoire et statistiques avec le paquet probabilites

importer probabilites

afficher("=== Combinatoire ===")
afficher("5! =", probabilites.factorielle(5))
afficher("Arrangements A(5,2) =", probabilites.arrangements(5, 2))
afficher("Combinaisons C(5,2) =", probabilites.combinaisons(5, 2))
afficher("C(10,3) =", probabilites.combinaisons(10, 3))
afficher("Triangle de Pascal (5 lignes) :")
pour ligne dans probabilites.triangle_pascal(4):
    afficher(" ", ligne)

afficher("\n=== Statistiques descriptives ===")
notes = [12, 15, 8, 19, 11, 14, 16, 9, 13, 17]
afficher("Notes :", notes)
afficher(f"Moyenne : {probabilites.moyenne(notes):.2f}")
afficher(f"Médiane : {probabilites.mediane(notes)}")
afficher(f"Variance (population) : {probabilites.variance(notes):.2f}")
afficher(f"Écart-type : {probabilites.ecart_type(notes):.2f}")
afficher(f"Écart-type (échantillon) : {probabilites.ecart_type(notes, Vrai):.2f}")
afficher(f"Q1 : {probabilites.quantile(notes, 0.25)}, Q3 : {probabilites.quantile(notes, 0.75)}")
afficher("Mode :", probabilites.mode(notes))
afficher("Fréquences :", probabilites.frequences(notes))

afficher("\n=== Espérance d'une variable aléatoire ===")
gains = [-10, 0, 20]
probabilites_gain = [0.5, 0.3, 0.2]
afficher("Valeurs :", gains, "Probabilités :", probabilites_gain)
afficher(f"Espérance : {probabilites.esperance(gains, probabilites_gain):.2f}")
