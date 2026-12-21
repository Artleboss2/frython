"""Géométrie dans l'espace : volumes et aires des solides usuels."""

PI = 3.141592653589793


def volume_cube(cote):
    """Volume d'un cube."""
    si cote < 0:
        lever ErreurValeur("le côté doit être positif")
    retourner cote ** 3


def volume_pave(longueur, largeur, hauteur):
    """Volume d'un pavé droit."""
    si longueur < 0 ou largeur < 0 ou hauteur < 0:
        lever ErreurValeur("les dimensions doivent être positives")
    retourner longueur * largeur * hauteur


def volume_sphere(rayon):
    """Volume d'une sphère."""
    si rayon < 0:
        lever ErreurValeur("le rayon doit être positif")
    retourner 4 / 3 * PI * rayon ** 3


def volume_cylindre(rayon, hauteur):
    """Volume d'un cylindre droit."""
    si rayon < 0 ou hauteur < 0:
        lever ErreurValeur("les dimensions doivent être positives")
    retourner PI * rayon ** 2 * hauteur


def volume_cone(rayon, hauteur):
    """Volume d'un cône droit."""
    si rayon < 0 ou hauteur < 0:
        lever ErreurValeur("les dimensions doivent être positives")
    retourner PI * rayon ** 2 * hauteur / 3


def aire_sphere(rayon):
    """Aire d'une sphère."""
    si rayon < 0:
        lever ErreurValeur("le rayon doit être positif")
    retourner 4 * PI * rayon ** 2


def aire_cylindre(rayon, hauteur):
    """Aire latérale d'un cylindre (sans les bases)."""
    si rayon < 0 ou hauteur < 0:
        lever ErreurValeur("les dimensions doivent être positives")
    retourner 2 * PI * rayon * hauteur


def aire_totale_cylindre(rayon, hauteur):
    """Aire totale d'un cylindre (bases comprises)."""
    si rayon < 0 ou hauteur < 0:
        lever ErreurValeur("les dimensions doivent être positives")
    retourner 2 * PI * rayon * (rayon + hauteur)
