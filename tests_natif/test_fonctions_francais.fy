# Couverture des 379 éléments de la liste en français (natif Rust).
# Chaque assertion vérifie un nom français, un opérateur ou une méthode.

# 1. Opérateurs, annotations, ellipse, walrus, match/case
x = 10
x //= 2
x **= 3
affirmer x == 125
affirmer ((n := 4) + 1) == 5 et n == 4
def ajouter_ancre(a: entier, b: entier = 2) -> entier:
    retourner a + b
affirmer ajouter_ancre(3) == 5
affirmer ... == ...
affirmer ([1, 2] @ [3, 4]) == 11
affirmer ([[1, 2], [3, 4]] @ [[5, 6], [7, 8]]) == [[19, 22], [43, 50]]
affirmer (7 & 3) == 3 et (7 | 8) == 15 et (7 ^ 1) == 6
affirmer (1 << 3) == 8 et (8 >> 2) == 2 et (~0) == -1

def classer(v):
    correspondre v:
        cas 1:
            retourner "un"
        cas 2 | 3:
            retourner "deux-trois"
        cas (a, b) si a > b:
            retourner "desc:" + chaine(a) + "," + chaine(b)
        cas [a, b]:
            retourner "liste:" + chaine(a + b)
        cas _:
            retourner "autre"
affirmer classer(1) == "un"
affirmer classer(3) == "deux-trois"
affirmer classer((5, 2)) == "desc:5,2"
affirmer classer([4, 5]) == "liste:9"
affirmer classer(9) == "autre"
mot = "xyz"
match mot:
    case "abc":
        affirmer Faux
    case _:
        affirmer Vrai

# 2. Fonctions intégrées françaises
affirmer absolu(-3) == 3
affirmer tous([Vrai, 1])
affirmer certains([Faux, 1])
affirmer en_ascii("é") == "'\\xe9'"
affirmer binaire(5) == "0b101"
affirmer booleen(0) == Faux et booleen(2) == Vrai
affirmer hexadecimal(255) == "0xff" et octal(8) == "0o10"
affirmer appelable(classer) et non appelable(3)
affirmer caractere(65) == "A" et ordinal("A") == 65
affirmer division_modulo(7, 3) == (2, 1)
affirmer division_modulo(-7, 3) == (-3, 2)
affirmer liste(enumerer(["a"])) == [(0, "a")]
affirmer evaluer("2 + 3") == 5
executer("variable_exec = 9")
affirmer variable_exec == 9
affirmer liste(filtrer(lambda v: v % 2 == 0, [1, 2, 3, 4])) == [2, 4]
affirmer decimal("2.5") == 2.5
affirmer formater(0.25, ".2f") == "0.25"
affirmer somme([1, 2, 3]) == 6
affirmer maximum([1, 9, 3]) == 9 et minimum([1, 9, 3]) == 1
affirmer arrondir(2.6) == 3
affirmer puissance(2, 5) == 32
affirmer representation("a") == "'a'"
affirmer inverser([1, 2]) == [2, 1]
affirmer trier([3, 1, 2]) == [1, 2, 3]
affirmer liste(zipper([1, 2], [3, 4])) == [(1, 3), (2, 4)]
affirmer liste(mapper(lambda v: v * 2, [1, 2])) == [2, 4]
it = iterer([1, 2])
affirmer suivant(it) == 1 et prochain(it) == 2
it2 = iterer_async([3])
affirmer prochain_async(it2) == 3
affirmer prochain_async(it2, "fin") == "fin"
affirmer hacher("abc") == hacher("abc")
affirmer identifiant([1]) != 0
affirmer est_instance(1, entier) et non est_instance(1, booleen)
affirmer est_sous_classe(booleen, entier) et sous_classe(booleen, entier)
affirmer longueur(octets("abc")) == 3
affirmer chaine(type(1)) == "entier"
affirmer longueur(type.ordre_resolution(entier)) == 2
affirmer chaine(type.ordre_resolution(entier)[0]) == "entier"
affirmer "compter_bits" dans repertoire(1)
affirmer variables_globales()["x"] == 125
affirmer variables_locales()["x"] == 125
affirmer variables(objet()) == {}
code = compiler("x + 1", "<test>", "eval")
affirmer code == "x + 1"
affirmer point_arret() == Rien
affirmer liste(vue_memoire(octets("ab"))) == [97, 98]
affirmer tableau_octets([1, 2]) == tableau_octets([1, 2])
affirmer ensemble_fige([1, 2]) == ensemble([1, 2])
affirmer complexe(2, 3) == complexe("2+3j")
affirmer Vrai == bool(1) et Rien == None
affirmer non (0 et 1) et (0 ou 2)

