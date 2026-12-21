"""Paquet csv_simple : lecture et écriture de CSV simples sans dépendance externe.

Gère les champs entre guillemets, les guillemets doublés et les séparateurs personnalisés.

Utilisation :
    importer csv_simple
    lignes = csv_simple.analyser_texte("nom,age\\nAlice,30\\nBob,25\\n")
    afficher(lignes[0]["nom"])
"""

importer fichiers


def echapper_champ(valeur, separateur=","):
    """Échappe un champ CSV si nécessaire."""
    texte = chaine(valeur)
    si '"' dans texte ou separateur dans texte ou "\n" dans texte:
        retourner '"' + texte.remplacer('"', '""') + '"'
    retourner texte


def decouper_ligne(ligne, separateur=","):
    """Découpe une ligne CSV en tenant compte des guillemets."""
    champs = []
    courant = ""
    entre_guillemets = Faux
    i = 0
    n = longueur(ligne)
    tantque i < n:
        c = ligne[i]
        si entre_guillemets:
            si c == '"':
                si i + 1 < n et ligne[i + 1] == '"':
                    courant += '"'
                    i += 1
                sinon:
                    entre_guillemets = Faux
            sinon:
                courant += c
        sinon:
            si c == '"':
                entre_guillemets = Vrai
            sinonsi c == separateur:
                champs.ajouter(courant)
                courant = ""
            sinon:
                courant += c
        i += 1
    champs.ajouter(courant)
    retourner champs


def analyser_texte(texte, separateur=",", entetes=Vrai):
    """Analyse un texte CSV ; renvoie une liste de dictionnaires ou de listes."""
    lignes = [l.remplacer("\r", "") pour l in texte.diviser("\n") if l.supprimer_espaces() != ""]
    si longueur(lignes) == 0:
        retourner []
    si non entetes:
        retourner [decouper_ligne(l, separateur) pour l in lignes]
    noms = decouper_ligne(lignes[0], separateur)
    resultats = []
    pour i dans intervalle(1, longueur(lignes)):
        valeurs = decouper_ligne(lignes[i], separateur)
        ligne = {}
        pour j dans intervalle(longueur(noms)):
            si j < longueur(valeurs):
                ligne[noms[j]] = valeurs[j]
            sinon:
                ligne[noms[j]] = ""
        resultats.ajouter(ligne)
    retourner resultats


def vers_csv(lignes, separateur=","):
    """Transforme une liste de listes en texte CSV."""
    si longueur(lignes) == 0:
        retourner ""
    sorties = []
    pour ligne dans lignes:
        champs = [echapper_champ(v, separateur) pour v dans ligne]
        sorties.ajouter(separateur.joindre(champs))
    retourner "\n".joindre(sorties)


def dicts_vers_csv(dictionnaires, colonnes=Rien, separateur=","):
    """Transforme une liste de dictionnaires en texte CSV avec en-tête."""
    si longueur(dictionnaires) == 0:
        retourner ""
    si colonnes == Rien:
        colonnes = liste(dictionnaires[0].cles())
    lignes = [colonnes]
    pour d dans dictionnaires:
        lignes.ajouter([d.obtenir(c, "") pour c dans colonnes])
    retourner vers_csv(lignes, separateur)


def lire_fichier(chemin, separateur=",", entetes=Vrai):
    """Lit et analyse un fichier CSV."""
    retourner analyser_texte(fichiers.lire_texte(chemin), separateur, entetes)


def ecrire_fichier(chemin, lignes, separateur=","):
    """Écrit une liste de listes dans un fichier CSV."""
    fichiers.ecrire_texte(chemin, vers_csv(lignes, separateur) + "\n")


def ecrire_dicts(chemin, dictionnaires, colonnes=Rien, separateur=","):
    """Écrit une liste de dictionnaires dans un fichier CSV."""
    fichiers.ecrire_texte(chemin, dicts_vers_csv(dictionnaires, colonnes, separateur) + "\n")
