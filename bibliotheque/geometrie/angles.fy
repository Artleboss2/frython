"""Conversion et calculs d'angles en degrés et radians."""

PI = 3.141592653589793


def degres_vers_radians(degres):
    """Convertit des degrés en radians."""
    retourner degres * PI / 180


def radians_vers_degres(radians):
    """Convertit des radians en degrés."""
    retourner radians * 180 / PI


def normaliser_angle(angle):
    """Ramène un angle dans l'intervalle [0, 360)."""
    retourner angle % 360


def angle_complementaire(angle):
    """Angle qui complète angle pour former 90 degrés."""
    retourner 90 - angle


def angle_supplementaire(angle):
    """Angle qui complète angle pour former 180 degrés."""
    retourner 180 - angle


def est_angle_aigu(angle):
    """Vrai si l'angle normalisé est strictement compris entre 0 et 90."""
    a = normaliser_angle(angle)
    retourner a > 0 et a < 90


def est_angle_obtus(angle):
    """Vrai si l'angle normalisé est strictement compris entre 90 et 180."""
    a = normaliser_angle(angle)
    retourner a > 90 et a < 180


def est_angle_droit(angle):
    """Vrai si l'angle normalisé vaut 90 degrés."""
    retourner normaliser_angle(angle) == 90
