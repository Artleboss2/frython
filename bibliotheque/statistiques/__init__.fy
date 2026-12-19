"""Paquet d'exemple fourni avec Frython : statistiques simples.

Utilisation :
    importer statistiques
    afficher(statistiques.moyenne([2, 4, 6]))
"""


def moyenne(valeurs):
    si longueur(valeurs) == 0:
        retourner 0
    retourner somme(valeurs) / longueur(valeurs)


def maximum(valeurs):
    si longueur(valeurs) == 0:
        retourner Rien
    m = valeurs[0]
    pour v dans valeurs:
        si v > m:
            m = v
    retourner m


def minimum(valeurs):
    si longueur(valeurs) == 0:
        retourner Rien
    m = valeurs[0]
    pour v dans valeurs:
        si v < m:
            m = v
    retourner m


def etendue(valeurs):
    si longueur(valeurs) == 0:
        retourner 0
    retourner maximum(valeurs) - minimum(valeurs)


def normaliser(valeurs):
    si longueur(valeurs) == 0:
        retourner []
    mn = minimum(valeurs)
    mx = maximum(valeurs)
    si mx == mn:
        retourner [0.0 pour _ dans valeurs]
    retourner [(v - mn) / (mx - mn) pour v dans valeurs]
