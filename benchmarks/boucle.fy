# Benchmark : boucle avec calculs arithmétiques
total = 0
i = 0
tantque i < 10000000:
    total += (i * i) % 97
    i += 1
afficher(total)
