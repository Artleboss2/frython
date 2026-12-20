# Tests du mode rapide (sans classes, lambdas, fermetures ni global/nonlocal)
# Le résolveur transforme alors les variables en emplacements numérotés.

déf addition(a, b):
    retourner a + b

déf factorielle(n):
    si n <= 1:
        retourner 1
    retourner n * factorielle(n - 1)

déf somme_intervalle(n):
    total = 0
    pour i dans intervalle(n):
        total = total + i * i
    retourner total

déf avec_defaut(a, b=10, *reste, **options):
    s = a + b
    pour x dans reste:
        s = s + x
    si "bonus" dans options:
        s = s + options["bonus"]
    retourner s

déf boucle_while(n):
    i = 0
    acc = 0
    tantque i < n:
        si i % 3 == 0:
            i = i + 1
            continuer
        acc = acc + i
        i = i + 1
    retourner acc

# Arithmétique entière (y compris division entière et modulo négatifs)
affirmer(addition(2, 3) == 5)
affirmer(7 // 2 == 3)
affirmer(-7 // 2 == -4)
affirmer(7 % 3 == 1)
affirmer(-7 % 3 == 2)
affirmer(2 ** 10 == 1024)
affirmer(5 ^ 3 == 6)
affirmer((1 + 2) * 3 == 9)
affirmer(-3 + 5 * 2 == 7)
affirmer(-(-3) == 3)
affirmer(1 < 2)
affirmer(2 <= 2)
affirmer(3 > 2)
affirmer((2 >= 3) == Faux)

# Fonctions
affirmer(factorielle(0) == 1)
affirmer(factorielle(5) == 120)
affirmer(factorielle(10) == 3628800)
affirmer(somme_intervalle(10) == 285)
affirmer(avec_defaut(1) == 11)
affirmer(avec_defaut(1, 2) == 3)
affirmer(avec_defaut(1, 2, 3, 4) == 10)
affirmer(avec_defaut(1, bonus=5) == 16)
affirmer(avec_defaut(1, 2, 3, bonus=4) == 10)
affirmer(boucle_while(10) == 27)

# Booléens, conditions, chaînes
affirmer((Vrai et Faux) == Faux)
affirmer((Vrai ou Faux) == Vrai)
affirmer(non Faux)
affirmer("a" + "b" == "ab")
affirmer("ab" * 3 == "ababab")
affirmer(longueur("bonjour") == 7)
affirmer("é" dans "café")
affirmer("z" non dans "café")

# Listes, tuples, dictionnaires, ensembles, compréhensions
l = [3, 1, 2]
l.append(4)
affirmer(l == [3, 1, 2, 4])
affirmer(l[1] == 1)
affirmer(l[-1] == 4)
affirmer(l[1:3] == [1, 2])
l.trier()
affirmer(l == [1, 2, 3, 4])
t = (1, 2, 3)
affirmer(t[0] + t[2] == 4)
affirmer(longueur(t) == 3)
d = {"a": 1, "b": 2}
d["c"] = 3
affirmer(d["a"] + d["c"] == 4)
affirmer(longueur(d) == 3)
e = {1, 2, 2, 3}
affirmer(longueur(e) == 3)
affirmer(2 dans e)
carres = [x * x pour x dans intervalle(5)]
affirmer(carres == [0, 1, 4, 9, 16])

# Listes booléennes compactes
bools = [Vrai] * 130
affirmer(longueur(bools) == 130)
affirmer(bools[0] et bools[129])
bools[5] = Faux
bools[-1] = Faux
affirmer(bools[5] == Faux et bools[129] == Faux)
copie = bools.copier()
copie[6] = Faux
affirmer(bools[6] == Vrai et copie[6] == Faux)
affirmer(bools[4:8] == [Vrai, Faux, Vrai, Vrai])
bools.ajouter(Faux)
bools.inserer(0, Faux)
affirmer(longueur(bools) == 132)
affirmer(bools.extraire() == Faux)
bools.retirer(Faux)
affirmer(longueur(bools) == 130)
mixte = [Vrai] * 4
mixte[2] = 7
affirmer(mixte == [Vrai, Vrai, 7, Vrai])
affirmer(mixte.compter(Vrai) == 3)
affirmer(Vrai dans mixte)
affirmer([Vrai, Faux] * 3 == [Vrai, Faux, Vrai, Faux, Vrai, Faux])
affirmer(longueur([Faux] * 0) == 0)
affirmer(chaine([Vrai, Faux]) == "[Vrai, Faux]")
pairs = [x pour x dans intervalle(10) si x % 2 == 0]
affirmer(pairs == [0, 2, 4, 6, 8])
affirmer(somme([x * 2 pour x dans intervalle(4)]) == 12)
affirmer(longueur([x pour x dans intervalle(5) pour y dans intervalle(3)]) == 15)

# Tri
nombres = [5, 3, 9, 1, 7]
nombres.trier()
affirmer(nombres == [1, 3, 5, 7, 9])
nombres.trier(inverse=Vrai)
affirmer(nombres == [9, 7, 5, 3, 1])
mots = ["poire", "abricot", "figue"]
mots.trier()
affirmer(mots == ["abricot", "figue", "poire"])
affirmer(trier([3, 1, 2]) == [1, 2, 3])

# Chaînes formatées
nom = "Frython"
version = 2
affirmer(f"{nom} {version}" == "Frython 2")
affirmer(f"{3.14159:.2f}" == "3.14")

# Exceptions sans « comme »
attrape = Faux
essayer:
    x = 1 // 0
sauf ErreurDivisionZero:
    attrape = Vrai
affirmer(attrape)

# Assertions
affirmer(Vrai)
affirmer(non Faux)
afficher("Tous les tests du mode rapide sont passés ✅")
