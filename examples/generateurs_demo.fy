# generateurs_demo.fy — Générateurs paresseux avec rendement (yield)

afficher("=== Générateur de carrés ===")
déf carres(n):
    pour i dans intervalle(n):
        rendement i * i

afficher("Liste :", liste(carres(8)))
afficher("Somme des carrés 0..9 :", somme(carres(10)))

afficher("\n=== Générateur infini borné à la consommation ===")
déf naturels(depart=0):
    n = depart
    tantque Vrai:
        rendement n
        n += 1

premiers = []
pour valeur dans naturels(10):
    premiers.ajouter(valeur)
    si longueur(premiers) == 5:
        casser
afficher("Cinq entiers à partir de 10 :", premiers)

afficher("\n=== Suite de Fibonacci paresseuse ===")
déf fibonacci_infini():
    a, b = 0, 1
    tantque Vrai:
        rendement a
        a, b = b, a + b

fibs = []
pour f dans fibonacci_infini():
    si f > 100:
        casser
    fibs.ajouter(f)
afficher("Fibonacci ≤ 100 :", fibs)

afficher("\n=== Filtrage paresseux ===")
déf pairs_jusqua(n):
    pour x dans intervalle(n):
        si x % 2 == 0:
            rendement x

affichage = [x * 10 pour x dans pairs_jusqua(12)]
afficher("Pairs × 10 :", affichage)
