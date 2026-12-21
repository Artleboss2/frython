# structures_demo.fy — Pile, file et liste chaînée avec le paquet structures

importer structures

afficher("=== Pile (LIFO) : vérification de parenthèses ===")
déf parentheses_valides(expression):
    pile = structures.Pile()
    pour c dans expression:
        si c == "(" ou c == "[" ou c == "{":
            pile.empiler(c)
        sinonsi c == ")" ou c == "]" ou c == "}":
            si pile.est_vide():
                retourner Faux
            ouvrant = pile.depiler()
            si c == ")" et ouvrant != "(":
                retourner Faux
            si c == "]" et ouvrant != "[":
                retourner Faux
            si c == "}" et ouvrant != "{":
                retourner Faux
    retourner pile.est_vide()

pour expression dans ["(a + b) * [c - d]", "((a + b)", "{[a + b]}", "(a + b))"]:
    afficher(f"  {expression!r:20} → {parentheses_valides(expression)}")

afficher("\n=== File (FIFO) : simulation de guichet ===")
file = structures.File()
pour client dans ["Alice", "Bob", "Chloé", "David"]:
    file.enfiler(client)
afficher("File d'attente :", file.vers_liste())
tantque non file.est_vide():
    client = file.defiler()
    afficher(f"  Service de {client} — restants : {file.taille()}")

afficher("\n=== Liste chaînée ===")
liste_ch = structures.ListeChainee()
pour valeur dans [10, 20, 30]:
    liste_ch.ajouter_fin(valeur)
liste_ch.ajouter(5)
afficher("Liste :", liste_ch.vers_liste())
afficher("Longueur :", liste_ch.longueur())
afficher("Contient 20 ?", liste_ch.contient(20))
liste_ch.inverser()
afficher("Inversée :", liste_ch.vers_liste())
liste_ch.retirer(20)
afficher("Après retrait de 20 :", liste_ch.vers_liste())
afficher("Affichage :", chaine(liste_ch))
