"""Recherches et parcours de listes."""


def recherche_lineaire(valeurs, cible):
    """Renvoie l'indice de la première occurrence, ou -1."""
    pour i dans intervalle(longueur(valeurs)):
        si valeurs[i] == cible:
            retourner i
    retourner -1


def recherche_dichotomique(valeurs, cible):
    """Recherche dans une liste triée : indice ou -1."""
    debut = 0
    fin = longueur(valeurs) - 1
    tantque debut <= fin:
        milieu = (debut + fin) // 2
        si valeurs[milieu] == cible:
            retourner milieu
        sinonsi valeurs[milieu] < cible:
            debut = milieu + 1
        sinon:
            fin = milieu - 1
    retourner -1


def compter_occurrences(valeurs, cible):
    """Compte les éléments égaux à cible."""
    total = 0
    pour v dans valeurs:
        si v == cible:
            total += 1
    retourner total


def indice_maximum(valeurs):
    """Indice du premier maximum, ou -1 si la liste est vide."""
    si longueur(valeurs) == 0:
        retourner -1
    meilleur = 0
    pour i dans intervalle(1, longueur(valeurs)):
        si valeurs[i] > valeurs[meilleur]:
            meilleur = i
    retourner meilleur


def sous_tableau_maximum(valeurs):
    """Somme maximale d'un sous-tableau contigu (algorithme de Kadane)."""
    si longueur(valeurs) == 0:
        lever ErreurValeur("la liste ne peut pas être vide")
    meilleure = valeurs[0]
    courante = valeurs[0]
    pour i dans intervalle(1, longueur(valeurs)):
        si courante + valeurs[i] > valeurs[i]:
            courante += valeurs[i]
        sinon:
            courante = valeurs[i]
        si courante > meilleure:
            meilleure = courante
    retourner meilleure


def indices_pairs(valeurs):
    """Renvoie les indices des éléments pairs."""
    retourner [i pour i dans intervalle(longueur(valeurs)) si valeurs[i] % 2 == 0]
