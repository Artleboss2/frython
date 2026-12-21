"""Analyse de chaînes de caractères en français."""

VOYELLES = "aeiouyàâäéèêëîïôöùûüÿæœ"


def inverser(texte):
    """Renvoie le texte à l'envers."""
    retourner texte[::-1]


def est_palindrome(texte):
    """Vrai si le texte se lit de la même façon dans les deux sens."""
    propre = "".joindre([c.minuscule() pour c in texte si c.est_alphanum()])
    retourner propre == propre[::-1]


def compter_mots(texte):
    """Compte les mots séparés par des espaces."""
    retourner longueur(texte.diviser())


def compter_voyelles(texte):
    """Compte les voyelles (accents inclus)."""
    total = 0
    pour c dans texte.minuscule():
        si c dans VOYELLES:
            total += 1
    retourner total


def compter_consonnes(texte):
    """Compte les consonnes alphabétiques."""
    total = 0
    pour c dans texte.minuscule():
        si c.est_alpha() et c non dans VOYELLES:
            total += 1
    retourner total


def frequences_lettres(texte):
    """Dictionnaire lettre minuscule -> nombre d'occurrences."""
    compteurs = {}
    pour c dans texte.minuscule():
        si c.est_alpha():
            compteurs[c] = compteurs.obtenir(c, 0) + 1
    retourner compteurs


def mot_le_plus_long(texte):
    """Renvoie le premier mot le plus long, ou une chaîne vide."""
    meilleur = ""
    pour mot in texte.diviser():
        si longueur(mot) > longueur(meilleur):
            meilleur = mot
    retourner meilleur


def sigle(texte):
    """Sigle formé des initiales des mots en majuscules."""
    lettres = []
    pour mot dans texte.diviser():
        si longueur(mot) > 0:
            lettres.ajouter(mot[0].majuscule())
    retourner "".joindre(lettres)
