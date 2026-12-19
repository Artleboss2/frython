"""Point d'entrée de l'exécutable autonome Frython (frython.exe)."""
import os
import sys


def _preparer_environnement():
    if getattr(sys, 'frozen', False):
        # Nécessaire pour multiprocessing dans un exécutable PyInstaller.
        try:
            import multiprocessing
            multiprocessing.freeze_support()
        except ImportError:
            pass
    else:
        racine = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
        if racine not in sys.path:
            sys.path.insert(0, racine)


_preparer_environnement()

from frython.__main__ import main  # noqa: E402

if __name__ == '__main__':
    main()
