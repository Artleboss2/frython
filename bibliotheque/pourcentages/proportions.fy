"""Calculs de pourcentages, remises, augmentations et variations."""


def pourcentage(partie, total):
    """Part d'une partie dans un total, exprimée en pourcentage."""
    si total == 0:
        lever ErreurDivisionZero("le total ne peut pas être nul")
    retourner partie / total * 100


def appliquer(valeur, taux):
    """Calcule valeur * taux / 100."""
    retourner valeur * taux / 100


def remise(prix, taux):
    """Applique une remise en pourcentage et renvoie le prix remisé."""
    si taux < 0 ou taux > 100:
        lever ErreurValeur("le taux de remise doit être compris entre 0 et 100")
    retourner prix - appliquer(prix, taux)


def augmentation(prix, taux):
    """Applique une augmentation en pourcentage et renvoie le nouveau prix."""
    si taux < 0:
        lever ErreurValeur("le taux d'augmentation doit être positif")
    retourner prix + appliquer(prix, taux)


def variation(valeur_initiale, valeur_finale):
    """Variation relative en pourcentage (positive pour une hausse)."""
    si valeur_initiale == 0:
        lever ErreurDivisionZero("la valeur initiale ne peut pas être nulle")
    retourner (valeur_finale - valeur_initiale) / valeur_initiale * 100


def taux_remise(prix_initial, prix_final):
    """Pourcentage de remise entre un prix initial et un prix final."""
    si prix_initial == 0:
        lever ErreurDivisionZero("le prix initial ne peut pas être nul")
    retourner (prix_initial - prix_final) / prix_initial * 100


def retirer_taux(valeur_ttc, taux):
    """Retire un taux (par exemple une taxe) d'une valeur TTC."""
    si taux <= -100:
        lever ErreurValeur("le taux doit être supérieur à -100")
    retourner valeur_ttc / (1 + taux / 100)
