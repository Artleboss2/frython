# Tests des modules natifs et des paquets Frython.

# --- Expressions régulières ---
importer regex
affirmer(regex.chercher("\\d+", "âge: 42 ans") == "42")
affirmer(regex.correspond("^[a-z]+$", "bonjour"))
affirmer(non regex.correspond("^[a-z]+$", "bonjour123"))
affirmer(regex.trouver_tous("\\d+", "1, 22, 333") == ["1", "22", "333"])
affirmer(regex.remplacer("(\\w+)@(\\w+)", "alice@test", "$2/$1") == "test/alice")
affirmer(regex.diviser(",\\s*", "a, b,c") == ["a", "b", "c"])
m = regex.compiler("(\\d+)-(\\d+)")
affirmer(m.chercher("bloc 12-34 fin") == "12-34")
g = regex.diviser("(\\d+)-(\\d+)", "x12-34y")
affirmer(g == ["x", "y"])
affirmer(regex.chercher("\\bchat\\b", "le chat dort") == "chat")
affirmer(regex.chercher("\\bchat\\b", "un chateau") == Rien)
# Unicode, propriétés et références multi-chiffres
affirmer(m.motif == "(\\d+)-(\\d+)")
affirmer(m.groupes == 2)
affirmer(regex.chercher(".", "é") == "é")
affirmer(regex.trouver_tous(".", "aé") == ["a", "é"])
affirmer(regex.remplacer(".", "é", "x") == "x")
affirmer(regex.remplacer(".", "aé", "x") == "xx")
affirmer(regex.correspond("[^a]", "é"))
affirmer(regex.chercher("\\b\\w+\\b", "café crème") == "café")
m10 = regex.compiler("(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)")
affirmer(m10.remplacer("abcdefghij", "$10-$1") == "j-a")

