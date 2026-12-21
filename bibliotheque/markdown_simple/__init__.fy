"""Paquet markdown_simple : convertit un Markdown simple en HTML.

Titres (#, ##, ###), listes à puces (- ou *), citations (>), gras (**texte**),
italique (*texte*), code en ligne (`code`) et échappement HTML de base.

Utilisation :
    importer markdown_simple
    afficher(markdown_simple.convertir("# Bonjour"))
"""

importer regex


def echapper_html(texte):
    """Échappe les caractères HTML spéciaux."""
    retourner texte.remplacer("&", "&amp;").remplacer("<", "&lt;").remplacer(">", "&gt;")


def appliquer_inline(texte):
    """Applique le gras, l'italique et le code en ligne à un fragment déjà échappé."""
    resultat = texte
    resultat = regex.remplacer(r"\*\*([^*]+)\*\*", resultat, "<strong>$1</strong>")
    resultat = regex.remplacer(r"__([^_]+)__", resultat, "<strong>$1</strong>")
    resultat = regex.remplacer(r"\*([^*]+)\*", resultat, "<em>$1</em>")
    resultat = regex.remplacer(r"`([^`]+)`", resultat, "<code>$1</code>")
    retourner resultat


def convertir_ligne(ligne):
    """Convertit une ligne Markdown simple en HTML."""
    texte = ligne.supprimer_espaces()
    si texte == "":
        retourner ""
    si texte.commencer_par("### "):
        retourner "<h3>" + appliquer_inline(echapper_html(texte[4:])) + "</h3>"
    si texte.commencer_par("## "):
        retourner "<h2>" + appliquer_inline(echapper_html(texte[3:])) + "</h2>"
    si texte.commencer_par("# "):
        retourner "<h1>" + appliquer_inline(echapper_html(texte[2:])) + "</h1>"
    si texte.commencer_par("> "):
        retourner "<blockquote>" + appliquer_inline(echapper_html(texte[2:])) + "</blockquote>"
    si texte.commencer_par("- ") ou texte.commencer_par("* "):
        retourner "<li>" + appliquer_inline(echapper_html(texte[2:])) + "</li>"
    retourner "<p>" + appliquer_inline(echapper_html(texte)) + "</p>"


def convertir(texte):
    """Convertit un document Markdown simple en fragment HTML."""
    lignes = texte.diviser("\n")
    sortie = []
    dans_liste = Faux
    pour ligne dans lignes:
        propre = ligne.supprimer_espaces()
        est_item = propre.commencer_par("- ") ou propre.commencer_par("* ")
        si est_item et non dans_liste:
            sortie.ajouter("<ul>")
            dans_liste = Vrai
        si non est_item et dans_liste:
            sortie.ajouter("</ul>")
            dans_liste = Faux
        si propre != "":
            sortie.ajouter(convertir_ligne(propre))
    si dans_liste:
        sortie.ajouter("</ul>")
    retourner "\n".joindre(sortie)


def vers_html(texte, titre="Document"):
    """Enveloppe le HTML converti dans un document HTML complet."""
    retourner "<!DOCTYPE html>\n<html lang=\"fr\">\n<head>\n<meta charset=\"utf-8\">\n<title>" + echapper_html(titre) + "</title>\n</head>\n<body>\n" + convertir(texte) + "\n</body>\n</html>"


def extraire_titres(texte):
    """Renvoie la liste des lignes de titre d'un document Markdown."""
    titres = []
    pour ligne dans texte.diviser("\n"):
        propre = ligne.supprimer_espaces()
        si propre.commencer_par("#"):
            titres.ajouter(propre)
    retourner titres


def compter_mots(texte):
    """Compte les mots du document Markdown."""
    retourner longueur(texte.diviser())
