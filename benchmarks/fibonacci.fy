# Benchmark : Fibonacci récursif
déf fib(n):
    si n < 2:
        retourner n
    retourner fib(n - 1) + fib(n - 2)

afficher(fib(35))
