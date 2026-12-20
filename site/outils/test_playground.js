const { runFrython, formatFrython } = require("../../docs/assets/js/playground.js");
const assert = require("assert");

function run(name, code) {
  const r = runFrython(code);
  console.log("--- " + name + " ok=" + r.ok + " t=" + r.timeMs.toFixed(2));
  console.log(r.output);
  if (r.error) console.log("ERR", r.error);
  return r;
}

let r = run("hello", `
prenom = "Frython"
age = 3
afficher(f"Bonjour {prenom} !")
si age >= 2:
    afficher("Modules natifs et paquets disponibles.")
`);
assert(r.ok && r.output.includes("Bonjour Frython !"));

r = run("fib", `
déf fibonacci(n):
    si n <= 1:
        retourner n
    retourner fibonacci(n - 1) + fibonacci(n - 2)
pour i dans intervalle(8):
    afficher(f"F({i}) = {fibonacci(i)}")
`);
assert(r.ok && r.output.trim().split("\n").length === 8 && r.output.includes("F(7) = 13"));

r = run("crible", `
déf crible(n):
    drapeaux = [Vrai] * (n + 1)
    drapeaux[0] = Faux
    drapeaux[1] = Faux
    p = 2
    tantque p * p <= n:
        si drapeaux[p]:
            j = p * p
            tantque j <= n:
                drapeaux[j] = Faux
                j += p
        p += 1
    premiers = []
    pour i dans intervalle(2, n + 1):
        si drapeaux[i]:
            premiers.ajouter(i)
    retourner premiers
afficher(crible(50))
`);
assert(r.ok && r.output.includes("2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47"), r.output);

r = run("natifs", String.raw`
importer empreintes
importer regex
importer parallelisme
afficher(empreintes.sha256("abc"))
afficher(regex.trouver_tous("\\d+", "1, 22, 333"))
afficher(regex.chercher("\\d+", "abc 42 def"))
afficher(regex.correspond("\\d+", "12345"))
afficher(regex.remplacer("(\\w+)@(\\w+)", "a@b c@d", "$2:$1"))
afficher(parallelisme.nb_coeurs())
`);
assert(r.ok && r.output.includes("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"), r.output);
assert(r.output.includes("['1', '22', '333']"));
assert(r.output.includes("b:a d:c"));

r = run("regex compiler", `
importer regex
m = regex.compiler("(?P<num>\\\\d+)")
`);
console.log("(compiler groups expected to fail gracefully if named group unsupported)");

r = run("compiler simple", String.raw`
importer regex
m = regex.compiler("\\d+")
afficher(m.motif)
afficher(m.groupes)
afficher(m.trouver_tous("a1 b22 c333"))
afficher(m.chercher("xx42yy"))
`);
assert(r.ok && r.output.includes("['1', '22', '333']") && r.output.includes("42"), r.output);

r = run("english/alias, methods, default args", `
def greet(name, punctuation="!"):
    return "Hello " + name + punctuation
print(greet("World"))
items = [3, 1, 2]
items.sort()
print(items, len(items), sum(items))
s = "  Frython  "
print(s.strip().upper())
for x in range(3):
    if x == 1:
        continue
    print("x", x)
`);
assert(r.ok && r.output.includes("Hello World!") && r.output.includes("[1, 2, 3] 3 6") && r.output.includes("FRYTHON"), r.output);

r = run("error name", `afficher(inconnu)`);
assert(!r.ok && r.error.kind === "ErreurNom" && r.error.line === 1);

r = run("syntax error", `si Vrai\n    afficher("x")`);
assert(!r.ok && r.error.kind === "ErreurSyntaxe");

r = run("infinite loop guard", `x = 0\ntantque Vrai:\n    x += 1`);
assert(!r.ok && r.error.kind === "ErreurRuntime");

r = run("single-line suite", `si 2 > 1: afficher("ok")`);
assert(r.ok && r.output === "ok", JSON.stringify(r));

r = run("nested", `
total = 0
pour i dans intervalle(1, 4):
    pour j dans intervalle(1, 4):
        total += i * j
afficher(total)
`);
assert(r.ok && r.output === "36");

r = run("fstring expr", `x = 2\nafficher(f"{x} + 3 = {x + 3}, liste {[1, 2]}")`);
assert(r.ok && r.output === "2 + 3 = 5, liste [1, 2]", r.output);

r = run("warnings ignore strings and comments", `inutilisee = 1\nafficher("inutilisee # suite")\ny = "y = 2 # commentaire"\nafficher(y) # inutilisee`);
assert(r.ok && r.warnings.length === 1 && r.warnings[0].includes("inutilisee"), JSON.stringify(r.warnings));
r = run("warnings inspect f-string expressions", `x = 1\nafficher(f"{x}")\nz = 2\nafficher(f"z = 3")\nafficher(f"{'z'}")`);
assert(r.ok && r.warnings.length === 1 && r.warnings.some((w) => w.includes("« z »")), JSON.stringify(r.warnings));
assert(!r.warnings.some((w) => w.includes("« x »")), JSON.stringify(r.warnings));

const formatted = formatFrython("si x:\n  afficher( 1 )\nsinon:\n afficher(2)\n");
console.log("--- format\n" + formatted);
assert(formatted === "si x:\n    afficher( 1 )\nsinon:\n    afficher(2)\n");
console.log("ALL OK");
