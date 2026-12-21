# images_demo.fy — Images PPM, niveaux de gris, flou et contours avec le module image

importer image
importer fichiers

afficher("=== Création d'une image PPM 8×8 ===")
dossier = fichiers.dossier_temporaire()
source = fichiers.joindre(dossier, "frython_image_source.ppm")

lignes = ["P3", "8 8", "255"]
pour y dans intervalle(8):
    rangee = []
    pour x dans intervalle(8):
        rouge = x * 30
        vert = y * 30
        bleu = (x + y) * 15
        rangee.ajouter(f"{rouge} {vert} {bleu}")
    lignes.ajouter(" ".joindre(rangee))
fichiers.ecrire_texte(source, "\n".joindre(lignes) + "\n")

img = image.charger(source)
afficher("Dimensions :", img.largeur(), "×", img.hauteur())
affirmer(image.largeur(img) == 8)
affirmer(image.hauteur(img) == 8)

afficher("\n=== Filtres ===")
gris = image.niveaux_gris(img)
flou = image.flou(img)
contours = image.contours(img)
afficher("Gris :", gris.largeur(), "×", gris.hauteur())
afficher("Flou :", flou.largeur(), "×", flou.hauteur())
afficher("Contours :", contours.largeur(), "×", contours.hauteur())

afficher("\n=== Application par nom ===")
gris2 = image.appliquer(img, "gris")
afficher("applique('gris') :", gris2.largeur(), "×", gris2.hauteur())

afficher("\n=== Enregistrement et relecture ===")
sortie = fichiers.joindre(dossier, "frython_image_gris.ppm")
image.enregistrer(gris, sortie)
rechargee = image.charger(sortie)
afficher("Image relue :", rechargee.largeur(), "×", rechargee.hauteur())
afficher("Taille fichier :", fichiers.taille(sortie), "octets")

gris.enregistrer(fichiers.joindre(dossier, "frython_image_gris2.ppm"))
contours.enregistrer(fichiers.joindre(dossier, "frython_image_contours.ppm"))

fichiers.effacer(source)
fichiers.effacer(sortie)
fichiers.effacer(fichiers.joindre(dossier, "frython_image_gris2.ppm"))
fichiers.effacer(fichiers.joindre(dossier, "frython_image_contours.ppm"))
afficher("\nFichiers temporaires nettoyés.")
