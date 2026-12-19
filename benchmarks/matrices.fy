# Benchmark : multiplication de matrices (listes imbriquées)
n = 260
a = [[(i * 31 + j * 17) % 97 pour j dans intervalle(n)] pour i dans intervalle(n)]
b = [[(i * 13 + j * 29) % 89 pour j dans intervalle(n)] pour i dans intervalle(n)]
c = [[0 pour j dans intervalle(n)] pour i dans intervalle(n)]
pour i dans intervalle(n):
    pour k dans intervalle(n):
        aik = a[i][k]
        si aik != 0:
            bi = b[k]
            ci = c[i]
            pour j dans intervalle(n):
                ci[j] = ci[j] + aik * bi[j]
afficher(c[0][0], c[n - 1][n - 1])
