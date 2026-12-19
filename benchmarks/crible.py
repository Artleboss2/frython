n = 6000000
crible = [True] * (n + 1)
crible[0] = False
crible[1] = False
p = 2
while p * p <= n:
    if crible[p]:
        j = p * p
        while j <= n:
            crible[j] = False
            j += p
    p += 1
compte = 0
for v in crible:
    if v:
        compte += 1
print(compte)
