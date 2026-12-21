# fractions_demo.fy — Arithmétique exacte avec le paquet fractions

importer fractions

afficher("=== Simplification ===")
pour couple dans [(6, 8), (10, 5), (3, -6), (7, 3)]:
    simple = fractions.simplifier(couple[0], couple[1])
    afficher(f"  {couple[0]}/{couple[1]} = {fractions.vers_chaine(simple)}")

afficher("\n=== Opérations ===")
a = (1, 2)
b = (1, 3)
afficher(f"  {fractions.vers_chaine(a)} + {fractions.vers_chaine(b)} = {fractions.vers_chaine(fractions.additionner(a, b))}")
afficher(f"  {fractions.vers_chaine(a)} - {fractions.vers_chaine(b)} = {fractions.vers_chaine(fractions.soustraire(a, b))}")
afficher(f"  {fractions.vers_chaine(a)} × {fractions.vers_chaine(b)} = {fractions.vers_chaine(fractions.multiplier(a, b))}")
afficher(f"  {fractions.vers_chaine(a)} ÷ {fractions.vers_chaine(b)} = {fractions.vers_chaine(fractions.diviser(a, b))}")
afficher(f"  opposé de {fractions.vers_chaine(a)} = {fractions.vers_chaine(fractions.opposer(a))}")
afficher(f"  inverse de {fractions.vers_chaine(a)} = {fractions.vers_chaine(fractions.inverser(a))}")

afficher("\n=== Comparaisons ===")
paires = [((1, 2), (2, 3)), ((3, 4), (6, 8)), ((5, 3), (4, 3))]
pour paire dans paires:
    x, y = paire
    afficher(f"  {fractions.vers_chaine(x)} vs {fractions.vers_chaine(y)} → comparaison {fractions.comparer(x, y)}, égales={fractions.est_egale(x, y)}")

afficher("\n=== Valeurs décimales ===")
pour f dans [(1, 2), (1, 4), (2, 5), (22, 7)]:
    afficher(f"  {fractions.vers_chaine(f)} ≈ {fractions.vers_decimal(f):.4f}")

afficher("\n=== Somme harmonique ===")
somme_h = (0, 1)
pour k dans intervalle(1, 6):
    somme_h = fractions.additionner(somme_h, (1, k))
afficher("  1 + 1/2 + 1/3 + 1/4 + 1/5 =", fractions.vers_chaine(somme_h))
