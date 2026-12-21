# dates_demo.fy — Calendrier, formatage et calculs avec le paquet dates

importer dates

afficher("=== Validation et calendrier ===")
pour date in [(2026, 12, 21), (2024, 2, 29), (2025, 2, 29), (2026, 4, 31)]:
    a, m, j = date
    afficher(f"  {a}-{m:02d}-{j:02d} valide ? {dates.valider_date(a, m, j)}")

afficher("2024 bissextile ?", dates.est_bissextile(2024))
afficher("1900 bissextile ?", dates.est_bissextile(1900))
afficher("2000 bissextile ?", dates.est_bissextile(2000))
afficher("Février 2024 :", dates.jours_dans_mois(2024, 2), "jours")
afficher("Février 2025 :", dates.jours_dans_mois(2025, 2), "jours")

afficher("\n=== Formatage ===")
afficher("Français :", dates.formater_date(2026, 12, 21))
afficher("Court    :", dates.formater_date(2026, 12, 21, Vrai))
afficher("ISO      :", dates.formater_iso(2026, 12, 21))
date_lue = dates.analyser_iso("2024-02-29")
afficher("Analysée :", date_lue)

afficher("\n=== Jour de la semaine ===")
pour date in [(2026, 12, 21), (2026, 12, 20), (2026, 7, 14), (2024, 2, 29)]:
    a, m, j = date
    afficher(f"  {dates.formater_date(a, m, j)} → {dates.nom_jour(a, m, j)}{' (week-end)' si dates.est_weekend(a, m, j) sinon ''}")

afficher("\n=== Arithmétique de dates ===")
afficher("2026-12-31 + 1 jour :", dates.ajouter_jours(2026, 12, 31, 1))
afficher("2024-03-01 - 1 jour :", dates.ajouter_jours(2024, 3, 1, -1))
afficher("2026-12-21 - 30 jours :", dates.ajouter_jours(2026, 12, 21, -30))
afficher("Jours entre 2026-01-01 et 2026-12-21 :", dates.difference_jours((2026, 1, 1), (2026, 12, 21)))
afficher("Jour de l'année (21 déc. 2026) :", dates.jour_de_l_annee(2026, 12, 21))
afficher("Âge au 2026-12-21 pour né le 2000-12-22 :", dates.age(2000, 12, 22, 2026, 12, 21), "ans")
