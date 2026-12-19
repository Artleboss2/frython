carres = [x * x for x in range(36000000) if x % 3 == 0]
print(len(carres))
nombres = [((i * 7919) % 1000003) for i in range(1200000)]
nombres.sort()
print(nombres[0], nombres[-1])
