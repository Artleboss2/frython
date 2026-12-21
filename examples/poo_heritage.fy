# poo_heritage.fy — Classes, héritage, polymorphisme et méthodes spéciales

classe Forme:
    """Classe abstraite informelle pour les formes géométriques."""

    déf __init__(soi, nom):
        soi.nom = nom

    déf aire(soi):
        retourner 0.0

    déf perimetre(soi):
        retourner 0.0

    déf __str__(soi):
        retourner f"{soi.nom}(aire={soi.aire():.2f}, périmètre={soi.perimetre():.2f})"


classe Rectangle(Forme):
    déf __init__(soi, largeur, hauteur):
        super().__init__("Rectangle")
        soi.largeur = largeur
        soi.hauteur = hauteur

    déf aire(soi):
        retourner soi.largeur * soi.hauteur

    déf perimetre(soi):
        retourner 2 * (soi.largeur + soi.hauteur)

    déf est_carre(soi):
        retourner soi.largeur == soi.hauteur


classe Cercle(Forme):
    déf __init__(soi, rayon):
        super().__init__("Cercle")
        soi.rayon = rayon

    déf aire(soi):
        retourner 3.141592653589793 * soi.rayon ** 2

    déf perimetre(soi):
        retourner 2 * 3.141592653589793 * soi.rayon


classe Triangle(Forme):
    déf __init__(soi, a, b, c):
        super().__init__("Triangle")
        soi.a = a
        soi.b = b
        soi.c = c

    déf perimetre(soi):
        retourner soi.a + soi.b + soi.c

    déf aire(soi):
        p = soi.perimetre() / 2
        retourner (p * (p - soi.a) * (p - soi.b) * (p - soi.c)) ** 0.5

    déf est_equilateral(soi):
        retourner soi.a == soi.b et soi.b == soi.c


formes = [
    Rectangle(4, 5),
    Rectangle(6, 6),
    Cercle(3),
    Triangle(3, 4, 5),
]

afficher("=== Formes ===")
pour forme dans formes:
    afficher(" ", forme)

afficher("\n=== Détails ===")
rectangle = formes[0]
afficher("Le rectangle est-il un carré ?", rectangle.est_carre())
afficher("Le second rectangle est-il un carré ?", formes[1].est_carre())
afficher("Triangle équilatéral ?", formes[3].est_equilateral())
afficher("Triangle 3-4-5 rectangle ?", formes[3].aire() == 6)

afficher("\n=== Comparaison par aire ===")
plus_grande = formes[0]
pour forme dans formes:
    si forme.aire() > plus_grande.aire():
        plus_grande = forme
afficher("Plus grande forme :", plus_grande.nom)

total = somme([f.aire() for f in formes])
afficher(f"Aire totale : {total:.2f}")