# --- Empreintes SHA-256 ---
importer empreintes
affirmer(empreintes.sha256("abc") == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
affirmer(empreintes.sha256("") == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
affirmer(longueur(empreintes.sha256("Frython")) == 64)

# --- Fichiers ---
importer fichiers
tmp = fichiers.dossier_temporaire()
base = fichiers.joindre(tmp, "frython_test_modules")
fichiers.effacer(base)
fichiers.creer_dossier(base)
chemin = fichiers.joindre(base, "exemple.txt")
fichiers.ecrire_texte(chemin, "ligne un\nligne deux\nligne trois\n")
affirmer(fichiers.existe(chemin))
affirmer(fichiers.taille(chemin) == 32)
affirmer(fichiers.nom(chemin) == "exemple.txt")
affirmer(fichiers.extension(chemin) == "txt")
affirmer(fichiers.lire_texte(chemin) == "ligne un\nligne deux\nligne trois\n")
fichiers.ecrire_texte(fichiers.joindre(base, "autre.fy"), "x = 1\n")
tous = fichiers.parcourir(base)
affirmer(longueur(tous) == 2)
affirmer(empreintes.sha256_fichier(chemin) == empreintes.sha256("ligne un\nligne deux\nligne trois\n"))

# Itération directe sur un fichier
f = ouvrir(chemin)
lignes = []
pour ligne dans f:
    lignes.append(ligne)
affirmer(lignes == ["ligne un\n", "ligne deux\n", "ligne trois\n"])
f.fermer()
f2 = ouvrir(chemin)
affirmer(f2.lire_lignes() == ["ligne un", "ligne deux", "ligne trois"])
f2.fermer()

# --- Images (PPM) ---
importer image
ppm = fichiers.joindre(base, "test.ppm")
fichiers.ecrire_texte(ppm, "P3\n2 2\n255\n255 0 0 0 255 0\n0 0 255 255 255 255\n")
img = image.charger(ppm)
affirmer(image.largeur(img) == 2)
affirmer(image.hauteur(img) == 2)
affirmer(img.largeur() == 2)
gris = image.niveaux_gris(img)
affirmer(gris.hauteur() == 2)
flou = image.flou(img)
affirmer(flou.largeur() == 2)
contours = image.contours(img)
affirmer(contours.largeur() == 2)
sortie = fichiers.joindre(base, "sortie.ppm")
gris.enregistrer(sortie)
recharge = image.charger(sortie)
affirmer(image.largeur(recharge) == 2)

# --- Parallélisme natif ---
importer parallelisme
affirmer(parallelisme.nb_coeurs() >= 1)
chemins = [fichiers.joindre(base, "exemple.txt"), fichiers.joindre(base, "autre.fy")]
empreintes_map = parallelisme.empreintes_fichiers(chemins)
affirmer(longueur(empreintes_map) == 2)
affirmer(empreintes_map[chemins[0]] == empreintes.sha256_fichier(chemins[0]))

journal = fichiers.joindre(base, "acces.log")
contenu_journal = "10.0.0.1 - - [12/Dec/2026:10:00:00] \"GET /index.html HTTP/1.1\" 200 512\n10.0.0.2 - - [12/Dec/2026:10:00:01] \"GET /absent HTTP/1.1\" 404 128\n10.0.0.1 - - [12/Dec/2026:10:00:02] \"POST /api HTTP/1.1\" 500 64\n10.0.0.3 - - [12/Dec/2026:10:00:03] \"GET /absent2 HTTP/1.1\" 404 128\n10.0.0.2 - - [12/Dec/2026:10:00:04] \"GET /page HTTP/1.1\" 200 256\n"
fichiers.ecrire_texte(journal, contenu_journal)
motif = "^(\\d+\\.\\d+\\.\\d+\\.\\d+) .* \"(?:GET|POST) [^\"]*\" (\\d{3})"
res = parallelisme.analyser_journal(journal, motif, 1, 2, 404)
affirmer(res["lignes"] == 5)
affirmer(res["erreurs"] == 2)
affirmer(longueur(res["ips"]) == 3)
affirmer(res["ips"]["10.0.0.1"] == 2)
affirmer(res["ips"]["10.0.0.2"] == 2)
affirmer(res["top"][0][0] == "10.0.0.1")
affirmer(res["top"][0][1] == 2)

# Analyse de journal par lots (plus de 1024 lignes) et cas limites
journal_long = fichiers.joindre(base, "long.log")
lignes_long = []
pour i dans intervalle(0, 2500):
    si i % 5 == 0:
        lignes_long.append("10.0.0.9 - - [x] \"GET /absent HTTP/1.1\" 404 1")
    sinon:
        lignes_long.append("10.0.0.1 - - [x] \"GET /ok HTTP/1.1\" 200 1")
fichiers.ecrire_texte(journal_long, "\n".joindre(lignes_long) + "\n")
res_long = parallelisme.analyser_journal(journal_long, motif, 1, 2, 404)
affirmer(res_long["lignes"] == 2500)
affirmer(res_long["erreurs"] == 500)
affirmer(res_long["ips"]["10.0.0.9"] == 500)
affirmer(res_long["ips"]["10.0.0.1"] == 2000)
affirmer(res_long["top"][0][0] == "10.0.0.1")
journal_crlf = fichiers.joindre(base, "crlf.log")
fichiers.ecrire_texte(journal_crlf, "10.0.0.1 - - [x] \"GET /a HTTP/1.1\" 404 1\r\n10.0.0.2 - - [x] \"GET /b HTTP/1.1\" 200 2\r\n")
res_crlf = parallelisme.analyser_journal(journal_crlf, motif, 1, 2, 404)
affirmer(res_crlf["lignes"] == 2)
affirmer(res_crlf["erreurs"] == 1)
journal_vide = fichiers.joindre(base, "vide.log")
fichiers.ecrire_texte(journal_vide, "")
res_vide = parallelisme.analyser_journal(journal_vide, motif, 1, 2, 404)
affirmer(res_vide["lignes"] == 0)
affirmer(res_vide["erreurs"] == 0)
affirmer(longueur(res_vide["ips"]) == 0)
affirmer(longueur(res_vide["top"]) == 0)

# Traitement d'images en parallèle
images = []
pour i dans intervalle(0, 4):
    p = fichiers.joindre(base, "lot_" + chaine(i) + ".ppm")
    fichiers.ecrire_texte(p, "P3\n2 2\n255\n255 0 0 0 255 0\n0 0 255 255 255 255\n")
    images.append(p)
dossier_sortie = fichiers.joindre(base, "filtrees")
n = parallelisme.traiter_images(images, "gris", dossier_sortie)
affirmer(n == 4)
affirmer(fichiers.existe(fichiers.joindre(dossier_sortie, "lot_0.ppm")))

fichiers.effacer(base)

# --- Paquets utilisateur ---
de paquets.mesoutils importer saluer, double, carre
affirmer(saluer("Frython") == "Bonjour Frython !")
affirmer(double(21) == 42)
affirmer(carre(7) == 49)
importer paquets.mesoutils comme mu
affirmer(mu.nom == "mesoutils")
affirmer(mu.maths.cube(3) == 27)
importer paquets.mesoutils.maths
affirmer(paquets.mesoutils.maths.carre(6) == 36)
affirmer(paquets.version_paquet == "1.0")

# Paquet dont le __init__.fy n'importe pas ses sous-modules
de paquets.paquet_autonome importer outils
affirmer(outils.base == 10)
de paquets.paquet_autonome.outils importer maths
affirmer(maths.carre(5) == 25)
affirmer(outils.maths.carre(4) == 16)
affirmer(paquets.paquet_autonome.outils.maths.carre(3) == 9)

# --- Arité du palier entier et du chemin fusionné ---
déf arite_deux(n, m):
    si n <= 0:
        retourner m
    retourner arite_deux(n - 1)

essayer:
    arite_deux(3, 1)
    affirmer(Faux)
sauf ErreurType:
    passer

déf sans_argument():
    retourner 1

déf appelle_avec_un(a):
    retourner sans_argument(a + 1)

essayer:
    appelle_avec_un(4)
    affirmer(Faux)
sauf ErreurType:
    passer

afficher("Tous les tests des modules et paquets sont passés ✅")
