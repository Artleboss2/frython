# metaprogrammation_demo.fy — eval, exec et formatage de chaînes

afficher("=== eval : évaluer une expression ===")
afficher("6 * 7 =", eval("6 * 7"))
afficher("2 ** 10 =", eval("2 ** 10"))
expression = "(3 + 5) * (12 - 4) / 2"
afficher(expression, "=", eval(expression))
afficher("Longueur de 'Frython' :", eval("longueur('Frython')"))

afficher("\n=== exec : exécuter des instructions ===")
exec("valeur_exec = 21 * 2")
afficher("valeur_exec =", valeur_exec)
exec("table = [x * x pour x dans intervalle(6)]")
afficher("table =", table)

afficher("\n=== format et formater ===")
afficher("{} {} {}".format("Frython", "version", "2.3.0"))
afficher("{0}-{1}-{0}".formater("a", "b"))
afficher("{nom} a {age} ans".format(nom="Alice", age=30))
afficher("{:.3f}".format(3.141592653589793))

afficher("\n=== F-strings avancées ===")
x = 255
afficher(f"décimal={x:d} hexadécimal={x:x} binaire={x:b}")
afficher(f"aligné droite : |{42:>8}|")
afficher(f"aligné gauche : |{'ok':<8}|")
afficher(f"zéro-paddé : {7:03d}")
afficher(f"pi ≈ {3.141592653589793:.4f}")

afficher("\n=== Construire du code dynamiquement ===")
noms = ["alpha", "beta", "gamma"]
pour nom dans noms:
    exec(f"variable_{nom} = '{nom.upper()}'")
afficher(variable_alpha, variable_beta, variable_gamma)
