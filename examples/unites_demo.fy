# unites_demo.fy — Conversions d'unités avec le paquet unites

importer unites

afficher("=== Températures ===")
pour c dans [-40, 0, 20, 37, 100]:
    f = unites.celsius_vers_fahrenheit(c)
    k = unites.celsius_vers_kelvin(c)
    afficher(f"  {c:>5} °C = {f:>7.2f} °F = {k:>7.2f} K")
afficher("101,3 °F en °C :", f"{unites.fahrenheit_vers_celsius(101.3):.2f}")
afficher("491,67 °F en K :", f"{unites.fahrenheit_vers_kelvin(491.67):.2f}")

afficher("\n=== Longueurs ===")
afficher(f"10 km = {unites.km_vers_miles(10):.3f} miles")
afficher(f"10 miles = {unites.miles_vers_km(10):.3f} km")
afficher(f"1,80 m = {unites.metres_vers_pieds(1.80):.2f} pieds")
afficher(f"12 pouces = {unites.pouces_vers_centimetres(12):.2f} cm")
afficher(f"30 cm = {unites.centimetres_vers_pouces(30):.2f} pouces")
afficher(f"100 pieds = {unites.pieds_vers_metres(100):.2f} m")

afficher("\n=== Masses et volumes ===")
afficher(f"70 kg = {unites.kg_vers_livres(70):.2f} lb")
afficher(f"150 lb = {unites.livres_vers_kg(150):.2f} kg")
afficher(f"2 L = {unites.litres_vers_gallons_us(2):.3f} gallons US")
afficher(f"1 gallon US = {unites.gallons_us_vers_litres(1):.3f} L")

afficher("\n=== Vitesses ===")
afficher(f"36 km/h = {unites.kmh_vers_ms(36):.2f} m/s")
afficher(f"72 km/h = {unites.kmh_vers_mph(72):.2f} mph")
afficher(f"60 mph = {unites.mph_vers_kmh(60):.2f} km/h")
afficher(f"10 nœuds = {unites.noeuds_vers_kmh(10):.2f} km/h")
afficher(f"90 km/h = {unites.kmh_vers_noeuds(90):.2f} nœuds")
