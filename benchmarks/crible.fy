# Benchmark : crible d'Ératosthène
n = 6000000
crible = [Vrai] * (n + 1)
crible[0] = Faux
crible[1] = Faux
p = 2
tantque p * p <= n:
    si crible[p]:
        j = p * p
        tantque j <= n:
            crible[j] = Faux
            j += p
    p += 1
compte = 0
pour v dans crible:
    si v:
        compte += 1
afficher(compte)
