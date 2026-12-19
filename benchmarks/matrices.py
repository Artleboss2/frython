n = 260
a = [[(i * 31 + j * 17) % 97 for j in range(n)] for i in range(n)]
b = [[(i * 13 + j * 29) % 89 for j in range(n)] for i in range(n)]
c = [[0 for j in range(n)] for i in range(n)]
for i in range(n):
    for k in range(n):
        aik = a[i][k]
        if aik != 0:
            bi = b[k]
            ci = c[i]
            for j in range(n):
                ci[j] = ci[j] + aik * bi[j]
print(c[0][0], c[n - 1][n - 1])
