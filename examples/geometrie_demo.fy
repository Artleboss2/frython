# geometrie_demo.fy — Géométrie plane, solides et angles avec le paquet geometrie

importer geometrie

afficher("=== Géométrie plane ===")
afficher(f"Rectangle 3×4 : aire={geometrie.aire_rectangle(3, 4)}, périmètre={geometrie.perimetre_rectangle(3, 4)}")
afficher(f"Triangle base 6 hauteur 4 : aire={geometrie.aire_triangle(6, 4)}")
afficher(f"Cercle rayon 3 : aire={geometrie.aire_cercle(3):.2f}, circonférence={geometrie.perimetre_cercle(3):.2f}")
afficher(f"Trapèze (8, 4, 3) : aire={geometrie.aire_trapeze(8, 4, 3)}")
afficher(f"Distance (0,0)→(3,4) : {geometrie.distance(0, 0, 3, 4)}")
afficher(f"Hypoténuse 6 et 8 : {geometrie.pythagore(6, 8)}")

afficher("\n=== Solides ===")
afficher(f"Cube côté 3 : volume={geometrie.volume_cube(3)}")
afficher(f"Sphère rayon 2 : volume={geometrie.volume_sphere(2):.2f}, aire={geometrie.aire_sphere(2):.2f}")
afficher(f"Cylindre r=2 h=5 : volume={geometrie.volume_cylindre(2, 5):.2f}")
afficher(f"Cône r=2 h=6 : volume={geometrie.volume_cone(2, 6):.2f}")
afficher(f"Aire totale cylindre r=2 h=5 : {geometrie.aire_totale_cylindre(2, 5):.2f}")

afficher("\n=== Angles ===")
afficher(f"180° = {geometrie.degres_vers_radians(180):.6f} rad")
afficher(f"π/2 rad = {geometrie.radians_vers_degres(3.141592653589793 / 2):.1f}°")
pour angle dans [25, 90, 135, 370]:
    afficher(f"{angle}° normalisé={geometrie.normaliser_angle(angle)}°, aigu={geometrie.est_angle_aigu(angle)}, obtus={geometrie.est_angle_obtus(angle)}")
afficher("Complémentaire de 30° :", geometrie.angle_complementaire(30), "degrés")
afficher("Supplémentaire de 30° :", geometrie.angle_supplementaire(30), "degrés")
