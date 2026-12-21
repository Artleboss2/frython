"""Calendrier grégorien : années bissextiles, jours de la semaine et validation."""

JOURS = ["dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi"]
MOIS = [
    "janvier", "février", "mars", "avril", "mai", "juin",
    "juillet", "août", "septembre", "octobre", "novembre", "décembre",
]


def est_bissextile(annee):
    """Vrai si l'année est bissextile dans le calendrier grégorien."""
    retourner annee % 4 == 0 et (annee % 100 != 0 ou annee % 400 == 0)


def jours_dans_mois(annee, mois):
    """Nombre de jours du mois (1 à 12) pour une année donnée."""
    si mois < 1 ou mois > 12:
        lever ErreurValeur("le mois doit être compris entre 1 et 12")
    longueurs = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    si mois == 2 et est_bissextile(annee):
        retourner 29
    retourner longueurs[mois - 1]


def valider_date(annee, mois, jour):
    """Vrai si la date existe dans le calendrier grégorien."""
    si mois < 1 ou mois > 12:
        retourner Faux
    si jour < 1:
        retourner Faux
    retourner jour <= jours_dans_mois(annee, mois)


def nom_mois(mois):
    """Nom français du mois (1 à 12)."""
    si mois < 1 ou mois > 12:
        lever ErreurValeur("le mois doit être compris entre 1 et 12")
    retourner MOIS[mois - 1]


def jour_semaine(annee, mois, jour):
    """Jour de la semaine : 0 = dimanche, 1 = lundi, ..., 6 = samedi."""
    si non valider_date(annee, mois, jour):
        lever ErreurValeur("date invalide")
    decalages = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4]
    a = annee
    si mois < 3:
        a -= 1
    retourner (a + a // 4 - a // 100 + a // 400 + decalages[mois - 1] + jour) % 7


def nom_jour(annee, mois, jour):
    """Nom français du jour de la semaine."""
    retourner JOURS[jour_semaine(annee, mois, jour)]


def est_weekend(annee, mois, jour):
    """Vrai si la date tombe un samedi ou un dimanche."""
    jour_sem = jour_semaine(annee, mois, jour)
    retourner jour_sem == 0 ou jour_sem == 6


def jour_de_l_annee(annee, mois, jour):
    """Numéro du jour dans l'année (1 pour le 1er janvier)."""
    si non valider_date(annee, mois, jour):
        lever ErreurValeur("date invalide")
    total = jour
    pour m dans intervalle(1, mois):
        total += jours_dans_mois(annee, m)
    retourner total


def jours_depuis_origine(annee, mois, jour):
    """Nombre de jours écoulés depuis le 1er janvier de l'an 1."""
    si non valider_date(annee, mois, jour):
        lever ErreurValeur("date invalide")
    annees_ecoulees = annee - 1
    total = 365 * annees_ecoulees
    total += annees_ecoulees // 4 - annees_ecoulees // 100 + annees_ecoulees // 400
    retourner total + jour_de_l_annee(annee, mois, jour)
