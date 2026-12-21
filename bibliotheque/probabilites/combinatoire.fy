"""Combinatoire : factorielles, arrangements, permutations et combinaisons."""


def factorielle(n):
    """n! pour un entier n positif ou nul."""
    si n < 0:
        lever ErreurValeur("la factorielle exige un entier positif ou nul")
    resultat = 1
    pour i dans intervalle(2, n + 1):
        resultat *= i
    retourner resultat


def permutations(n):
    """Nombre de permutations de n éléments (n!)."""
    retourner factorielle(n)


def arrangements(n, k):
    """Nombre d'arrangements de k éléments parmi n, sans répétition."""
    si k < 0 ou n < 0 ou k > n:
        lever ErreurValeur("il faut 0 <= k <= n")
    resultat = 1
    pour i dans intervalle(n - k + 1, n + 1):
        resultat *= i
    retourner resultat


def combinaisons(n, k):
    """Nombre de combinaisons de k éléments parmi n."""
    si k < 0 ou n < 0 ou k > n:
        lever ErreurValeur("il faut 0 <= k <= n")
    si k > n - k:
        k = n - k
    resultat = 1
    pour i dans intervalle(1, k + 1):
        resultat = resultat * (n - k + i) // i
    retourner resultat


def coefficient_binomial(n, k):
    """Coefficient binomial C(n, k), alias de combinaisons."""
    retourner combinaisons(n, k)


def triangle_pascal(n):
    """Renvoie les n+1 premières lignes du triangle de Pascal."""
    lignes = []
    pour i dans intervalle(n + 1):
        lignes.ajouter([combinaisons(i, j) pour j dans intervalle(i + 1)])
    retourner lignes
