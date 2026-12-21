# morpion_demo.fy — Simulation de partie de morpion (tic-tac-toe)

LIGNES_GAGNANTES = [
    [0, 1, 2], [3, 4, 5], [6, 7, 8],
    [0, 3, 6], [1, 4, 7], [2, 5, 8],
    [0, 4, 8], [2, 4, 6],
]


déf afficher_plateau(plateau):
    afficher("  " + plateau[0] + " | " + plateau[1] + " | " + plateau[2])
    afficher("  ---------")
    afficher("  " + plateau[3] + " | " + plateau[4] + " | " + plateau[5])
    afficher("  ---------")
    afficher("  " + plateau[6] + " | " + plateau[7] + " | " + plateau[8])


déf gagnant(plateau):
    pour ligne dans LIGNES_GAGNANTES:
        a = plateau[ligne[0]]
        si a != " " et a == plateau[ligne[1]] et a == plateau[ligne[2]]:
            retourner a
    retourner ""


déf plateau_plein(plateau):
    retourner non (" " dans plateau)


déf jouer(plateau, cases):
    tour = "X"
    numero = 1
    pour case dans cases:
        si plateau[case] != " ":
            afficher(f"Coup {numero} ignoré : case {case} déjà occupée.")
            continuer
        plateau[case] = tour
        afficher(f"\nCoup {numero} — {tour} joue en case {case}")
        afficher_plateau(plateau)
        vainqueur = gagnant(plateau)
        si vainqueur != "":
            afficher(f"\n🎉 {vainqueur} remporte la partie !")
            retourner vainqueur
        si plateau_plein(plateau):
            afficher("\nMatch nul !")
            retourner "nul"
        tour = "O" si tour == "X" else "X"
        numero += 1
    afficher("\nPartie interrompue avant la fin.")
    retourner ""


afficher("=== Partie 1 : victoire de X ===")
plateau = [" "] * 9
jouer(plateau, [0, 3, 1, 4, 2])

afficher("\n=== Partie 2 : match nul ===")
plateau = [" "] * 9
jouer(plateau, [0, 1, 2, 4, 3, 5, 7, 6, 8])

afficher("\n=== Partie 3 : victoire de O ===")
plateau = [" "] * 9
jouer(plateau, [0, 3, 1, 4, 8, 5])
