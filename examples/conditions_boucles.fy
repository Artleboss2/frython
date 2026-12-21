# conditions_boucles.fy — Conditions, boucles et contrôle de flux

afficher("=== Mention selon une note ===")
pour note dans [92, 78, 64, 45]:
    si note >= 90:
        mention = "Excellent"
    sinonsi note >= 75:
        mention = "Bien"
    sinonsi note >= 60:
        mention = "Passable"
    sinon:
        mention = "Insuffisant"
    afficher(f"Note {note:>3} → {mention}")

afficher("\n=== Table de multiplication ===")
pour i dans intervalle(1, 6):
    ligne = ""
    pour j dans intervalle(1, 6):
        ligne += f"{i * j:>4}"
    afficher(ligne)

afficher("\n=== Boucle tantque avec casser et continuer ===")
n = 0
trouves = []
tantque Vrai:
    n += 1
    si n % 3 != 0:
        continuer
    trouves.ajouter(n)
    si n >= 15:
        casser
afficher("Multiples de 3 :", trouves)

afficher("\n=== Parcours avec indice ===")
langages = ["Frython", "Rust", "Python"]
pour indice, langage dans enumerer(langages, 1):
    afficher(f"{indice}. {langage}")

afficher("\n=== Parcours simultané ===")
noms = ["Alice", "Bob", "Chloé"]
ages = [25, 32, 19]
pour nom, age in zipper(noms, ages):
    statut = "majeur" si age >= 18 sinon "mineur"
    afficher(f"{nom} a {age} ans ({statut})")

afficher("\n=== Somme et moyenne d'une plage ===")
total = 0
pour x dans intervalle(1, 101):
    total += x
afficher("Somme de 1 à 100 :", total)
afficher("Moyenne :", total / 100)