# Attributs et objets
o = objet()
definir_attribut(o, "v", 7)
affirmer a_attribut(o, "v")
affirmer obtenir_attribut(o, "v") == 7
affirmer obtenir_attribut(o, "absent", 42) == 42
supprimer_attribut(o, "v")
affirmer non a_attribut(o, "v")

classe Compteur:
    def __init__(soi, v):
        soi._v = v
    @propriete
    def valeur(soi):
        retourner soi._v
    @valeur.modificateur
    def valeur(soi, v):
        soi._v = v
    @methode_statique
    def double(x):
        retourner x * 2
    @methode_classe
    def nom(cls):
        retourner cls.__name__

cc = Compteur(5)
affirmer cc.valeur == 5
cc.valeur = 9
affirmer cc.valeur == 9
affirmer cc.double(3) == 6
affirmer Compteur.nom() == "Compteur"
p = propriete(lambda obj: 4)
affirmer est_instance(p, propriete)
q = p.accesseur(lambda obj: 8).modificateur(lambda obj, v: Rien).suppresseur(lambda obj: Rien)
affirmer est_instance(q, propriete)

# 3. Méthodes des chaînes
affirmer "abc".capitaliser() == "Abc"
affirmer "a".centrer(3) == " a "
affirmer "abc".compter("a") == 1
affirmer "abc".encoder() == octets("abc")
affirmer "abc".finir_par("c")
affirmer "a\tb".expandre_tabs(4) == "a   b"
affirmer "abc".trouver("b") == 1
affirmer "{x}".formater(x=3) == "3"
affirmer "{x}".formater_map({"x": 3}) == "3"
affirmer "abc".indice("b") == 1
affirmer "abc1".est_alphanum() et "abc".est_alpha()
affirmer "abc".est_ascii() et "12".est_decimal() et "12".est_digit()
affirmer "abc1".est_identifiant() et non "1abc".est_identifiant()
affirmer "abc".est_minuscule() et "ABC".est_majuscule()
affirmer "12".est_numerique() et "abc".est_imprimable()
affirmer " ".est_espace() et "Bonjour Le Monde".est_titre()
affirmer "-".joindre(["a", "b"]) == "a-b"
affirmer "a".aligner_gauche(3) == "a  "
affirmer "ABC".minuscule() == "abc"
affirmer "  a".supprimer_espaces_gauche() == "a"
affirmer "a  ".supprimer_espaces_droite() == "a"
affirmer " a ".supprimer_espaces() == "a"
affirmer "abc".commencer_par("a")
affirmer "a-b".partitionner("-") == ("a", "-", "b")
affirmer "a-b-c".rpartitionner("-") == ("a-b", "-", "c")
affirmer "abc".supprimer_prefixe("a") == "bc"
affirmer "abc".supprimer_suffixe("c") == "ab"
affirmer "abc".remplacer("b", "z") == "azc"
affirmer "bonjour".trouver_dernier("o") == 4
affirmer "bonjour".indice_dernier("o") == 4
affirmer "a".aligner_droite(3) == "  a"
affirmer "a-b-c".diviser_droite("-", 1) == ["a-b", "c"]
affirmer "a-b".diviser("-") == ["a", "b"]
affirmer "a\nb".diviser_lignes() == ["a", "b"]
affirmer "abc".inverser_casse() == "ABC"
affirmer "abc".titrer() == "Abc"
affirmer "abc".majuscule() == "ABC"
affirmer "a".remplir_zeros(3) == "00a"
affirmer "abc".replier_casse() == "abc"
tbl = "abc".creer_table("ab", "xy")
affirmer "abc".traduire(tbl) == "xyc"

