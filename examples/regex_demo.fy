# regex_demo.fy — Expressions régulières avec le module natif regex

importer regex

afficher("=== Recherche et correspondance ===")
afficher("Nombre dans 'âge: 42 ans' :", regex.chercher(r"\d+", "âge: 42 ans"))
afficher("Correspond à ^[a-z]+$ :", regex.correspond(r"^[a-z]+$", "bonjour"))
afficher("Correspond à ^[a-z]+$ :", regex.correspond(r"^[a-z]+$", "bonjour123"))

afficher("\n=== Trouver tous les nombres ===")
afficher(regex.trouver_tous(r"\d+", "1, 22, 333 et 4444"))

afficher("\n=== Mots accentués ===")
texte = "Le café crème est déjà prêt."
afficher("Mots :", regex.trouver_tous(r"\b\w+\b", texte))
afficher("Point sur 'é' :", regex.chercher(r".", "é"))

afficher("\n=== Remplacement avec groupes ===")
afficher(regex.remplacer(r"(\w+)@(\w+)", "alice@test", "$2/$1"))
afficher(regex.remplacer(r"(\d{2})/(\d{2})/(\d{4})", "21/12/2026", "$3-$2-$1"))

afficher("\n=== Découpage ===")
afficher(regex.diviser(r",\s*", "a, b,c,  d"))

afficher("\n=== Objet regex compilé ===")
motif = regex.compiler(r"(\d+)-(\d+)")
afficher("Motif :", motif.motif, "| groupes :", motif.groupes)
afficher("Chercher dans 'bloc 12-34 fin' :", motif.chercher("bloc 12-34 fin"))

afficher("\n=== Validation simple ===")
pour valeur dans ["2026-12-21", "21/12/2026", "2026-1-1"]:
    afficher(f"  {valeur:<12} date ISO ? {regex.correspond(r'^\d{4}-\d{2}-\d{2}$', valeur)}")
