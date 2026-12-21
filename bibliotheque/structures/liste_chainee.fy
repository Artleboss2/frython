"""Liste simplement chaînée et nœud."""


class Noeud:
    """Un maillon de liste chaînée."""

    def __init__(soi, valeur, suivant=Rien):
        soi.valeur = valeur
        soi.suivant = suivant


class ListeChainee:
    """Liste simplement chaînée avec ajout en tête et en fin."""

    def __init__(soi):
        soi.tete = Rien
        soi.taille = 0

    def est_vide(soi):
        """Vrai si la liste ne contient aucun nœud."""
        retourner soi.tete == Rien

    def longueur(soi):
        """Nombre d'éléments de la liste."""
        retourner soi.taille

    def ajouter(soi, valeur):
        """Ajoute une valeur en tête de liste."""
        soi.tete = Noeud(valeur, soi.tete)
        soi.taille += 1

    def ajouter_fin(soi, valeur):
        """Ajoute une valeur à la fin de la liste."""
        nouveau = Noeud(valeur)
        si soi.tete == Rien:
            soi.tete = nouveau
        sinon:
            courant = soi.tete
            tantque courant.suivant != Rien:
                courant = courant.suivant
            courant.suivant = nouveau
        soi.taille += 1

    def contient(soi, valeur):
        """Vrai si la valeur figure dans la liste."""
        courant = soi.tete
        tantque courant != Rien:
            si courant.valeur == valeur:
                retourner Vrai
            courant = courant.suivant
        retourner Faux

    def retirer(soi, valeur):
        """Retire la première occurrence de la valeur ; renvoie Vrai si trouvée."""
        si soi.tete == Rien:
            retourner Faux
        si soi.tete.valeur == valeur:
            soi.tete = soi.tete.suivant
            soi.taille -= 1
            retourner Vrai
        precedent = soi.tete
        courant = soi.tete.suivant
        tantque courant != Rien:
            si courant.valeur == valeur:
                precedent.suivant = courant.suivant
                soi.taille -= 1
                retourner Vrai
            precedent = courant
            courant = courant.suivant
        retourner Faux

    def vers_liste(soi):
        """Renvoie une liste Frython des éléments dans l'ordre."""
        resultat = []
        courant = soi.tete
        tantque courant != Rien:
            resultat.ajouter(courant.valeur)
            courant = courant.suivant
        retourner resultat

    def inverser(soi):
        """Inverse la liste sur place."""
        precedent = Rien
        courant = soi.tete
        tantque courant != Rien:
            suivant = courant.suivant
            courant.suivant = precedent
            precedent = courant
            courant = suivant
        soi.tete = precedent

    def __len__(soi):
        retourner soi.taille

    def __str__(soi):
        retourner " -> ".joindre([chaine(v) pour v dans soi.vers_liste()])
