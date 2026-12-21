# labyrinthe_bfs.fy — Plus court chemin dans un labyrinthe avec un parcours en largeur

LABYRINTHE = [
    "#########",
    "#S..#...#",
    "#.#.#.#.#",
    "#.#...#.#",
    "#.###.#.#",
    "#...#..E#",
    "#########",
]

DIRECTIONS = [(1, 0), (-1, 0), (0, 1), (0, -1)]


def trouver_case(grille, cible):
    pour y dans intervalle(longueur(grille)):
        pour x dans intervalle(longueur(grille[y])):
            si grille[y][x] == cible:
                retourner (x, y)
    retourner (-1, -1)


def bfs(grille, depart, arrivee):
    file = [depart]
    parents = {depart: Rien}
    tete = 0
    tantque tete < longueur(file):
        courant = file[tete]
        tete += 1
        si courant == arrivee:
            casser
        cx, cy = courant
        pour direction dans DIRECTIONS:
            nx = cx + direction[0]
            ny = cy + direction[1]
            si ny < 0 ou ny >= longueur(grille) ou nx < 0 ou nx >= longueur(grille[0]):
                continuer
            si grille[ny][nx] == "#":
                continuer
            voisin = (nx, ny)
            si voisin non dans parents:
                parents[voisin] = courant
                file.ajouter(voisin)
    si arrivee non dans parents:
        retourner []
    chemin = []
    courant = arrivee
    tantque courant != Rien:
        chemin.ajouter(courant)
        courant = parents[courant]
    chemin.inverser()
    retourner chemin


depart = trouver_case(LABYRINTHE, "S")
arrivee = trouver_case(LABYRINTHE, "E")
chemin = bfs(LABYRINTHE, depart, arrivee)

afficher("=== Labyrinthe ===")
pour ligne dans LABYRINTHE:
    afficher("  " + ligne)

afficher(f"\nDépart : {depart} | Arrivée : {arrivee}")
afficher("Longueur du plus court chemin :", longueur(chemin), "cases")

afficher("\n=== Chemin solution ===")
solution = [liste(ligne) pour ligne dans LABYRINTHE]
pour case dans chemin:
    x, y = case
    si solution[y][x] == ".":
        solution[y][x] = "*"
pour ligne dans solution:
    afficher("  " + "".joindre(ligne))

afficher("\nÉtapes (x, y) :")
afficher(" ", chemin)