# 4. Octets et tableaux d'octets
b = octets("abc")
affirmer b.capitaliser() == octets("Abc")
affirmer octets("ab").centrer(4) == octets(" ab ")
affirmer b.compter(octets("a")) == 1
affirmer octets("hé", "latin-1").decoder("latin-1") == "hé"
affirmer b.finir_par(octets("c"))
affirmer b.expandre_tabs(4) == b
affirmer b.trouver(octets("b")) == 1
affirmer octets.depuis_hexadecimal("6162") == octets("ab")
affirmer b.hexadecimal() == "616263"
affirmer b.indice(octets("c")) == 2
affirmer octets("ab1").est_alphanum() et octets("ab").est_alpha()
affirmer b.est_ascii() et octets("12").est_digit() et octets("ab").est_minuscule()
affirmer octets(" ").est_espace() et octets("Ab").est_titre() et octets("AB").est_majuscule()
affirmer octets("-").joindre([octets("a"), octets("b")]) == octets("a-b")
affirmer b.aligner_gauche(5) == octets("abc  ")
affirmer b.minuscule() == b
affirmer octets("  a").supprimer_espaces_gauche() == octets("a")
affirmer octets("a  ").supprimer_espaces_droite() == octets("a")
affirmer octets(" a ").supprimer_espaces() == octets("a")
tb = octets.creer_table(octets("ab"), octets("xy"))
affirmer octets("abc").traduire(tb) == octets("xyc")
affirmer b.partitionner(octets("b")) == (octets("a"), octets("b"), octets("c"))
affirmer b.rpartitionner(octets("b")) == (octets("a"), octets("b"), octets("c"))
affirmer b.supprimer_prefixe(octets("a")) == octets("bc")
affirmer b.supprimer_suffixe(octets("c")) == octets("ab")
affirmer b.remplacer(octets("b"), octets("z")) == octets("azc")
affirmer b.trouver_dernier(octets("b")) == 1
affirmer b.indice_dernier(octets("c")) == 2
affirmer b.aligner_droite(5) == octets("  abc")
affirmer b.diviser_droite(octets("b")) == [octets("a"), octets("c")]
affirmer b.diviser(octets("b")) == [octets("a"), octets("c")]
affirmer octets("a\nb").diviser_lignes() == [octets("a"), octets("b")]
affirmer b.commencer_par(octets("a"))
affirmer b.inverser_casse() == octets("ABC")
affirmer octets("abc").titrer() == octets("Abc")
affirmer b.majuscule() == octets("ABC")
affirmer octets("a").remplir_zeros(3) == octets("00a")

ba = tableau_octets([1, 2])
ba.ajouter(3)
affirmer ba == tableau_octets([1, 2, 3])
ba.inserer(0, 0)
affirmer ba == tableau_octets([0, 1, 2, 3])
ba.etendre([4, 5])
affirmer ba == tableau_octets([0, 1, 2, 3, 4, 5])
ba.retirer(5)
ba.inverser()
affirmer ba == tableau_octets([4, 3, 2, 1, 0])
affirmer ba.extraire() == 0
ba.redimensionner(6)
affirmer longueur(ba) == 6
affirmer ba.copier() == ba
ba.vider()
affirmer longueur(ba) == 0

# 5. Vues mémoire
mv = vue_memoire(tableau_octets([1, 2, 3, 4]))
affirmer mv.compter(2) == 1
affirmer mv.indice(3) == 2
affirmer mv.hexadecimal() == "01020304"
affirmer mv.en_octets() == octets([1, 2, 3, 4])
affirmer mv.vers_liste() == [1, 2, 3, 4]
affirmer mv.en_lecture_seule()[0] == 1
cast = mv.reinterpreter("H")
affirmer longueur(cast) == 2
mv2 = vue_memoire(tableau_octets([1, 2]))
affirmer mv2.liberer() == Rien

