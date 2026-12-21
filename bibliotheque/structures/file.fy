"""File (FIFO) implémentée avec une liste Frython."""


class File:
    """Structure de données premier entré, premier sorti."""

    def __init__(soi):
        soi.donnees = []

    def enfiler(soi, valeur):
        """Ajoute une valeur à la fin de la file."""
        soi.donnees.ajouter(valeur)

    def defiler(soi):
        """Retire et renvoie la valeur en tête de file."""
        si soi.est_vide():
            lever ErreurIndex("impossible de défiler une file vide")
        retourner soi.donnees.extraire(0)

    def tete(soi):
        """Renvoie la valeur en tête sans la retirer."""
        si soi.est_vide():
            lever ErreurIndex("la file est vide")
        retourner soi.donnees[0]

    def est_vide(soi):
        """Vrai si la file ne contient aucune valeur."""
        retourner longueur(soi.donnees) == 0

    def taille(soi):
        """Nombre d'éléments dans la file."""
        retourner longueur(soi.donnees)

    def vider(soi):
        """Vide la file."""
        soi.donnees = []

    def vers_liste(soi):
        """Liste des éléments dans l'ordre d'arrivée."""
        retourner soi.donnees.copier()

    def __len__(soi):
        retourner longueur(soi.donnees)

    def __str__(soi):
        retourner "File(" + chaine(soi.donnees) + ")"
