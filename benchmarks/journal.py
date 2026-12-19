# Benchmark : analyseur de journal serveur massif (Python, un seul cœur)
import os
import re
import tempfile

base = os.path.join(tempfile.gettempdir(), "frython_bench")
chemin = os.path.join(base, "journal.log")
motif = re.compile(r'^(\d+\.\d+\.\d+\.\d+) - - \[[^\]]+\] "(?:GET|POST) [^"]*" (\d{3})')

lignes = 0
erreurs = 0
comptes = {}
with open(chemin, "r", encoding="utf-8", errors="replace") as f:
    for ligne in f:
        lignes += 1
        m = motif.match(ligne)
        if m is None:
            continue
        ip = m.group(1)
        if m.group(2) == "404":
            erreurs += 1
        comptes[ip] = comptes.get(ip, 0) + 1

top = sorted(comptes.items(), key=lambda kv: (-kv[1], kv[0]))[:10]
print(lignes, erreurs, len(top))
