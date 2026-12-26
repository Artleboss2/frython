# test_langage.fy — Vérification du langage Frython natif (v2).

# --- Nombres et opérateurs ---
affirmer 1 + 2 * 3 == 7
affirmer (1 + 2) * 3 == 9
affirmer 7 // 2 == 3
affirmer -7 // 2 == -4
affirmer -7 % 3 == 2
affirmer 2 ** 10 == 1024
affirmer 10 / 4 == 2.5
affirmer 2 ** 0.5 > 1.41 et 2 ** 0.5 < 1.42
affirmer 5 > 3 > 1
affirmer non (1 == 2)
affirmer Vrai et non Faux
affirmer Rien est Rien
affirmer "a" dans "chat"
affirmer "z" non dans "chat"
affirmer 3 dans [1, 2, 3]
affirmer 4 non dans (1, 2, 3)
affirmer "cle" dans {"cle": 1}

# --- Chaînes ---
s = "Bonjour le Monde"
affirmer longueur(s) == 16
affirmer s.majuscule() == "BONJOUR LE MONDE"
affirmer s.minuscule() == "bonjour le monde"
affirmer "  salut  ".supprimer_espaces() == "salut"
affirmer "a,b,c".diviser(",") == ["a", "b", "c"]
affirmer "-".joindre(["a", "b", "c"]) == "a-b-c"
affirmer s.remplacer("Monde", "Frython") == "Bonjour le Frython"
affirmer s.commencer_par("Bonjour")
affirmer s.finir_par("Monde")
affirmer s.trouver("le") == 8
affirmer s.compter("o") == 3
affirmer "abc".est_alpha() et "123".est_digit() et "abc123".est_alphanum()
affirmer "bonjour"[0] == "b" et "bonjour"[-1] == "r"
affirmer "bonjour"[1:4] == "onj"
affirmer "bonjour"[::-1] == "ruojnob"
affirmer "ab" * 3 == "ababab"
affirmer chaine(42) == "42" et entier("42") == 42 et decimal("2.5") == 2.5
affirmer f"{3.14159:.2f}" == "3.14"
affirmer f"{42:5d}" == "   42"
affirmer f"{'x':<5}" == "x    "
affirmer f"{'x':^5}" == "  x  "
affirmer f"{'a' * 2}" == "aa"
affirmer f"{Vrai}" == "Vrai" et f"{Rien}" == "Rien"

# --- Listes, tuples, dictionnaires, ensembles ---
l = [3, 1, 2]
l.ajouter(4)
l.inserer(0, 0)
affirmer l == [0, 3, 1, 2, 4]
l.retirer(3)
affirmer l.extraire() == 4
affirmer l == [0, 1, 2]
affirmer l[1:] == [1, 2] et l[:2] == [0, 1] et l[::2] == [0, 2]
affirmer l[-1] == 2
l[0] = 9
affirmer l == [9, 1, 2]
l2 = l.copier()
l2.trier()
affirmer l2 == [1, 2, 9] et l == [9, 1, 2]
l2.trier(reverse=Vrai)
affirmer l2 == [9, 2, 1]
affirmer somme([1, 2, 3, 4]) == 10
affirmer maximum([1, 5, 3]) == 5 et minimum(4, 2, 8) == 2
affirmer maximum(["a", "zzz", "bb"], key=longueur) == "zzz"

d = {"a": 1, "b": 2}
d["c"] = 3
affirmer longueur(d) == 3
affirmer d["b"] == 2
affirmer d.obtenir("z", 0) == 0
affirmer d.obtenir("z") est Rien
affirmer trier(d.cles()) == ["a", "b", "c"]
affirmer somme(d.valeurs()) == 6
affirmer d.elements()[1] == ("b", 2)
affirmer d.extraire("a") == 1
affirmer "a" non dans d
d.mettre_a_jour({"x": 10})
affirmer d["x"] == 10
affirmer d.definir_defaut("y", 5) == 5
affirmer d.definir_defaut("y", 99) == 5

e = ensemble([1, 2, 2, 3])
affirmer longueur(e) == 3
e.ajouter(4)
e.ecarter(1)
affirmer trier(e) == [2, 3, 4]
affirmer ensemble([2, 3]).est_sous_ensemble(e)
affirmer trier(e.union(ensemble([9]))) == [2, 3, 4, 9]
affirmer trier(e.difference(ensemble([2]))) == [3, 4]

t = (1, 2, 3)
affirmer t[1] == 2 et longueur(t) == 3
affirmer (1,) == tuple([1])
a, b = 1, 2
a, b = b, a
affirmer a == 2 et b == 1
x, y, z = [10, 20, 30]
affirmer x + y + z == 60

