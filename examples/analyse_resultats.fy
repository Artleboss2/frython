# analyse_resultats.fy — Analyse de résultats avec le paquet pourcentages

importer pourcentages


def moyenne(valeurs):
    retourner somme(valeurs) / longueur(valeurs)


def mediane(valeurs):
    tries = trier(valeurs)
    n = longueur(tries)
    si n % 2 == 1:
        retourner tries[n // 2]
    retourner (tries[n // 2 - 1] + tries[n // 2]) / 2


def normaliser(valeurs):
    mini = minimum(valeurs)
    maxi = maximum(valeurs)
    si maxi == mini:
        retourner [0.0 pour _ dans valeurs]
    retourner [(v - mini) / (maxi - mini) pour v dans valeurs]

resultats = [
    {"nom": "Alice", "note": 17},
    {"nom": "Bob", "note": 11},
    {"nom": "Chloé", "note": 15},
    {"nom": "David", "note": 8},
    {"nom": "Eve", "note": 14},
    {"nom": "Farid", "note": 12},
    {"nom": "Gabriel", "note": 18},
    {"nom": "Hélène", "note": 9},
]

notes = [r["note"] for r in resultats]

afficher("=== Statistiques de la classe ===")
afficher("Effectif :", longueur(notes))
afficher(f"Moyenne : {moyenne(notes):.2f}")
afficher(f"Médiane : {mediane(notes):.2f}")
afficher("Minimum :", minimum(notes))
afficher("Maximum :", maximum(notes))
afficher("Étendue :", maximum(notes) - minimum(notes))

afficher("\n=== Classement ===")
classement = trier(resultats, key=lambda r: r["note"], reverse=Vrai)
pour rang, eleve dans enumerer(classement, 1):
    afficher(f"  {rang}. {eleve['nom']:<8} {eleve['note']:>2}/20")

afficher("\n=== Notes normalisées (0 à 1) ===")
normalisees = normaliser(notes)
pour i dans intervalle(longueur(notes)):
    afficher(f"  {resultats[i]['nom']:<8} {notes[i]:>2} → {normalisees[i]:.2f}")

afficher("\n=== Répartition par mention ===")
mentions = {"Très bien (≥16)": 0, "Bien (14-15)": 0, "Passable (10-13)": 0, "Insuffisant (<10)": 0}
pour note dans notes:
    si note >= 16:
        mentions["Très bien (≥16)"] += 1
    sinonsi note >= 14:
        mentions["Bien (14-15)"] += 1
    sinonsi note >= 10:
        mentions["Passable (10-13)"] += 1
    sinon:
        mentions["Insuffisant (<10)"] += 1
pour libelle, nombre dans mentions.elements():
    part = pourcentages.pourcentage(nombre, longueur(notes))
    afficher(f"  {libelle:<20} {nombre} élèves ({part:.1f} %)")

afficher("\n=== Taux de réussite ===")
reussis = [n pour n in notes si n >= 10]
afficher("Élèves à 10 ou plus :", longueur(reussis))
afficher(f"Taux de réussite : {pourcentages.pourcentage(longueur(reussis), longueur(notes)):.1f} %")
