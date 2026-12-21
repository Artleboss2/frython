"""Arithmétique : PGCD, PPCM, primalité, crible et diviseurs."""


def pgcd(a, b):
    """Plus grand commun diviseur de deux entiers."""
    a = absolu(a)
    b = absolu(b)
    tantque b != 0:
        a, b = b, a % b
    retourner a


def ppcm(a, b):
    """Plus petit commun multiple de deux entiers."""
    si a == 0 ou b == 0:
        retourner 0
    retourner absolu(a * b) // pgcd(a, b)


def est_premier(n):
    """Test de primalité par essais successifs jusqu'à la racine carrée."""
    si n < 2:
        retourner Faux
    si n == 2:
        retourner Vrai
    si n % 2 == 0:
        retourner Faux
    d = 3
    tantque d * d <= n:
        si n % d == 0:
            retourner Faux
        d += 2
    retourner Vrai


def crible_eratosthene(limite):
    """Liste des nombres premiers inférieurs ou égaux à limite."""
    si limite < 2:
        retourner []
    marques = [Vrai] * (limite + 1)
    marques[0] = Faux
    marques[1] = Faux
    p = 2
    tantque p * p <= limite:
        si marques[p]:
            multiple = p * p
            tantque multiple <= limite:
                marques[multiple] = Faux
                multiple += p
        p += 1
    retourner [i pour i dans intervalle(2, limite + 1) si marques[i]]


def decomposition_premiers(n):
    """Décomposition en facteurs premiers sous forme de liste (facteur, exposant)."""
    si n <= 0:
        lever ErreurValeur("n doit être strictement positif")
    facteurs = []
    d = 2
    reste = n
    tantque d * d <= reste:
        si reste % d == 0:
            exposant = 0
            tantque reste % d == 0:
                reste = reste // d
                exposant += 1
            facteurs.ajouter((d, exposant))
        d = 3 si d == 2 sinon d + 2
    si reste > 1:
        facteurs.ajouter((reste, 1))
    retourner facteurs


def diviseurs(n):
    """Liste triée des diviseurs positifs de n."""
    si n <= 0:
        lever ErreurValeur("n doit être strictement positif")
    petits = []
    grands = []
    d = 1
    tantque d * d <= n:
        si n % d == 0:
            petits.ajouter(d)
            si d * d != n:
                grands.ajouter(n // d)
        d += 1
    grands.inverser()
    retourner petits + grands


def suite_fibonacci(n):
    """Renvoie les n premiers termes de la suite de Fibonacci (0, 1, 1, 2...)."""
    si n <= 0:
        retourner []
    si n == 1:
        retourner [0]
    termes = [0, 1]
    tantque longueur(termes) < n:
        termes.ajouter(termes[-1] + termes[-2])
    retourner termes
