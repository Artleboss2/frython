"""Statistiques descriptives et espérance pour le paquet probabilites."""


def moyenne(valeurs):
    """Moyenne arithmétique d'une liste de nombres."""
    si longueur(valeurs) == 0:
        lever ErreurValeur("la liste ne peut pas être vide")
    retourner somme(valeurs) / longueur(valeurs)


def mediane(valeurs):
    """Médiane d'une liste de nombres."""
    si longueur(valeurs) == 0:
        lever ErreurValeur("la liste ne peut pas être vide")
    tries = trier(valeurs)
    n = longueur(tries)
    milieu = n // 2
    si n % 2 == 1:
        retourner tries[milieu]
    retourner (tries[milieu - 1] + tries[milieu]) / 2


def variance(valeurs, echantillon=Faux):
    """Variance ; utilise la correction de Bessel si echantillon=Vrai."""
    si longueur(valeurs) == 0:
        lever ErreurValeur("la liste ne peut pas être vide")
    n = longueur(valeurs)
    si echantillon et n < 2:
        lever ErreurValeur("il faut au moins deux valeurs pour un échantillon")
    moy = moyenne(valeurs)
    diviseur = n - 1 si echantillon sinon n
    retourner somme([(x - moy) ** 2 pour x dans valeurs]) / diviseur


def ecart_type(valeurs, echantillon=Faux):
    """Écart-type, racine carrée de la variance."""
    retourner variance(valeurs, echantillon) ** 0.5


def quantile(valeurs, p):
    """Quantile par interpolation linéaire, avec 0 <= p <= 1."""
    si longueur(valeurs) == 0:
        lever ErreurValeur("la liste ne peut pas être vide")
    si p < 0 ou p > 1:
        lever ErreurValeur("le quantile doit être compris entre 0 et 1")
    tries = trier(valeurs)
    position = p * (longueur(tries) - 1)
    bas = entier(position)
    haut = plafond_local(position)
    si bas == haut:
        retourner tries[bas]
    poids = position - bas
    retourner tries[bas] * (1 - poids) + tries[haut] * poids


def plafond_local(x):
    """Plafond entier sans module externe."""
    i = entier(x)
    si x > i:
        retourner i + 1
    retourner i


def frequences(valeurs):
    """Dictionnaire valeur -> nombre d'occurrences."""
    compteurs = {}
    pour v dans valeurs:
        compteurs[v] = compteurs.obtenir(v, 0) + 1
    retourner compteurs


def esperance(valeurs, probabilites):
    """Espérance d'une variable aléatoire discrète."""
    si longueur(valeurs) != longueur(probabilites):
        lever ErreurValeur("valeurs et probabilités doivent avoir la même taille")
    total = 0.0
    pour i dans intervalle(longueur(valeurs)):
        total += valeurs[i] * probabilites[i]
    retourner total


def mode(valeurs):
    """Valeur la plus fréquente ; en cas d'égalité, la plus petite."""
    freq = frequences(valeurs)
    meilleure = Rien
    meilleur_compte = -1
    pour v, compte dans freq.elements():
        si compte > meilleur_compte ou (compte == meilleur_compte et v < meilleure):
            meilleure = v
            meilleur_compte = compte
    retourner meilleure