# --- Structures de contrôle ---
total = 0
pour i dans intervalle(10):
    si i % 2 == 0:
        continuer
    si i == 7:
        casser
    total += i
affirmer total == 9

n = 0
tantque n < 5:
    n += 1
affirmer n == 5

mention = ""
score = 75
si score >= 90:
    mention = "Excellent"
sinonsi score >= 75:
    mention = "Bien"
sinonsi score >= 60:
    mention = "Passable"
sinon:
    mention = "Insuffisant"
affirmer mention == "Bien"

affirmer ("pair" si 4 % 2 == 0 sinon "impair") == "pair"

paires = [i pour i dans intervalle(10) si i % 2 == 0]
affirmer paires == [0, 2, 4, 6, 8]
carres = {n: n * n pour n dans intervalle(1, 5)}
affirmer carres == {1: 1, 2: 4, 3: 9, 4: 16}
uniques = {c pour c dans "frython" si c != "y"}
affirmer "y" non dans uniques et "f" dans uniques
matrice = [[i * j pour j dans intervalle(1, 4)] pour i dans intervalle(1, 4)]
affirmer matrice[2][2] == 9
affirmer somme(x * x pour x dans intervalle(5)) == 30
affirmer tous(x > 0 pour x dans [1, 2, 3])
affirmer aucun(x < 0 pour x dans [1, 2, 3])

# --- Fonctions ---
déf addition(x, y=10):
    retourner x + y

affirmer addition(5) == 15
affirmer addition(5, 2) == 7
affirmer addition(y=1, x=2) == 3

déf somme_tout(*nombres, base=0):
    s = base
    pour v dans nombres:
        s += v
    retourner s

affirmer somme_tout(1, 2, 3) == 6
affirmer somme_tout(1, 2, 3, base=10) == 16

déf options(**kwargs):
    retourner kwargs

affirmer options(a=1, b=2) == {"a": 1, "b": 2}

déf compteur():
    n = 0
    déf increment():
        nonlocal n
        n += 1
        retourner n
    retourner increment

c = compteur()
affirmer c() == 1 et c() == 2

doubler = lambda x: x * 2
affirmer doubler(21) == 42
affirmer liste(mapper(lambda x: x * x, [1, 2, 3])) == [1, 4, 9]
affirmer liste(filtrer(lambda x: x % 2 == 0, [1, 2, 3, 4])) == [2, 4]
affirmer liste(enumerer(["a", "b"], 1)) == [(1, "a"), (2, "b")]
affirmer liste(zipper([1, 2], ["a", "b"])) == [(1, "a"), (2, "b")]

déf factorielle(n):
    si n <= 1:
        retourner 1
    retourner n * factorielle(n - 1)
affirmer factorielle(10) == 3628800

déf decorateur(fonction):
    déf enveloppe(*args, **kwargs):
        retourner fonction(*args, **kwargs) + 1
    retourner enveloppe

@decorateur
déf valeur():
    retourner 41
affirmer valeur() == 42

# --- Classes ---
classe Animal:
    déf __init__(soi, nom, age):
        soi.nom = nom
        soi.age = age

    déf parler(soi):
        retourner "..."

    déf __str__(soi):
        retourner f"{soi.nom} ({soi.age} ans)"

    déf anniversaire(soi):
        soi.age += 1
        retourner soi.age

classe Chien(Animal):
    déf __init__(soi, nom, age, race):
        super().__init__(nom, age)
        soi.race = race

    déf parler(soi):
        retourner "Ouaf!"

rex = Chien("Rex", 3, "Berger")
affirmer rex.nom == "Rex" and rex.race == "Berger"
affirmer rex.parler() == "Ouaf!"
affirmer chaine(rex) == "Rex (3 ans)"
affirmer rex.anniversaire() == 4
rex.couleur = "marron"
affirmer rex.couleur == "marron"

animaux = [Animal("X", 1), Chien("Y", 2, "Z")]
affirmer animaux[0].parler() == "..." et animaux[1].parler() == "Ouaf!"
affirmer estinstance(rex, Animal) et estinstance(rex, Chien)
affirmer non estinstance(animaux[0], Chien)

# --- Exceptions ---
capture = ""
essayer:
    lever ErreurValeur("problème")
sauf ErreurValeur comme err:
    capture = err.message
affirmer capture == "problème"

essayer:
    x = 1 / 0
sauf ErreurDivisionZero:
    capture = "division"
