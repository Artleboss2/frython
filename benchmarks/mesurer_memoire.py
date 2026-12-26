#!/usr/bin/env python3
"""Mesure le pic de mémoire de travail du benchmark « texte » (Windows).

Usage :
    python benchmarks/mesurer_memoire.py
    python benchmarks/mesurer_memoire.py --reference chemin/vers/frython-3.4.0.exe
    python benchmarks/mesurer_memoire.py --runs 5

Sans --reference, mesure le binaire natif courant (natif/target/release/frython.exe).
Avec --reference, mesure aussi le binaire indiqué et affiche l'écart.
La mémoire est le pic de mémoire de travail (WorkingSet) en Mo (1 Mo = 1 048 576 octets),
relevé via GetProcessMemoryInfo de l'API Windows, meilleur résultat sur --runs exécutions.
"""
from __future__ import annotations

import argparse
import ctypes
import ctypes.wintypes as wt
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPT_TEXTE = ROOT / "benchmarks" / "texte.fy"
BINAIRE_DEFAUT = ROOT / "natif" / "target" / "release" / "frython.exe"


class PROCESS_MEMORY_COUNTERS(ctypes.Structure):
    _fields_ = [
        ("cb", wt.DWORD),
        ("PageFaultCount", wt.DWORD),
        ("PeakWorkingSetSize", ctypes.c_size_t),
        ("WorkingSetSize", ctypes.c_size_t),
        ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
        ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
        ("PagefileUsage", ctypes.c_size_t),
        ("PeakPagefileUsage", ctypes.c_size_t),
    ]


def _lire_pic(handle, psapi):
    compteurs = PROCESS_MEMORY_COUNTERS()
    compteurs.cb = ctypes.sizeof(compteurs)
    if not psapi.GetProcessMemoryInfo(handle, ctypes.byref(compteurs), compteurs.cb):
        return 0
    return int(compteurs.PeakWorkingSetSize)


def executer_une_fois(exe: Path, script: Path) -> tuple[float, str]:
    """Lance exe script et renvoie (pic de mémoire en Mo, sortie standard)."""
    k32 = ctypes.windll.kernel32
    psapi = ctypes.windll.psapi
    k32.OpenProcess.restype = wt.HANDLE
    processus = subprocess.Popen(
        [str(exe), str(script)],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        cwd=str(ROOT),
    )
    handle = k32.OpenProcess(0x0400 | 0x0010, False, processus.pid)
    pic = 0
    try:
        while processus.poll() is None:
            if handle:
                pic = max(pic, _lire_pic(handle, psapi))
            time.sleep(0.002)
        if pic == 0 and handle:
            pic = _lire_pic(handle, psapi)
        sortie, erreur = processus.communicate()
    finally:
        if handle:
            k32.CloseHandle(handle)
    if processus.returncode != 0:
        raise SystemExit(
            f"Échec de {exe.name} sur {script.name} (code {processus.returncode}) : "
            + erreur.decode("utf-8", errors="replace").strip()
        )
    return pic / 1_048_576, sortie.decode("utf-8", errors="replace").strip()


def mesurer(exe: Path, script: Path, runs: int) -> tuple[float, str]:
    if not exe.is_file():
        raise SystemExit(f"Binaire introuvable : {exe}")
    pics: list[float] = []
    sortie = ""
    for _ in range(runs):
        pic, sortie = executer_une_fois(exe, script)
        pics.append(pic)
    return min(pics), sortie


def version_binaire(exe: Path) -> str:
    essai = subprocess.run([str(exe), "--version"], capture_output=True)
    if essai.returncode == 0:
        return essai.stdout.decode("utf-8", errors="replace").strip().split(" — ")[0]
    return exe.name


def format_mo(valeur: float) -> str:
    return f"{valeur:.2f}".replace(".", ",") + " Mo"


def main() -> int:
    if sys.platform != "win32":
        print("Ce script utilise l'API Windows GetProcessMemoryInfo ; il faut Windows.")
        return 1
    parser = argparse.ArgumentParser(description="Pic de mémoire de travail du benchmark texte.")
    parser.add_argument("--bin", type=Path, default=BINAIRE_DEFAUT, help="binaire Frython à mesurer")
    parser.add_argument("--reference", type=Path, default=None, help="binaire de référence à comparer (ex. 3.4.0)")
    parser.add_argument("--runs", type=int, default=3, help="nombre d'exécutions (meilleur pic, défaut : 3)")
    parser.add_argument("--script", type=Path, default=SCRIPT_TEXTE, help="script Frython à mesurer")
    args = parser.parse_args()
    if args.runs < 1:
        raise SystemExit("--runs doit être au moins 1")

    pic_courant, sortie = mesurer(args.bin, args.script, args.runs)
    print(f"Sortie de {args.script.name} : {sortie}")
    print(f"{version_binaire(args.bin):22s} : {format_mo(pic_courant)} (meilleur pic sur {args.runs} exécutions)")
    if args.reference:
        pic_ref, sortie_ref = mesurer(args.reference, args.script, args.runs)
        if sortie_ref != sortie:
            print(f"Attention : la sortie de référence diffère : {sortie_ref}")
        ecart = pic_courant - pic_ref
        pourcentage = (ecart / pic_ref * 100.0) if pic_ref else 0.0
        print(f"{version_binaire(args.reference):22s} : {format_mo(pic_ref)} (meilleur pic sur {args.runs} exécutions)")
        print(f"Écart                   : {format_mo(ecart)} ({pourcentage:+.2f} %)".replace(".", ","))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