# 6. Nombres, booléens, complexes
affirmer (5).compter_bits() == 2
affirmer (5).longueur_bits() == 3
affirmer (-3).conjugue() == -3
affirmer (4).est_entier()
affirmer (5).rapport_entier() == (5, 1)
affirmer (1.5).rapport_entier() == (3, 2)
affirmer (4.0).est_entier() et non (4.5).est_entier()
affirmer (1.5).conjugue() == 1.5
affirmer (1.5).hexadecimal() == "0x1.8000000000000p+0"
affirmer decimal.depuis_hexadecimal("0x1.8p+0") == 1.5
affirmer decimal.depuis_nombre(3) == 3.0
affirmer (5).vers_octets(1, "big") == octets([5])
affirmer entier.depuis_octets(octets([1, 0]), "big") == 256
affirmer Vrai.compter_bits() == 1
affirmer Vrai.longueur_bits() == 1
affirmer Vrai.conjugue() == 1
affirmer Vrai.rapport_entier() == (1, 1)
affirmer Vrai.est_entier()
affirmer Vrai.vers_octets(1, "big") == octets([1])
affirmer booleen.depuis_octets(octets([1]), "big") == Vrai
affirmer complexe(2, 3).conjugue() == complexe(2, -3)
affirmer complexe.depuis_nombre(4) == complexe(4, 0)

# 7. Listes, tuples, intervalles, tranches
l = [1, 2]
l.ajouter(3)
l.inserer(0, 0)
l.etendre([4])
affirmer l == [0, 1, 2, 3, 4]
affirmer l.compter(2) == 1
affirmer l.indice(3) == 3
l.retirer(4)
affirmer l.extraire() == 3
l.inverser()
affirmer l == [2, 1, 0]
l.trier()
affirmer l == [0, 1, 2]
affirmer l.copier() == l
l.vider()
affirmer l == []
affirmer (1, 2, 3).compter(2) == 1
affirmer (1, 2, 3).indice(3) == 2
affirmer intervalle(0, 10, 2).compter(4) == 1
affirmer intervalle(0, 10, 2).indice(6) == 3
affirmer tranche(1, 5, 2).indices(10) == (1, 5, 2)
affirmer tranche(None, None, -1).indices(3) == (2, -1, -1)

# 8. Dictionnaires, ensembles, frozensets
d = {"a": 1}
affirmer d.cles() == ["a"] et d.valeurs() == [1]
affirmer d.elements() == [("a", 1)]
affirmer d.obtenir("a") == 1 et d.obtenir("z", 9) == 9
affirmer d.obtenir_ou_creer("b", 2) == 2
d.mettre_a_jour({"c": 3})
affirmer d.extraire("c") == 3
affirmer d.extraire_dernier() == ("b", 2)
affirmer d.copier() == {"a": 1}
d.vider()
affirmer d == {}
df = dictionnaire.depuis_cles(["x", "y"], 0)
affirmer df == {"x": 0, "y": 0}

e1 = ensemble([1, 2])
e1.ajouter_ensemble(3)
affirmer e1 == ensemble([1, 2, 3])
affirmer e1.union(ensemble([4])) == ensemble([1, 2, 3, 4])
affirmer e1.intersection(ensemble([2, 9])) == ensemble([2])
affirmer e1.difference(ensemble([1])) == ensemble([2, 3])
affirmer e1.difference_symetrique(ensemble([3, 4])) == ensemble([1, 2, 4])
affirmer e1.est_sous_ensemble(ensemble([1, 2, 3, 4]))
affirmer e1.est_sur_ensemble(ensemble([1]))
affirmer e1.est_disjoint(ensemble([9]))
e1.difference_sur_place(ensemble([1]))
affirmer e1 == ensemble([2, 3])
e1.intersection_sur_place(ensemble([3, 4]))
affirmer e1 == ensemble([3])
e1.difference_symetrique_sur_place(ensemble([3, 5]))
affirmer e1 == ensemble([5])
e1.mettre_a_jour(ensemble([6]))
affirmer e1 == ensemble([5, 6])
e1.ecarter(5)
e1.retirer(6)
affirmer longueur(e1) == 0
e1.ajouter(7)
affirmer e1.extraire_aleatoire() == 7
e2 = ensemble([1])
affirmer e2.copier() == ensemble([1])
e2.vider()
affirmer longueur(e2) == 0

