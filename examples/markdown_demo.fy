# markdown_demo.fy — Convertir du Markdown simple en HTML avec le paquet markdown_simple

importer markdown_simple

document = """# Guide rapide de Frython

Frython est un langage **natif** et *français*.

## Fonctionnalités

- Syntaxe en français
- Modules natifs en Rust
- Paquets `.fy` réutilisables

> Le code doit rester lisible.

## Exemple de code

Utilisez `afficher("Bonjour")` pour commencer.
"""

afficher("=== HTML généré ===")
afficher(markdown_simple.convertir(document))

afficher("\n=== Titres extraits ===")
pour titre dans markdown_simple.extraire_titres(document):
    afficher(" ", titre)

afficher("\n=== Statistiques ===")
afficher("Mots :", markdown_simple.compter_mots(document))
afficher("Caractères :", longueur(document))

afficher("\n=== Échappement HTML ===")
afficher(markdown_simple.convertir("Attention : <script>alert('x')</script> & compagnie"))
afficher(markdown_simple.convertir("Un **gras**, un *italique* et du `code`."))

afficher("\n=== Page HTML complète ===")
page = markdown_simple.vers_html("# Titre\n\nBonjour **Frython** !", "Démo Markdown")
afficher("Longueur de la page :", longueur(page))
afficher("Contient <h1> :", "<h1>" dans page)
afficher("Contient <title> :", "<title>" dans page)
