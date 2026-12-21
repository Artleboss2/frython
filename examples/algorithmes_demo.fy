# algorithmes_demo.fy — Tris, recherches et arithmétique avec le paquet algorithmes

importer algorithmes

donnees = [42, 7, 19, 3, 88, 15, 7, 23, 1]
afficher("Données :", donnees)

afficher("\n=== Tris ===")
afficher("Insertion :", algorithmes.tri_insertion(donnees))
afficher("Bulles    :", algorithmes.tri_bulles(donnees))
afficher("Sélection :", algorithmes.tri_selection(donnees))
afficher("Fusion    :", algorithmes.tri_fusion(donnees))
afficher("Rapide    :", algorithmes.tri_rapide(donnees))
afficher("Données originales intactes :", donnees)

afficher("\n=== Recherches ===")
trie = algorithmes.tri_fusion(donnees)
afficher("Recherche linéaire de 19 :", algorithmes.recherche_lineaire(donnees, 19))
afficher("Recherche dichotomique de 23 :", algorithmes.recherche_dichotomique(trie, 23))
afficher("Recherche dichotomique de 99 :", algorithmes.recherche_dichotomique(trie, 99))
afficher("Occurrences de 7 :", algorithmes.compter_occurrences(donnees, 7))
afficher("Indice du maximum :", algorithmes.indice_maximum(donnees))

afficher("\n=== Sous-tableau de somme maximale ===")
temps = [-2, 1, -3, 4, -1, 2, 1, -5, 4]
afficher("Valeurs :", temps)
afficher("Somme maximale :", algorithmes.sous_tableau_maximum(temps))

afficher("\n=== Arithmétique ===")
afficher("PGCD(48, 18) =", algorithmes.pgcd(48, 18))
afficher("PPCM(12, 18) =", algorithmes.ppcm(12, 18))
afficher("Nombres premiers ≤ 50 :", algorithmes.crible_eratosthene(50))
afficher("360 =", algorithmes.decomposition_premiers(360))
afficher("Diviseurs de 28 :", algorithmes.diviseurs(28))
afficher("Fibonacci (10 termes) :", algorithmes.suite_fibonacci(10))
afficher("91 est premier ?", algorithmes.est_premier(91))
afficher("97 est premier ?", algorithmes.est_premier(97))
