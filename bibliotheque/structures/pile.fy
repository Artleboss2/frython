"""Pile (LIFO) implémentée avec une liste Frython."""


class Pile:
    """Structure de données dernier entré, premier sorti."""

    def __init__(soi):
        soi.donnees = []

    def empiler(soi, valeur):
        """Ajoute une valeur au sommet."""
        soi.donnees.ajouter(valeur)

    def depiler(soi):
        """Retire et renvoie la valeur du sommet."""
        si soi.est_vide():
            lever ErreurIndex("impossible de dépiler une pile vide")
        retourner soi.donnees.extraire()

    def sommet(soi):
        """Renvoie le sommet sans le retirer."""
        si soi.est_vide():
            lever ErreurIndex("la pile est vide")
        retourner soi.donnees[-1]

    def est_vide(soi):
        """Vrai si la pile ne contient aucune valeur."""
        retourner longueur(soi.donnees) == 0

    def taille(soi):
        """Nombre d'éléments dans la pile."""
        retourner longueur(soi.donnees)

    def vider(soi):
        """Vide la pile."""
        soi.donnees = []

    def vers_liste(soi):
        """Liste des éléments du bas vers le haut."""
        retourner soi.donnees.copier()

    def __len__(soi):
        retourner longueur(soi.donnees)

    def __str__(soi):
        retourner "Pile(" + chaine(soi.donnees) + ")"
