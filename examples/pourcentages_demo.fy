# pourcentages_demo.fy — Remises, taxes, intérêts et prêts avec le paquet pourcentages

importer pourcentages

afficher("=== Pourcentages ===")
afficher("25 représente", pourcentages.pourcentage(25, 200), "% de 200")
afficher("15 % de 120 =", pourcentages.appliquer(120, 15))
afficher("Prix de 100 $ remisé de 20 % :", pourcentages.remise(100, 20), "$")
afficher("Prix de 100 $ augmenté de 20 % :", pourcentages.augmentation(100, 20), "$")
afficher("Variation de 100 à 150 :", pourcentages.variation(100, 150), "%")
afficher("Remise entre 100 et 75 :", pourcentages.taux_remise(100, 75), "%")
afficher("Retirer 15 % de 115 :", f"{pourcentages.retirer_taux(115, 15):.2f}")

afficher("\n=== Facture avec taxes ===")
achats = [("Clavier", 79.99), ("Souris", 29.99), ("Écran", 199.99)]
sous_total = 0.0
pour article, prix dans achats:
    afficher(f"  {article:<10} {prix:>8.2f} $")
    sous_total += prix
taxe = pourcentages.montant_tva(sous_total, 15)
total = pourcentages.montant_ttc(sous_total, 15)
afficher(f"  Sous-total : {sous_total:.2f} $")
afficher(f"  Taxes (15 %) : {taxe:.2f} $")
afficher(f"  Total TTC : {total:.2f} $")
afficher(f"Retour au HT depuis le TTC : {pourcentages.montant_ht_depuis_ttc(total, 15):.2f} $")

afficher("\n=== Intérêts ===")
afficher("Intérêt simple 1000 $ à 5 % pendant 2 ans :", pourcentages.interet_simple(1000, 5, 2), "$")
afficher("Valeur acquise simple :", pourcentages.valeur_acquise_simple(1000, 5, 2), "$")
afficher("Intérêts composés annuels 1000 $ à 5 % pendant 10 ans :", f"{pourcentages.interet_compose(1000, 5, 10):.2f} $")
afficher("Intérêts gagnés :", f"{pourcentages.interets_gagnes_composes(1000, 5, 10):.2f} $")
afficher("Composés mensuellement :", f"{pourcentages.interet_compose(1000, 5, 10, 12):.2f} $")

afficher("\n=== Prêt immobilier fictif ===")
montant = 250000
taux = 4.5
duree_mois = 300
mensualite = pourcentages.mensualite_pret(montant, taux, duree_mois)
afficher(f"Emprunt de {montant} $ à {taux} % sur {duree_mois // 12} ans : {mensualite:.2f} $/mois")
afficher(f"Coût total du crédit : {mensualite * duree_mois - montant:.2f} $")
