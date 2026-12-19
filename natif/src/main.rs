//! Frython 2 — langage de programmation natif en français.

mod ast;
mod builtins;
mod interp;
mod lexer;
mod parser;
mod resolver;
mod value;
mod vm;

use ast::Stmt;
use interp::Interpreter;
use parser::{parse_source, Parser};
use std::io::{BufRead, Write};
use value::Value;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!(
        "Frython {version} — langage de programmation natif en français

UTILISATION :
  frython fichier.fy            Exécute un programme Frython
  frython -c \"afficher('Bonjour')\"  Exécute du code direct
  frython                       Lance la console interactive
  frython --mots-cles          Affiche les mots-clés et fonctions
  frython --version             Affiche la version
  frython --aide                Affiche cette aide

Le langage est compilé en code natif (Rust), sans Python :
  si, sinonsi, sinon, tantque, pour ... dans, casser, continuer, passer
  déf, retourner, classe, soi, lambda, essayer, sauf, enfin, lever, affirmer
  importer, de ... importer, comme
  Vrai, Faux, Rien, et, ou, non, est, dans, non dans
  afficher, saisir, longueur, intervalle, liste, tuple, dictionnaire, ensemble,
  chaine, entier, decimal, booleen, type, trier, somme, maximum, minimum,
  mapper, filtrer, enumerer, zipper, ouvrir, arrondir, absolu, tous, aucun
  modules : mathématiques, aleatoire, temps, systeme (alias anglais acceptés)

Extensions de fichiers : .fy",
        version = VERSION
    );
}

fn print_keywords() {
    println!(
        "Mots-clés Frython :
  si / sinonsi / sinon      conditions
  tantque                   boucle conditionnelle
  pour ... dans ...         boucle sur un itérable
  casser / continuer / passer
  déf / retourner           fonctions
  classe / soi              classes et objets
  lambda                    fonction anonyme
  essayer / sauf / enfin / lever / affirmer
  importer / de ... importer / comme
  Vrai / Faux / Rien        valeurs spéciales
  et / ou / non / est / dans / non dans

Fonctions natives :
  afficher, saisir, longueur, intervalle, liste, tuple, dictionnaire, ensemble,
  chaine, repr, entier, decimal, booleen, type, enumerer, zipper, mapper, filtrer,
  trier, inverser, somme, maximum, minimum, absolu, arrondir, tous, aucun, certains,
  suivant, iter, ouvrir, aide, sortir, puissance, divmod, caractere, ordinal, super

Modules :
  mathématiques (math.racine_carree, cos, sin, log, pi, ...)
  aleatoire (aleatoire.aleatoire, entier, choisir, melanger, uniforme, graine)
  temps (temps.temps, dormir, chrono)
  systeme (systeme.arguments, systeme.sortir)"
    );
}

fn run_source(interp: &mut Interpreter, source: &str, filename: &str) -> i32 {
    match interp.run(source, filename) {
        Ok(()) => 0,
        Err(msg) => {
            eprintln!("{}", msg);
            1
        }
    }
}

fn has_open_brackets(s: &str) -> bool {
    let mut depth = 0i32;
    let mut in_str: Option<char> = None;
    let mut escaped = false;
    for c in s.chars() {
        if let Some(q) = in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                in_str = None;
            }
            continue;
        }
        match c {
            '\'' | '"' => in_str = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '#' => break,
            _ => {}
        }
    }
    depth > 0
}

fn repl(interp: &mut Interpreter) {
    println!("🐓 Frython {} — console interactive (tapez « quitter() » pour sortir)", VERSION);
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    let mut buffer = String::new();
    let mut block_mode = false;
    loop {
        let prompt = if buffer.is_empty() { "🐓 >>> " } else { "...     " };
        print!("{}", prompt);
        let _ = std::io::stdout().flush();
        let Some(Ok(line)) = lines.next() else {
            println!();
            break;
        };
        if buffer.is_empty() {
            let t = line.trim();
            if t.is_empty() {
                continue;
            }
            if matches!(t, "quitter()" | "quitter" | "sortir()" | "exit()") {
                println!("Au revoir! 👋");
                break;
            }
            if t.ends_with(':') {
                block_mode = true;
            }
        } else if block_mode && line.trim().is_empty() {
            // Fin du bloc saisi.
        } else {
            buffer.push('\n');
            buffer.push_str(&line);
            continue;
        }
        if block_mode && !line.trim().is_empty() && buffer.is_empty() {
            buffer.push_str(&line);
            continue;
        }
        if !block_mode {
            if buffer.is_empty() {
                buffer.push_str(&line);
            } else {
                buffer.push('\n');
                buffer.push_str(&line);
            }
            if has_open_brackets(&buffer) {
                continue;
            }
        }
        let source = std::mem::take(&mut buffer);
        block_mode = false;
        if source.trim().is_empty() {
            continue;
        }
        execute_repl_source(interp, &source);
    }
}

fn execute_repl_source(interp: &mut Interpreter, source: &str) {
    let stmts = match parse_source(source) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}", e);
            return;
        }
    };
    let globals = interp.globals.clone();
    let n = stmts.len();
    for (i, stmt) in stmts.iter().enumerate() {
        if i + 1 == n {
            if let Stmt::Expr(e) = stmt {
                match interp.eval(e, &globals) {
                    Ok(v) => {
                        if !matches!(v, Value::None) {
                            match interp.to_display(&v, true) {
                                Ok(s) => println!("{}", s),
                                Err(exc) => eprintln!("{}", interp.format_exception(&exc)),
                            }
                        }
                    }
                    Err(exc) => eprintln!("{}", interp.format_exception(&exc)),
                }
                continue;
            }
        }
        match interp.exec_block(std::slice::from_ref(stmt), &globals) {
            Ok(_) => {}
            Err(exc) => {
                eprintln!("{}", interp.format_exception(&exc));
                break;
            }
        }
    }
}

fn main() {
    let raw_args: Vec<String> = std::env::args().collect();
    let args = &raw_args[1..];
    let mut interp = Interpreter::new();
    interp.args = raw_args.clone();

    if args.is_empty() {
        repl(&mut interp);
        return;
    }
    match args[0].as_str() {
        "--version" | "-V" => {
            println!("Frython {} — Python en français 🐓 (natif, sans Python)", VERSION);
        }
        "--aide" | "-h" | "--help" => print_help(),
        "--mots-cles" | "--mots-clés" => print_keywords(),
        "-c" | "--commande" => {
            if args.len() < 2 {
                eprintln!("Erreur : « -c » attend du code à exécuter");
                std::process::exit(2);
            }
            let code = args[1..].join(" ");
            std::process::exit(run_source(&mut interp, &code, "<commande>"));
        }
        other if other.starts_with('-') => {
            eprintln!("Erreur : option inconnue « {} ». Utilisez --aide.", other);
            std::process::exit(2);
        }
        path => {
            let source = match std::fs::read_to_string(path) {
                Ok(s) => s,
                Err(_) => {
                    eprintln!("ErreurFichier: impossible de lire le fichier « {} »", path);
                    std::process::exit(1);
                }
            };
            std::process::exit(run_source(&mut interp, &source, path));
        }
    }
    // Silence unused import warning for Parser (utilisé par les modules).
    let _ = std::mem::size_of::<Parser>();
}
