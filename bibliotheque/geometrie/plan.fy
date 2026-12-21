"""Géométrie plane : aires, périmètres et distances.

Toutes les longueurs sont exprimées dans la même unité ; les angles sont en degrés.
"""

PI = 3.141592653589793


def aire_rectangle(largeur, hauteur):
    """Aire d'un rectangle."""
    si largeur < 0 ou hauteur < 0:
        lever ErreurValeur("les dimensions doivent être positives")
    retourner largeur * hauteur


def perimetre_rectangle(largeur, hauteur):
    """Périmètre d'un rectangle."""
    si largeur < 0 ou hauteur < 0:
        lever ErreurValeur("les dimensions doivent être positives")
    retourner 2 * (largeur + hauteur)


def aire_carre(cote):
    """Aire d'un carré."""
    si cote < 0:
        lever ErreurValeur("le côté doit être positif")
    retourner cote * cote


def perimetre_carre(cote):
    """Périmètre d'un carré."""
    si cote < 0:
        lever ErreurValeur("le côté doit être positif")
    retourner 4 * cote


def aire_triangle(base, hauteur):
    """Aire d'un triangle."""
    si base < 0 ou hauteur < 0:
        lever ErreurValeur("la base et la hauteur doivent être positives")
    retourner base * hauteur / 2


def aire_cercle(rayon):
    """Aire d'un disque."""
    si rayon < 0:
        lever ErreurValeur("le rayon doit être positif")
    retourner PI * rayon ** 2


def perimetre_cercle(rayon):
    """Circonférence d'un cercle."""
    si rayon < 0:
        lever ErreurValeur("le rayon doit être positif")
    retourner 2 * PI * rayon


def aire_trapeze(grande_base, petite_base, hauteur):
    """Aire d'un trapèze."""
    si grande_base < 0 ou petite_base < 0 ou hauteur < 0:
        lever ErreurValeur("les dimensions doivent être positives")
    retourner (grande_base + petite_base) * hauteur / 2


def aire_parallelogramme(base, hauteur):
    """Aire d'un parallélogramme."""
    si base < 0 ou hauteur < 0:
        lever ErreurValeur("la base et la hauteur doivent être positives")
    retourner base * hauteur


def distance(x1, y1, x2, y2):
    """Distance euclidienne entre deux points du plan."""
    retourner ((x2 - x1) ** 2 + (y2 - y1) ** 2) ** 0.5


def pythagore(a, b):
    """Longueur de l'hypoténuse à partir des deux cathètes."""
    si a < 0 ou b < 0:
        lever ErreurValeur("les longueurs doivent être positives")
    retourner (a ** 2 + b ** 2) ** 0.5
