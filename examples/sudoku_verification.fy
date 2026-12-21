# sudoku_verification.fy — Vérifier une grille de Sudoku 9×9 complète

importer algorithmes

GRILLE = [
    [5, 3, 4, 6, 7, 8, 9, 1, 2],
    [6, 7, 2, 1, 9, 5, 3, 4, 8],
    [1, 9, 8, 3, 4, 2, 5, 6, 7],
    [8, 5, 9, 7, 6, 1, 4, 2, 3],
    [4, 2, 6, 8, 5, 3, 7, 9, 1],
    [7, 1, 3, 9, 2, 4, 8, 5, 6],
    [9, 6, 1, 5, 3, 7, 2, 8, 4],
    [2, 8, 7, 4, 1, 9, 6, 3, 5],
    [3, 4, 5, 2, 8, 6, 1, 7, 9],
]

ATTENDU = [1, 2, 3, 4, 5, 6, 7, 8, 9]


déf valider_lignes(grille):
    pour ligne dans grille:
        si trier(ligne) != ATTENDU:
            retourner Faux
    retourner Vrai


déf valider_colonnes(grille):
    pour col dans intervalle(9):
        colonne = [grille[ligne][col] pour ligne dans intervalle(9)]
        si trier(colonne) != ATTENDU:
            retourner Faux
    retourner Vrai


déf valider_blocs(grille):
    pour bloc_ligne dans intervalle(3):
        pour bloc_colonne dans intervalle(3):
            bloc = []
            pour ligne dans intervalle(bloc_ligne * 3, bloc_ligne * 3 + 3):
                pour col dans intervalle(bloc_colonne * 3, bloc_colonne * 3 + 3):
                    bloc.ajouter(grille[ligne][col])
            si trier(bloc) != ATTENDU:
                retourner Faux
    retourner Vrai


déf afficher_grille(grille):
    pour i dans intervalle(9):
        si i % 3 == 0 et i > 0:
            afficher("  ------+-------+------")
        cellules = []
        pour j dans intervalle(9):
            cellules.ajouter(chaine(grille[i][j]))
        afficher("  " + " ".joindre(cellules[:3]) + " | " + " ".joindre(cellules[3:6]) + " | " + " ".joindre(cellules[6:]))


afficher("=== Grille ===")
afficher_grille(GRILLE)

afficher("\n=== Validation ===")
lignes_ok = valider_lignes(GRILLE)
colonnes_ok = valider_colonnes(GRILLE)
blocs_ok = valider_blocs(GRILLE)
afficher("Lignes valides :", lignes_ok)
afficher("Colonnes valides :", colonnes_ok)
afficher("Blocs 3×3 valides :", blocs_ok)
afficher("Grille complète valide :", lignes_ok et colonnes_ok et blocs_ok)

afficher("\n=== Grille erronée ===")
invalide = [ligne.copier() pour ligne dans GRILLE]
invalide[0][0] = 5
afficher("Lignes valides :", valider_lignes(invalide))
afficher("Grille valide :", valider_lignes(invalide) et valider_colonnes(invalide) et valider_blocs(invalide))

afficher("\n=== Nombres premiers de la première ligne ===")
afficher([n pour n in GRILLE[0] si algorithmes.est_premier(n)])
