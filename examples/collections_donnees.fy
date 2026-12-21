# collections_donnees.fy — Listes, dictionnaires, ensembles, tuples et compréhensions

afficher("=== Listes ===")
fruits = ["pomme", "banane", "cerise"]
fruits.ajouter("datte")
fruits.inserer(1, "bleuet")
afficher("Liste :", fruits)
afficher("Longueur :", longueur(fruits))
afficher("Tranche 1:4 :", fruits[1:4])
afficher("Inversée :", fruits[::-1])
fruits.trier()
afficher("Triée :", fruits)
afficher("Indice de 'cerise' :", fruits.indice("cerise"))
fruits.retirer("banane")
afficher("Après retrait :", fruits)

afficher("\n=== Dictionnaire ===")
notes = {"Alice": 15, "Bob": 12, "Chloé": 17}
notes["David"] = 9
afficher("Notes :", notes)
afficher("Alice :", notes["Alice"])
afficher("Moyenne inconnue :", notes.obtenir("Inconnu", 0))
afficher("Clés :", liste(notes.cles()))
afficher("Valeurs :", liste(notes.valeurs()))
afficher("Éléments :", liste(notes.elements()))
notes.mettre_a_jour({"Bob": 14})
afficher("Bob mis à jour :", notes["Bob"])
afficher("David retiré :", notes.extraire("David"))
afficher("Après :", notes)

afficher("\n=== Ensembles ===")
a = {1, 2, 3, 4}
b = {3, 4, 5, 6}
afficher("a =", a, " b =", b)
afficher("Union :", trier(a.union(b)))
afficher("Intersection :", trier(a.intersection(b)))
afficher("Différence :", trier(a.difference(b)))
afficher("3 dans a :", 3 dans a)
afficher("Doublons supprimés :", trier({1, 2, 2, 3, 3, 3}))

afficher("\n=== Tuples et déballage ===")
point = (3, 7)
x, y = point
afficher(f"x={x}, y={y}")
déf min_max(valeurs):
    retourner minimum(valeurs), maximum(valeurs)
petit, grand = min_max([4, 8, 15, 16, 23, 42])
afficher("min =", petit, "max =", grand)

afficher("\n=== Compréhensions ===")
afficher("Carrés pairs :", [n * n pour n dans intervalle(1, 11) si n % 2 == 0])
afficher("Table x→2x :", {x: 2 * x pour x dans intervalle(1, 6)})
afficher("Modulo 5 :", trier({x % 5 pour x dans intervalle(20)}))
grille = [(x, y) pour x dans intervalle(3) pour y dans intervalle(2)]
afficher("Grille :", grille)

afficher("\n=== Tri avec clé ===")
mots = ["kiwi", "fraise", "banane", "cerise"]
afficher("Par longueur :", trier(mots, key=lambda m: longueur(m)))
afficher("Longueur puis alphabétique :", trier(mots, key=lambda m: (longueur(m), m)))
