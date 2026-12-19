<div align="center">

```
  ______          _   _                 
 |  ____|        | | | |                
 | |__ _ __ _   _| |_| |__   ___  _ __  
 |  __| '__| | | | __| '_ \ / _ \| '_ \ 
 | |  | |  | |_| | |_| | | | (_) | | | |
 |_|  |_|   \__, |\__|_| |_|\___/|_| |_|
             __/ |                      
            |___/                       
```

# 🐓 Frython 2.0 — le langage natif en français

### *Python en français, sacré bleu !*

[![Rust](https://img.shields.io/badge/Rust-natif-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Licence MIT](https://img.shields.io/badge/Licence-MIT-green?style=for-the-badge)](LICENSE)
[![Version](https://img.shields.io/badge/Version-2.0.0-orange?style=for-the-badge)](https://github.com/Artleboss2/frython/releases)
[![Tests](https://img.shields.io/badge/Tests-✅%20Passés-brightgreen?style=for-the-badge)](tests_natif/)

</div>

---

## 🥐 What is it?

**Frython** is a real, standalone programming language written in Rust (`natif/`). It is Python-like, but everything is in French: keywords (`si`, `tantque`, `pour`, `déf`, `classe`…), built-in functions (`afficher`, `longueur`, `intervalle`…), methods (`ajouter`, `trier`…), modules (`mathématiques`, `aleatoire`, `temps`, `systeme`) and error messages.

The released `frython.exe` is a single native Windows executable. It reads `.fy` files, parses them and executes them itself. **Python is not needed at runtime.** English aliases (`def`, `import`, `print`, `in`…) still work for compatibility.

---

## ⚡ Installation

### Windows installer (`.exe`)

Download from [Releases](https://github.com/Artleboss2/frython/releases/latest):

- `Frython-Setup-2.0.0.exe` — installs Frython for the current user, adds `frython.exe` to `PATH`, and opens `.fy` files with Frython. No Python needed.
- `frython.exe` — the standalone native executable, if you do not want an installer.

```powershell
frython --version
# Frython 2.0.0 — Python en français 🐓 (natif, sans Python)

frython bonjour.fy
frython --aide
frython --mots-cles
```

### From source (Rust)

Requirements: [Rust](https://rustup.rs) (stable) with the Visual Studio C++ build tools.

```bash
git clone https://github.com/Artleboss2/frython.git
cd frython/natif
cargo build --release
# binary: natif/target/release/frython.exe
```

Build the Windows installer (needs [Inno Setup 6](https://jrsoftware.org/isinfo.php)):

```powershell
powershell -ExecutionPolicy Bypass -File installer\build_windows.ps1
```

### Old Python package (legacy 1.x)

The `frython/` Python package (transpiler to Python) is kept for backward compatibility: `pip install frython`, `python -m frython fichier.fy`. It is not used by the native `frython.exe`.

---

## 🚀 Quick Start

Create `bonjour.fy`:

```python
afficher("Bonjour le monde! 🐓")

prenom = "Marie"
age = 25

si age >= 18:
    afficher(f"Bienvenue, {prenom} ! Vous êtes majeur(e).")
sinon:
    afficher(f"Bonjour, {prenom} ! Vous êtes mineur(e).")
```

Run it:

```bash
frython bonjour.fy
```

### Interactive REPL

```bash
frython
```

```
🐓 Frython 2.0.0 — Python en français (natif)
🐓 >>> afficher("Ça marche!")
Ça marche!
🐓 >>> quitter()
Au revoir! 👋
```

### Fibonacci

```python
déf fibonacci(n):
    si n <= 1:
        retourner n
    retourner fibonacci(n - 1) + fibonacci(n - 2)

pour i dans intervalle(10):
    afficher(f"F({i}) = {fibonacci(i)}")
```

### Classes and inheritance

```python
classe Animal:
    déf __init__(soi, nom):
        soi.nom = nom

    déf parler(soi):
        retourner "..."

classe Chien(Animal):
    déf parler(soi):
        retourner "Ouaf! 🐕"

rex = Chien("Rex")
afficher(rex.parler())
```

### Comprehensions

```python
carres = [x**2 pour x dans intervalle(1, 11)]
pairs = [x pour x dans intervalle(20) si x % 2 == 0]
afficher(carres)
afficher(pairs)
```

---

## 📖 What the language supports

- Indentation blocks, French keywords and English aliases (`si`/`if`, `sinon`/`else`, `tantque`/`while`, `pour`/`for`, `dans`/`in`, `déf`/`def`, `retourner`/`return`, `classe`/`class`, `essayer`/`try`, `sauf`/`except`, `lever`/`raise`, `affirmer`/`assert`, `importer`/`import`, `Vrai`/`True`, `Faux`/`False`, `Rien`/`None`, `aucun`…)
- Numbers (int, float, hex/bin/oct, `_` separators), strings, f-strings with format specs (`f"{x:.2f}"`), escape sequences
- Lists, tuples, dicts, sets, slicing, comprehensions (list, set, dict, generator-style), `intervalle()` ranges
- Functions with defaults, `*reste`, `**options`, keyword arguments, decorators, `lambda`, nested functions and closures (`nonlocal`, `global`)
- Classes, inheritance, `super()`, `__init__`, `__str__`, `__repr__`, dunder operators
- Exceptions: `essayer` / `sauf` / `sinon` / `finalement`, `lever`, `affirmer`, French error names (`ErreurValeur`, `ErreurType`, `ErreurNom`, `ErreurIndex`, `ErreurCle`, `ErreurDivisionZero`, `ErreurFichier`, `ErreurImport`…)
- Built-in modules: `mathématiques`/`math`, `aleatoire`/`random`, `temps`/`time`, `systeme`/`sys`
- File I/O, command-line arguments, REPL with multi-line blocks
- CLI: `frython fichier.fy`, `frython -c "code"`, `frython --version`, `frython --mots-cles`, `frython --aide`

Full reference: [DOCUMENTATION.md](DOCUMENTATION.md).

---

## ⚡ Performance

The interpreter has a **fast mode** (`natif/src/resolver.rs` + `interp.rs`): for modules without closures, classes, lambdas or `global`/`nonlocal`, variables are compiled to numeric local/global slots, call frames are pooled and reused, simple positional calls avoid heap allocation, and sorting ints/strings uses built-in Rust slices.

Measured on the same machine (Windows, CPython 3.14.3, min of 3 runs, same work per benchmark — see `benchmarks/`):

| Benchmark | Frython 2.0 | CPython 3.14 | Speed |
|---|---|---|---|
| `boucle` (10M iterations, integer math) | **5.07 s** | 6.66 s | **1.31× faster** |
| `crible` (sieve of Eratosthenes) | **0.53 s** | 0.59 s | **1.10× faster** |
| `comprehension` (2M filtered comprehension + 200k sort) | 0.89 s | 0.75 s | 1.19× slower |
| `fibonacci` (recursive `fib(30)`, 2.7M calls) | 1.59 s | 0.81 s | 1.97× slower |

Honest summary: Frython is faster than CPython on tight loops and the sieve, roughly on par on comprehensions and sorting, and slower on deeply recursive function calls. Timings vary with machine load; re-run with `benchmarks/*.fy` and `benchmarks/*.py`.

---

## 🛠️ CLI Usage

```bash
frython fichier.fy            # Run a file
frython                       # Interactive REPL
frython -c "afficher('Salut')"  # Run code directly
frython --mots-cles           # List all keywords
frython --aide                # Help
frython --version             # Version
```

---

## 🗂️ Project structure

```
frython/
├── natif/                     # Native language (Rust, no external crates)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs            # CLI + REPL
│       ├── lexer.rs           # Tokenizer (French keywords, indentation)
│       ├── ast.rs             # AST
│       ├── parser.rs          # Recursive-descent parser
│       ├── resolver.rs        # Fast mode: local/global slot resolution
│       ├── value.rs           # Runtime values, environments, iterators
│       ├── interp.rs          # Interpreter (env mode + fast mode)
│       └── builtins.rs        # Builtins, methods, modules
├── tests_natif/               # Language tests (.fy): test_langage.fy, test_rapide.fy
├── benchmarks/                # Benchmark pairs .fy / .py
├── installer/                 # Inno Setup script + Windows build script
├── examples/                  # Example programs (.fy)
├── frython/                   # Legacy Python package (1.x transpiler)
├── assets/                    # Icon and translated READMEs
├── README.md
├── DOCUMENTATION.md
└── LICENSE
```

---

## ❓ FAQ

**Q: Do I need Python to run `frython.exe`?**
A: No. `frython.exe` is a native Rust binary. Python is only needed for the old 1.x package in `frython/`.

**Q: Is it faster than Python?**
A: Yes on loops, arithmetic-heavy code and the sieve; no on recursive function calls. See the table above for measured numbers.

**Q: Can I use `def`, `print`, `for` like in Python?**
A: Yes, English aliases are accepted. French is the primary syntax.

**Q: Why does this exist?**
A: *Pourquoi pas?* 🥐

---

## 🤝 Contributing

1. Fork the repo
2. Create a branch: `git checkout -b feature/my-feature`
3. Run the language tests: `natif/target/release/frython.exe tests_natif/test_langage.fy` and `... tests_natif/test_rapide.fy`
4. Run the legacy Python tests: `python -m unittest tests/test_frython.py -v`
5. Commit and push
6. Open a Pull Request

---

## 📜 License

[MIT](LICENSE) — Free to use, modify and distribute.

---

<div align="center">

*Made with ❤️, coffee ☕ and lots of baguettes 🥖*

**⭐ If this project made you smile, give it a star! ⭐**

</div>