fs = ensemble_fige([1, 2])
affirmer fs.copier() == ensemble_fige([1, 2])
affirmer fs.union(ensemble_fige([3])) == ensemble_fige([1, 2, 3])
affirmer fs.intersection(ensemble_fige([2, 9])) == ensemble_fige([2])
affirmer fs.difference(ensemble_fige([1])) == ensemble_fige([2])
affirmer fs.difference_symetrique(ensemble_fige([2, 3])) == ensemble_fige([1, 3])
affirmer fs.est_disjoint(ensemble_fige([9]))
affirmer fs.est_sous_ensemble(ensemble_fige([1, 2, 3]))
affirmer fs.est_sur_ensemble(ensemble_fige([1]))

# 9. Types divers
affirmer est_instance(tranche(1), tranche)
affirmer chaine(type(tranche(1))) == "tranche"

# 10. Cas limites corrigés
affirmer (-1).vers_octets(9, "big", signe=Vrai) == octets([255, 255, 255, 255, 255, 255, 255, 255, 255])
affirmer (-5).vers_octets(9, "big", signe=Vrai) == octets([255, 255, 255, 255, 255, 255, 255, 255, 251])
affirmer (-5).vers_octets(9, "little", signe=Vrai) == octets([251, 255, 255, 255, 255, 255, 255, 255, 255])
affirmer (5).vers_octets(9, "big") == octets([0, 0, 0, 0, 0, 0, 0, 0, 5])
affirmer (-5).vers_octets(1, "big", signe=Vrai) == octets([251])
affirmer entier.depuis_octets(octets([255]), "big", signe=Vrai) == -1
affirmer entier.depuis_octets(octets([255]), "big") == 255
essayer:
    (-5).vers_octets(9, "big")
    affirmer Faux
sauf ErreurDebordement:
    passer
essayer:
    (-129).vers_octets(1, "big", signe=Vrai)
    affirmer Faux
sauf ErreurDebordement:
    passer
essayer:
    entier.depuis_octets(octets([1, 0, 0, 0, 0, 0, 0, 0, 0]), "big")
    affirmer Faux
sauf ErreurDebordement:
    passer
essayer:
    entier.depuis_octets(octets([255, 255, 255, 255, 255, 255, 255, 255]), "big")
    affirmer Faux
sauf ErreurDebordement:
    passer
affirmer "  a b ".diviser(None, 0) == ["a b "]
affirmer "  a b ".diviser(None, 1) == ["a", "b "]
affirmer "  a  b  c  ".diviser(None, 1) == ["a", "b  c  "]
tb2 = octets.creer_table(octets("ab"), octets("xy"))
affirmer chaine(type(tb2)) == "octets" et longueur(tb2) == 256
affirmer octets("abc").traduire(tb2) == octets("xyc")
affirmer octets("abc").traduire(tb2, octets("b")) == octets("xc")
ff = ensemble_fige([1, 2])
affirmer chaine(type(ff)) == "ensemble_fige"
affirmer hacher(ff) == hacher(ensemble_fige([2, 1]))
affirmer chaine(type(ff.copier())) == "ensemble_fige"
affirmer chaine(type(ff.union(ensemble_fige([3])))) == "ensemble_fige"
affirmer ({ff: "ok"})[ensemble_fige([2, 1])] == "ok"
essayer:
    ff.ajouter(3)
    affirmer Faux
sauf ErreurType:
    passer
essayer:
    ff.mettre_a_jour(ensemble([3]))
    affirmer Faux
sauf ErreurType:
    passer
essayer:
    ff.difference_sur_place(ensemble([1]))
    affirmer Faux
sauf ErreurType:
    passer
essayer:
    hacher(tableau_octets([1]))
    affirmer Faux
sauf ErreurType:
    passer
essayer:
    complexe(complexe(1, 2), 3)
    affirmer Faux
sauf ErreurType:
    passer
