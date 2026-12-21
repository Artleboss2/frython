# variables_types.fy — Types, conversions et opérateurs en Frython

afficher("=== Types de base ===")
entier_ex = 42
decimal_ex = 3.14
texte_ex = "Frython"
booleen_ex = Vrai
liste_ex = [1, 2, 3]

afficher(f"entier   : {entier_ex} ({type(entier_ex).__name__})")
afficher(f"décimal  : {decimal_ex} ({type(decimal_ex).__name__})")
afficher(f"chaîne   : {texte_ex} ({type(texte_ex).__name__})")
afficher(f"booléen  : {booleen_ex} ({type(booleen_ex).__name__})")
afficher(f"liste    : {liste_ex} ({type(liste_ex).__name__})")

afficher("\n=== Conversions ===")
afficher("entier(3.99)      =", entier(3.99))
afficher("decimal(7)        =", decimal(7))
afficher("entier('123')     =", entier("123"))
afficher("chaine(2026)      =", chaine(2026))
afficher("booleen(0)        =", booleen(0))
afficher("booleen('texte')  =", booleen("texte"))

afficher("\n=== Opérateurs arithmétiques ===")
afficher("17 + 5  =", 17 + 5)
afficher("17 - 5  =", 17 - 5)
afficher("17 * 5  =", 17 * 5)
afficher("17 / 5  =", 17 / 5)
afficher("17 // 5 =", 17 // 5)
afficher("17 % 5  =", 17 % 5)
afficher("2 ** 10 =", 2 ** 10)

afficher("\n=== Comparaisons et logique ===")
afficher("3 < 5 :", 3 < 5)
afficher("5 <= 5 :", 5 <= 5)
afficher("'a' dans 'chat' :", "a" dans "chat")
afficher("'z' non dans 'chat' :", "z" non dans "chat")
afficher("Vrai et non Faux :", Vrai et non Faux)
afficher("Faux ou Vrai :", Faux ou Vrai)
afficher("Ternaire :", "pair" si 10 % 2 == 0 sinon "impair")

afficher("\n=== Chaînes formatées ===")
prix = 19.5
quantite = 3
afficher(f"{quantite} articles à {prix:.2f} $ = {prix * quantite:.2f} $")
afficher(f"{'Frython':>10}|{'ok':<6}|")
