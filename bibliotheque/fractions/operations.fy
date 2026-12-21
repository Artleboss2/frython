"""Fractions rationnelles représentées par des couples (numérateur, dénominateur).

Toutes les fonctions renvoient une fraction simplifiée avec un dénominateur positif.
"""


def pgcd(a, b):
    """Plus grand commun diviseur."""
    a = absolu(a)
    b = absolu(b)
    tantque b != 0:
        a, b = b, a % b
    retourner a


def simplifier(num, den):
    """Simplifie une fraction et normalise le signe du dénominateur."""
    si den == 0:
        lever ErreurDivisionZero("le dénominateur d'une fraction ne peut pas être nul")
    si den < 0:
        num = -num
        den = -den
    diviseur = pgcd(num, den)
    si diviseur == 0:
        retourner (0, 1)
    retourner (num // diviseur, den // diviseur)


def depuis_entier(n):
    """Transforme un entier en fraction."""
    retourner (n, 1)


def additionner(a, b):
    """Additionne deux fractions."""
    n1, d1 = a
    n2, d2 = b
    retourner simplifier(n1 * d2 + n2 * d1, d1 * d2)


def soustraire(a, b):
    """Soustrait deux fractions."""
    n1, d1 = a
    n2, d2 = b
    retourner simplifier(n1 * d2 - n2 * d1, d1 * d2)


def multiplier(a, b):
    """Multiplie deux fractions."""
    n1, d1 = a
    n2, d2 = b
    retourner simplifier(n1 * n2, d1 * d2)


def diviser(a, b):
    """Divise deux fractions ; lève une erreur si b est nulle."""
    n1, d1 = a
    n2, d2 = b
    si n2 == 0:
        lever ErreurDivisionZero("division par une fraction nulle")
    retourner simplifier(n1 * d2, d1 * n2)


def opposer(a):
    """Renvoie l'opposé d'une fraction."""
    num, den = a
    retourner (-num, den)


def inverser(a):
    """Renvoie l'inverse d'une fraction."""
    num, den = a
    si num == 0:
        lever ErreurDivisionZero("zéro n'a pas d'inverse")
    retourner simplifier(den, num)


def comparer(a, b):
    """Renvoie -1, 0 ou 1 selon que a est inférieure, égale ou supérieure à b."""
    n1, d1 = a
    n2, d2 = b
    gauche = n1 * d2
    droite = n2 * d1
    si gauche < droite:
        retourner -1
    si gauche > droite:
        retourner 1
    retourner 0


def vers_decimal(a):
    """Valeur décimale d'une fraction."""
    num, den = a
    retourner num / den


def vers_chaine(a):
    """Écriture lisible : « 3/4 » ou « 5 » si le dénominateur vaut 1."""
    num, den = a
    si den == 1:
        retourner chaine(num)
    retourner chaine(num) + "/" + chaine(den)


def est_egale(a, b):
    """Vrai si les deux fractions sont égales."""
    retourner comparer(a, b) == 0