affirmer capture == "division"

essayer:
    x = 1 / 0
sauf ZeroDivisionError:
    capture = "alias"
enfin:
    capture += "-enfin"
affirmer capture == "alias-enfin"

essayer:
    lever ErreurType("mauvais type")
sauf ErreurValeur:
    capture = "faux"
sauf (ErreurType, ErreurValeur):
    capture = "bon"
affirmer capture == "bon"

essayer:
    affirmer Faux, "message"
sauf ErreurAssertion comme e:
    capture = e.message
affirmer capture.finir_par("message")

# --- Erreurs personnalisées (héritage des erreurs prédéfinies) ---
classe ErreurReseau(ErreurValeur):
    passer

classe ErreurConfiguration(Erreur):
    déf __init__(soi, cle, detail):
        soi.message = "configuration invalide pour « " + cle + " » : " + detail

essayer:
    lever ErreurReseau("délai dépassé")
sauf ErreurValeur comme e:
    affirmer e.type == "ErreurReseau"
    affirmer e.message == "délai dépassé"

essayer:
    lever ErreurConfiguration("port", "valeur absente")
sauf Erreur comme e:
    affirmer e.type == "ErreurConfiguration"
    affirmer e.message == "configuration invalide pour « port » : valeur absente"

affirmer est_sous_classe(ErreurReseau, ErreurValeur)
affirmer est_sous_classe(ErreurReseau, Erreur)
affirmer estinstance(ErreurConfiguration("x", "y"), Erreur)
affirmer non estinstance(ErreurReseau("x"), ErreurType)

# Une erreur personnalisée non attrapée garde son type et son message.
essayer:
    essayer:
        lever ErreurReseau("injoignable")
    sauf ErreurType:
        capture = "faux"
sauf ErreurValeur comme e:
    capture = e.message
affirmer capture == "injoignable"

# --- Modules ---
importer mathématiques
affirmer mathématiques.plancher(2.9) == 2
affirmer mathématiques.plafond(2.1) == 3
affirmer mathématiques.absolu(-3.5) == 3.5
affirmer mathématiques.racine_carree(16) == 4.0
affirmer mathématiques.pi > 3.14 et mathématiques.pi < 3.15

importer mathématiques comme m
affirmer m.puissance(2, 8) == 256.0

de mathématiques importer cos, sin
affirmer absolu(cos(0) - 1.0) < 0.000001
affirmer absolu(sin(0)) < 0.000001

importer aleatoire
aleatoire.graine(42)
r1 = aleatoire.entier(1, 6)
r2 = aleatoire.entier(1, 6)
affirmer 1 <= r1 <= 6 et 1 <= r2 <= 6
affirmer 0.0 <= aleatoire.aleatoire() < 1.0
affirmer aleatoire.choisir([7, 7, 7]) == 7
melange = [1, 2, 3, 4, 5]
aleatoire.melanger(melange)
affirmer trier(melange) == [1, 2, 3, 4, 5]

importer temps
t0 = temps.temps()
affirmer t0 > 1_700_000_000

importer systeme
affirmer type(systeme.arguments).__name__ == "liste"

# --- Formats, types, divers ---
affirmer type(1).__name__ == "entier"
affirmer type("x").__name__ == "chaîne"
affirmer type([]).__name__ == "liste"
affirmer type(1.5).__name__ == "décimal"
affirmer arrondir(3.14159, 2) == 3.14
affirmer arrondir(2.5) == 2
affirmer arrondir(3.5) == 4
affirmer absolu(-7) == 7
affirmer arrondir(longueur([1, 2]), 1) == 2.0

# --- Générateurs, blocs avec, coroutines, eval/exec, format ---
déf pairs_gen(n):
    pour i dans intervalle(n):
        rendement i * 2
affirmer liste(pairs_gen(4)) == [0, 2, 4, 6]

classe GestionnaireTest:
    déf __enter__(soi):
        retourner 7
    déf __exit__(soi, t, v, tb):
        retourner Faux
avec GestionnaireTest() comme valeur_avec:
    affirmer valeur_avec == 7

asynchrone déf double_async(x):
    retourner x * 2
asynchrone déf principal_test():
    retourner attendre double_async(21)
res_async = attendre principal_test()
affirmer res_async == 42

affirmer eval("6 * 7") == 42
exec("valeur_exec = 5")
affirmer valeur_exec == 5
affirmer "{} {}".format("bonjour", 3) == "bonjour 3"
affirmer "{0}-{1}".formater("a", "b") == "a-b"

afficher("Tous les tests du langage sont passés ✅")
