# jeu_de_la_vie.fy — Automate cellulaire de Conway sur une grille 10×10

LARGEUR = 10
HAUTEUR = 10

déf creer_grille():
    retourner [[0 pour _ dans intervalle(LARGEUR)] pour _ dans intervalle(HAUTEUR)]

déf afficher_grille(grille, generation):
    afficher(f"\nGénération {generation} — population {population(grille)}")
    pour ligne dans grille:
        afficher("  " + "".joindre(["█" si cellule == 1 sinon "·" pour cellule dans ligne]))

def population(grille):
    total = 0
    pour ligne dans grille:
        pour cellule dans ligne:
            total += cellule
    retourner total


def voisins(grille, x, y):
    total = 0
    pour dy dans [-1, 0, 1]:
        pour dx dans [-1, 0, 1]:
            si dx == 0 et dy == 0:
                continuer
            nx = x + dx
            ny = y + dy
            si nx >= 0 et nx < LARGEUR et ny >= 0 et ny < HAUTEUR:
                total += grille[ny][nx]
    retourner total


def etape(grille):
    suivante = creer_grille()
    pour y dans intervalle(HAUTEUR):
        pour x dans intervalle(LARGEUR):
            n = voisins(grille, x, y)
            si grille[y][x] == 1:
                si n == 2 ou n == 3:
                    suivante[y][x] = 1
            sinon:
                si n == 3:
                    suivante[y][x] = 1
    retourner suivante


grille = creer_grille()
# Planeur (glider)
grille[1][2] = 1
grille[2][3] = 1
grille[3][1] = 1
grille[3][2] = 1
grille[3][3] = 1

afficher("=== Jeu de la vie — planeur ===")
afficher_grille(grille, 0)
pour generation dans intervalle(1, 9):
    grille = etape(grille)
    si generation % 4 == 0:
        afficher_grille(grille, generation)

afficher("\nPopulation finale :", population(grille))
