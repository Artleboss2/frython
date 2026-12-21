"""Conversions de vitesses."""


def kmh_vers_ms(v):
    """Convertit des kilomètres par heure en mètres par seconde."""
    retourner v / 3.6


def ms_vers_kmh(v):
    """Convertit des mètres par seconde en kilomètres par heure."""
    retourner v * 3.6


def kmh_vers_mph(v):
    """Convertit des kilomètres par heure en miles par heure."""
    retourner v * 0.621371


def mph_vers_kmh(v):
    """Convertit des miles par heure en kilomètres par heure."""
    retourner v / 0.621371


def noeuds_vers_kmh(v):
    """Convertit des nœuds en kilomètres par heure."""
    retourner v * 1.852


def kmh_vers_noeuds(v):
    """Convertit des kilomètres par heure en nœuds."""
    retourner v / 1.852
