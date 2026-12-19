# Benchmark : compréhension de liste et tri
carres = [x * x pour x dans intervalle(2000000) si x % 3 == 0]
afficher(longueur(carres))
nombres = [((i * 7919) % 1000003) pour i dans intervalle(200000)]
nombres.trier()
afficher(nombres[0], nombres[-1])
