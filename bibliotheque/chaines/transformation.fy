"""Transformations courantes de chaînes de caractères."""

ACCENTS = {
    "à": "a", "â": "a", "ä": "a", "á": "a", "ã": "a",
    "ç": "c",
    "é": "e", "è": "e", "ê": "e", "ë": "e",
    "í": "i", "ì": "i", "î": "i", "ï": "i",
    "ñ": "n",
    "ó": "o", "ò": "o", "ô": "o", "ö": "o", "õ": "o",
    "ú": "u", "ù": "u", "û": "u", "ü": "u",
    "ý": "y", "ÿ": "y",
    "œ": "oe", "æ": "ae",
    "À": "A", "Â": "A", "Ä": "A", "Á": "A", "Ã": "A",
    "Ç": "C",
    "É": "E", "È": "E", "Ê": "E", "Ë": "E",
    "Í": "I", "Ì": "I", "Î": "I", "Ï": "I",
    "Ñ": "N",
    "Ó": "O", "Ò": "O", "Ô": "O", "Ö": "O", "Õ": "O",
    "Ú": "U", "Ù": "U", "Û": "U", "Ü": "U",
    "Ý": "Y", "Ÿ": "Y",
    "Œ": "OE", "Æ": "AE",
}


def normaliser_espaces(texte):
    """Réduit les suites d'espaces à un seul espace."""
    retourner " ".joindre(texte.diviser())


def sans_accents(texte):
    """Remplace les lettres accentuées usuelles par leur équivalent ASCII, sans changer la casse."""
    resultat = ""
    pour c dans texte:
        si c dans ACCENTS:
            resultat += ACCENTS[c]
        sinon:
            resultat += c
    retourner resultat


def slugifier(texte):
    """Transforme un texte en identifiant URL en minuscules séparé par des tirets."""
    base = sans_accents(texte).minuscule()
    morceaux = []
    courant = ""
    pour c dans base:
        si c.est_alphanum():
            courant += c
        sinonsi longueur(courant) > 0:
            morceaux.ajouter(courant)
            courant = ""
    si longueur(courant) > 0:
        morceaux.ajouter(courant)
    retourner "-".joindre(morceaux)


def camel_case(texte):
    """Convertit « texte en français » en « texteEnFrancais »."""
    mots = slugifier(texte).diviser("-")
    si longueur(mots) == 0:
        retourner ""
    resultat = mots[0]
    pour i dans intervalle(1, longueur(mots)):
        mot = mots[i]
        si longueur(mot) > 0:
            resultat += mot[0].majuscule() + mot[1:]
    retourner resultat


def serpent_case(texte):
    """Convertit un texte en snake_case ASCII."""
    retourner "_".joindre(slugifier(texte).diviser("-"))


def repeter(texte, n):
    """Répète le texte n fois."""
    si n < 0:
        lever ErreurValeur("le nombre de répétitions doit être positif")
    retourner texte * n


def tronquer(texte, longueur_max, suffixe="..."):
    """Tronque un texte et ajoute un suffixe s'il dépasse la taille maximale."""
    si longueur_max < 0:
        lever ErreurValeur("la longueur maximale doit être positive")
    si longueur(texte) <= longueur_max:
        retourner texte
    si longueur_max <= longueur(suffixe):
        retourner texte[:longueur_max]
    retourner texte[:longueur_max - longueur(suffixe)] + suffixe


def censurer(texte, mot):
    """Remplace toutes les occurrences d'un mot par des astérisques."""
    si longueur(mot) == 0:
        retourner texte
    retourner texte.remplacer(mot, "*" * longueur(mot))


def encadrer(texte, largeur=0, caractere="="):
    """Encadre un texte entre deux lignes de caractères."""
    largeur_texte = longueur(texte)
    si largeur > largeur_texte:
        largeur_texte = largeur
    bord = caractere * (largeur_texte + 4)
    marge = largeur_texte - longueur(texte)
    gauche = marge // 2
    droite = marge - gauche
    coeur = " " * gauche + texte + " " * droite
    retourner bord + "\n" + caractere + " " + coeur + " " + caractere + "\n" + bord
