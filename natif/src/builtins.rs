//! Fonctions natives, méthodes des types et modules (mathématiques, aléatoire, temps, système).

use crate::ast::BinOp;
use crate::interp::{range_len, Interpreter};
use crate::value::*;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::io::{BufRead, Write};
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn kw(kwargs: &[(String, Value)], names: &[&str]) -> Option<Value> {
    kwargs
        .iter()
        .find(|(k, _)| names.contains(&k.as_str()))
        .map(|(_, v)| v.clone())
}

fn is_none(v: &Option<Value>) -> bool {
    matches!(v, None | Some(Value::None))
}

impl Interpreter {
    fn f64_arg(&self, args: &[Value], i: usize, what: &str) -> Result<f64, Value> {
        match args.get(i) {
            Some(Value::Int(n)) => Ok(*n as f64),
            Some(Value::Float(f)) => Ok(*f),
            Some(Value::Bool(b)) => Ok(*b as i64 as f64),
            Some(other) => self.err("ErreurType", format!("{} : un nombre est attendu, pas « {} »", what, other.type_name())),
            None => self.err("ErreurType", format!("{} : argument manquant", what)),
        }
    }

    fn int_arg(&self, args: &[Value], i: usize, what: &str) -> Result<i64, Value> {
        match args.get(i) {
            Some(Value::Int(n)) => Ok(*n),
            Some(Value::Bool(b)) => Ok(*b as i64),
            Some(other) => self.err("ErreurType", format!("{} : un entier est attendu, pas « {} »", what, other.type_name())),
            None => self.err("ErreurType", format!("{} : argument manquant", what)),
        }
    }

    fn str_arg(&self, args: &[Value], i: usize, what: &str) -> Result<String, Value> {
        match args.get(i) {
            Some(Value::Str(s)) => Ok(s.to_string()),
            Some(other) => self.err("ErreurType", format!("{} : une chaîne est attendue, pas « {} »", what, other.type_name())),
            None => self.err("ErreurType", format!("{} : argument manquant", what)),
        }
    }

    pub fn resolve_module(&self, name: &str) -> Result<&'static str, Value> {
        if let Some(c) = crate::stdlib::resolve_builtin(name) {
            return Ok(c);
        }
        match name {
            "math" | "mathématiques" | "mathematiques" => Ok("math"),
            "random" | "aleatoire" | "aléatoire" => Ok("random"),
            "time" | "temps" => Ok("time"),
            "sys" | "systeme" | "système" => Ok("sys"),
            _ => self.err("ErreurImport", format!("module « {} » introuvable", name)),
        }
    }

    pub fn module_attr(&mut self, module: &str, name: &str) -> Result<Value, Value> {
        if let Some(res) = crate::stdlib::module_attr(self, module, name) {
            return res;
        }
        let b = |s: &str| Ok(Value::Builtin(Rc::new(s.into())));
        match module {
            "math" => match name {
                "pi" | "PI" => Ok(Value::Float(std::f64::consts::PI)),
                "e" | "E" => Ok(Value::Float(std::f64::consts::E)),
                "tau" => Ok(Value::Float(std::f64::consts::TAU)),
                "inf" => Ok(Value::Float(f64::INFINITY)),
                "nan" => Ok(Value::Float(f64::NAN)),
                "racine_carree" | "racine" | "sqrt" => b("math::sqrt"),
                "cos" | "cosinus" => b("math::cos"),
                "sin" | "sinus" => b("math::sin"),
                "tan" | "tangente" => b("math::tan"),
                "acos" | "arc_cosinus" => b("math::acos"),
                "asin" | "arc_sinus" => b("math::asin"),
                "atan" | "arc_tangente" => b("math::atan"),
                "atan2" => b("math::atan2"),
                "log" | "logarithme" => b("math::log"),
                "log10" => b("math::log10"),
                "exp" | "exponentielle" => b("math::exp"),
                "plancher" | "floor" => b("math::floor"),
                "plafond" | "ceil" => b("math::ceil"),
                "puissance" | "pow" => b("math::pow"),
                "hypot" => b("math::hypot"),
                "fabs" | "valeur_absolue" | "absolu" => b("math::fabs"),
                _ => self.err("ErreurAttribut", format!("le module « mathématiques » n'a pas d'attribut « {} »", name)),
            },
            "random" => match name {
                "aleatoire" | "random" => b("random::random"),
                "entier" | "randint" => b("random::randint"),
                "choisir" | "choice" | "choix" => b("random::choice"),
                "melanger" | "shuffle" => b("random::shuffle"),
                "uniforme" | "uniform" => b("random::uniform"),
                "graine" | "seed" => b("random::seed"),
                _ => self.err("ErreurAttribut", format!("le module « aléatoire » n'a pas d'attribut « {} »", name)),
            },
            "time" => match name {
                "temps" | "time" => b("time::time"),
                "dormir" | "sleep" => b("time::sleep"),
                "chrono" | "perf_counter" => b("time::perf_counter"),
                _ => self.err("ErreurAttribut", format!("le module « temps » n'a pas d'attribut « {} »", name)),
            },
            "sys" => match name {
                "arguments" | "argv" => Ok(list_val(self.args.iter().map(|s| Value::str(s.clone())).collect())),
                "sortie" | "exit" | "sortir" => b("sortir"),
                _ => self.err("ErreurAttribut", format!("le module « système » n'a pas d'attribut « {} »", name)),
            },
            _ => self.err("ErreurImport", format!("module « {} » introuvable", module)),
        }
    }

    fn rng_next(&mut self) -> u64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        x
    }

    fn call_module_fn(&mut self, module: &str, fname: &str, args: Vec<Value>, kwargs: Vec<(String, Value)>) -> Result<Value, Value> {
        if let Some(res) = crate::stdlib::call_module(self, module, fname, args.clone(), kwargs.clone()) {
            return res;
        }
        let a = |args: &[Value], i: usize| -> Value { args.get(i).cloned().unwrap_or(Value::None) };
        match (module, fname) {
            ("math", "sqrt") => {
                let x = self.f64_arg(&args, 0, "racine_carree")?;
                if x < 0.0 {
                    return self.err("ErreurValeur", "racine carrée d'un nombre négatif");
                }
                Ok(Value::Float(x.sqrt()))
            }
            ("math", "cos") => Ok(Value::Float(self.f64_arg(&args, 0, "cos")?.cos())),
            ("math", "sin") => Ok(Value::Float(self.f64_arg(&args, 0, "sin")?.sin())),
            ("math", "tan") => Ok(Value::Float(self.f64_arg(&args, 0, "tan")?.tan())),
            ("math", "acos") => Ok(Value::Float(self.f64_arg(&args, 0, "acos")?.acos())),
            ("math", "asin") => Ok(Value::Float(self.f64_arg(&args, 0, "asin")?.asin())),
            ("math", "atan") => Ok(Value::Float(self.f64_arg(&args, 0, "atan")?.atan())),
            ("math", "atan2") => {
                let y = self.f64_arg(&args, 0, "atan2")?;
                let x = self.f64_arg(&args, 1, "atan2")?;
                Ok(Value::Float(y.atan2(x)))
            }
            ("math", "log") => {
                let x = self.f64_arg(&args, 0, "log")?;
                if x <= 0.0 {
                    return self.err("ErreurValeur", "logarithme d'un nombre non positif");
                }
                if let Some(base) = args.get(1) {
                    let b = match base {
                        Value::Int(n) => *n as f64,
                        Value::Float(f) => *f,
                        other => return self.err("ErreurType", format!("base de logarithme invalide : « {} »", other.type_name())),
                    };
                    Ok(Value::Float(x.ln() / b.ln()))
                } else {
                    Ok(Value::Float(x.ln()))
                }
            }
            ("math", "log10") => {
                let x = self.f64_arg(&args, 0, "log10")?;
                if x <= 0.0 {
                    return self.err("ErreurValeur", "logarithme d'un nombre non positif");
                }
                Ok(Value::Float(x.log10()))
            }
            ("math", "exp") => Ok(Value::Float(self.f64_arg(&args, 0, "exp")?.exp())),
            ("math", "floor") => Ok(Value::Int(self.f64_arg(&args, 0, "plancher")?.floor() as i64)),
            ("math", "ceil") => Ok(Value::Int(self.f64_arg(&args, 0, "plafond")?.ceil() as i64)),
            ("math", "pow") => {
                let x = self.f64_arg(&args, 0, "puissance")?;
                let y = self.f64_arg(&args, 1, "puissance")?;
                Ok(Value::Float(x.powf(y)))
            }
            ("math", "hypot") => {
                let x = self.f64_arg(&args, 0, "hypot")?;
                let y = self.f64_arg(&args, 1, "hypot")?;
                Ok(Value::Float(x.hypot(y)))
            }
            ("math", "fabs") => Ok(Value::Float(self.f64_arg(&args, 0, "fabs")?.abs())),
            ("random", "random") => {
                let r = (self.rng_next() >> 11) as f64 / (1u64 << 53) as f64;
                Ok(Value::Float(r))
            }
            ("random", "randint") => {
                let lo = self.int_arg(&args, 0, "aleatoire.entier")?;
                let hi = self.int_arg(&args, 1, "aleatoire.entier")?;
                if hi < lo {
                    return self.err("ErreurValeur", "aleatoire.entier : borne supérieure inférieure à la borne inférieure");
                }
                let span = (hi as i128 - lo as i128 + 1) as u128;
                let r = (self.rng_next() as u128) % span;
                Ok(Value::Int((lo as i128 + r as i128) as i64))
            }
            ("random", "choice") => {
                let seq = a(&args, 0);
                let items = self.collect(&seq)?;
                if items.is_empty() {
                    return self.err("ErreurIndex", "aleatoire.choisir : séquence vide");
                }
                let i = (self.rng_next() as usize) % items.len();
                Ok(items[i].clone())
            }
            ("random", "shuffle") => {
                if let Some(Value::List(l)) = args.get(0) {
                    let mut items = l.borrow().to_vec();
                    let n = items.len();
                    if n > 1 {
                        for i in (1..n).rev() {
                            let j = (self.rng_next() as usize) % (i + 1);
                            items.swap(i, j);
                        }
                    }
                    l.borrow_mut().replace(items);
                    Ok(Value::None)
                } else {
                    self.err("ErreurType", "aleatoire.melanger attend une liste")
                }
            }
            ("random", "uniform") => {
                let lo = self.f64_arg(&args, 0, "aleatoire.uniforme")?;
                let hi = self.f64_arg(&args, 1, "aleatoire.uniforme")?;
                let r = (self.rng_next() >> 11) as f64 / (1u64 << 53) as f64;
                Ok(Value::Float(lo + r * (hi - lo)))
            }
            ("random", "seed") => {
                let s = self.int_arg(&args, 0, "aleatoire.graine")?;
                self.rng_state = (s as u64).wrapping_mul(0x2545F4914F6CDD1D) | 1;
                Ok(Value::None)
            }
            ("time", "time") => {
                let secs = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs_f64())
                    .unwrap_or(0.0);
                Ok(Value::Float(secs))
            }
            ("time", "sleep") => {
                let secs = self.f64_arg(&args, 0, "temps.dormir")?;
                if secs > 0.0 {
                    std::thread::sleep(Duration::from_secs_f64(secs));
                }
                Ok(Value::None)
            }
            ("time", "perf_counter") => Ok(Value::Float(self.start_time.elapsed().as_secs_f64())),
            _ => {
                self.err("ErreurAttribut", format!("fonction « {} » inconnue dans le module « {} »", fname, module))
            }
        }
    }

    pub fn call_builtin(&mut self, name: &str, args: Vec<Value>, kwargs: Vec<(String, Value)>) -> Result<Value, Value> {
        if let Some((module, fname)) = name.split_once("::") {
            return self.call_module_fn(module, fname, args, kwargs);
        }
        if let Some(canon) = canonical_error(name) {
            let msg = match args.get(0) {
                None => String::new(),
                Some(v) => self.to_display(v, false)?,
            };
            let bases = if canon == "Erreur" {
                Vec::new()
            } else {
                vec![canon.to_string(), "Erreur".to_string()]
            };
            return Ok(Value::Exc(Rc::new(Exception {
                kind: canon.to_string(),
                message: msg,
                trace: self.trace_strings(),
                bases,
            })));
        }
        if let Some(res) = self.call_builtin_ext(name, args.clone(), kwargs.clone()) {
            return res;
        }
        match name {
            "eval" | "évaluer" => {
                let Some(src) = args.get(0) else { return self.err("ErreurType", "eval attend une chaîne") };
                let code = self.to_display(src, false)?;
                let expr = crate::parser::parse_expression_source(&code).map_err(|e| {
                    self.make_exc("ErreurSyntaxe", crate::diagnostic::formater_source(&code, "<eval>", &e))
                })?;
                let env = self.eval_env_for(args.get(1), args.get(2))?;
                let result = self.eval(&expr, &env)?;
                self.sync_eval_env(&env, args.get(1), args.get(2));
                Ok(result)
            }
            "exec" | "exécuter" => {
                let Some(src) = args.get(0) else { return self.err("ErreurType", "exec attend une chaîne") };
                let code = self.to_display(src, false)?;
                let stmts = crate::parser::parse_source(&code).map_err(|e| {
                    self.make_exc("ErreurSyntaxe", crate::diagnostic::formater_source(&code, "<exec>", &e))
                })?;
                let env = self.eval_env_for(args.get(1), args.get(2))?;
                let saved_fast = self.fast;
                self.fast = false;
                let res = self.exec_block(&stmts, &env);
                self.fast = saved_fast;
                self.sync_eval_env(&env, args.get(1), args.get(2));
                res.map(|_| Value::None)
            }
            "format" | "formater" => {
                let Some(v) = args.get(0) else { return self.err("ErreurType", "format attend une valeur") };
                match args.get(1) {
                    None | Some(Value::None) => Ok(Value::str(self.to_display(v, false)?)),
                    Some(spec) => {
                        let sp = self.to_display(spec, false)?;
                        if sp.is_empty() {
                            Ok(Value::str(self.to_display(v, false)?))
                        } else {
                            Ok(Value::str(self.format_spec(v, &sp, None)?))
                        }
                    }
                }
            }
            "afficher" | "print" => {
                let sep_v = kw(&kwargs, &["sep", "separateur", "séparateur"]);
                let end_v = kw(&kwargs, &["end", "fin"]);
                let sep = if is_none(&sep_v) {
                    " ".to_string()
                } else {
                    let v = sep_v.unwrap();
                    if matches!(v, Value::None) {
                        " ".to_string()
                    } else {
                        self.to_display(&v, false)?
                    }
                };
                let end = match end_v {
                    None => "\n".to_string(),
                    Some(Value::None) => "\n".to_string(),
                    Some(v) => self.to_display(&v, false)?,
                };
                let mut out = String::new();
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        out.push_str(&sep);
                    }
                    out.push_str(&self.to_display(arg, false)?);
                }
                out.push_str(&end);
                let stdout = std::io::stdout();
                let mut lock = stdout.lock();
                let _ = lock.write_all(out.as_bytes());
                let _ = lock.flush();
                Ok(Value::None)
            }
            "saisir" | "input" => {
                let prompt = match args.get(0) {
                    Some(Value::Str(s)) => s.to_string(),
                    Some(Value::None) | None => String::new(),
                    Some(other) => self.to_display(other, false)?,
                };
                {
                    let stdout = std::io::stdout();
                    let mut lock = stdout.lock();
                    let _ = lock.write_all(prompt.as_bytes());
                    let _ = lock.flush();
                }
                let mut line = String::new();
                let stdin = std::io::stdin();
                let n = stdin.lock().read_line(&mut line).unwrap_or(0);
                if n == 0 {
                    return self.err("ErreurFinFichier", "fin de fichier pendant la saisie");
                }
                while line.ends_with('\n') || line.ends_with('\r') {
                    line.pop();
                }
                Ok(Value::str(line))
            }
            "longueur" | "len" => {
                let Some(v) = args.get(0) else {
                    return self.err("ErreurType", "longueur attend un argument");
                };
                let n = match v {
                    Value::Str(s) => s.chars().count(),
                    Value::List(l) => l.borrow().len(),
                    Value::Tuple(t) => t.len(),
                    Value::Dict(d) => d.borrow().len(),
                    Value::Set(d) => d.borrow().len(),
                    Value::Range(r) => range_len(r.start, r.stop, r.step),
                    Value::Bytes(b) => b.len(),
                    Value::ByteArray(b) => b.borrow().len(),
                    Value::MemoryView(mv) => {
                        let m = mv.borrow();
                        if m.released {
                            return self.err("ErreurValeur", "la vue mémoire a été libérée");
                        }
                        let size = crate::ext_bytes::mv_itemsize(m.format).unwrap_or(1);
                        m.len / size
                    }
                    other => return self.err("ErreurType", format!("l'objet de type « {} » n'a pas de longueur", other.type_name())),
                };
                Ok(Value::Int(n as i64))
            }
            "intervalle" | "range" => {
                let (start, stop, step) = match args.len() {
                    1 => (0, self.int_arg(&args, 0, "intervalle")?, 1),
                    2 => (
                        self.int_arg(&args, 0, "intervalle")?,
                        self.int_arg(&args, 1, "intervalle")?,
                        1,
                    ),
                    3 => (
                        self.int_arg(&args, 0, "intervalle")?,
                        self.int_arg(&args, 1, "intervalle")?,
                        self.int_arg(&args, 2, "intervalle")?,
                    ),
                    n if n > 3 => return self.err("ErreurType", "intervalle accepte au plus 3 arguments"),
                    _ => return self.err("ErreurType", "intervalle attend au moins 1 argument"),
                };
                if step == 0 {
                    return self.err("ErreurValeur", "le pas de intervalle ne peut pas être nul");
                }
                Ok(Value::Range(Rc::new(RangeV { start, stop, step })))
            }
            "liste" | "list" => {
                if args.is_empty() {
                    Ok(list_val(Vec::new()))
                } else {
                    let items = self.collect(&args[0])?;
                    Ok(list_val(items))
                }
            }
            "tuple" => {
                if args.is_empty() {
                    Ok(tuple_val(Vec::new()))
                } else {
                    let items = self.collect(&args[0])?;
                    Ok(tuple_val(items))
                }
            }
            "ensemble" | "set" => {
                let items = if args.is_empty() { Vec::new() } else { self.collect(&args[0])? };
                let d = dict_rc();
                for it in items {
                    if !d.borrow_mut().get_or_insert_empty(it.clone()) {
                        return self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", it.type_name()));
                    }
                }
                Ok(Value::Set(d))
            }
            "dictionnaire" | "dict" => {
                let d = dict_rc();
                if let Some(v) = args.get(0) {
                    match v {
                        Value::Dict(other) => {
                            let entries = other.borrow().entries.clone();
                            for (k, val) in entries {
                                d.borrow_mut().insert(k, val);
                            }
                        }
                        other => {
                            let items = self.collect(other)?;
                            for it in items {
                                let pair = match &it {
                                    Value::Tuple(t) => t.as_ref().clone(),
                                    Value::List(l) => l.borrow().to_vec(),
                                    _ => return self.err("ErreurType", "dictionnaire attend des paires (clé, valeur)"),
                                };
                                if pair.len() != 2 {
                                    return self.err("ErreurValeur", "dictionnaire attend des paires de taille 2");
                                }
                                if !d.borrow_mut().insert(pair[0].clone(), pair[1].clone()) {
                                    return self.err("ErreurType", "clé non hachable");
                                }
                            }
                        }
                    }
                }
                for (k, v) in kwargs {
                    d.borrow_mut().insert(Value::str(k), v);
                }
                Ok(Value::Dict(d))
            }
            "chaine" | "str" => {
                if let Some(v) = args.get(0) {
                    Ok(Value::str(self.to_display(v, false)?))
                } else {
                    Ok(Value::str(""))
                }
            }
            "repr" => {
                let Some(v) = args.get(0) else { return self.err("ErreurType", "repr attend un argument") };
                Ok(Value::str(self.to_display(v, true)?))
            }
            "entier" | "int" => {
                let Some(v) = args.get(0) else { return self.err("ErreurType", "entier attend un argument") };
                match v {
                    Value::Int(n) => Ok(Value::Int(*n)),
                    Value::Bool(b) => Ok(Value::Int(*b as i64)),
                    Value::Float(f) => Ok(Value::Int(*f as i64)),
                    Value::Str(s) => {
                        let base = match args.get(1) {
                            Some(Value::Int(b)) => *b,
                            _ => 10,
                        };
                        let t = s.trim();
                        i64::from_str_radix(t, base as u32)
                            .map(Value::Int)
                            .map_err(|_| self.make_exc("ErreurValeur", format!("impossible de convertir « {} » en entier", s)))
                    }
                    other => self.err("ErreurType", format!("entier attend un nombre ou une chaîne, pas « {} »", other.type_name())),
                }
            }
            "decimal" | "float" => {
                let Some(v) = args.get(0) else { return self.err("ErreurType", "decimal attend un argument") };
                match v {
                    Value::Int(n) => Ok(Value::Float(*n as f64)),
                    Value::Float(f) => Ok(Value::Float(*f)),
                    Value::Bool(b) => Ok(Value::Float(*b as i64 as f64)),
                    Value::Str(s) => s
                        .trim()
                        .parse::<f64>()
                        .map(Value::Float)
                        .map_err(|_| self.make_exc("ErreurValeur", format!("impossible de convertir « {} » en décimal", s))),
                    other => self.err("ErreurType", format!("decimal attend un nombre ou une chaîne, pas « {} »", other.type_name())),
                }
            }
            "booleen" | "bool" => Ok(Value::Bool(match args.get(0) {
                None => false,
                Some(v) => self.truthy(v),
            })),
            "type" => {
                let Some(v) = args.get(0) else { return self.err("ErreurType", "type attend un argument") };
                Ok(Value::TypeName(Rc::new(v.type_name().into())))
            }
            "enumerer" | "enumerate" => {
                let Some(seq) = args.get(0) else { return self.err("ErreurType", "enumerer attend un argument") };
                let inner = self.as_iterator(seq)?;
                let idx = match args.get(1) {
                    Some(v) => self.as_int_val(v, "enumerer")?,
                    None => 0,
                };
                Ok(Value::Iter(Rc::new(RefCell::new(IterState::Enumerate { inner, idx }))))
            }
            "zipper" | "zip" => {
                let mut inners = Vec::new();
                for a in &args {
                    inners.push(self.as_iterator(a)?);
                }
                Ok(Value::Iter(Rc::new(RefCell::new(IterState::Zip { inners }))))
            }
            "mapper" | "map" => {
                let Some(func) = args.get(0).cloned() else { return self.err("ErreurType", "mapper attend une fonction") };
                if args.len() < 2 {
                    return self.err("ErreurType", "mapper attend au moins un itérable");
                }
                let inner = if args.len() == 2 {
                    self.as_iterator(&args[1])?
                } else {
                    let mut inners = Vec::new();
                    for a in &args[1..] {
                        inners.push(self.as_iterator(a)?);
                    }
                    Rc::new(RefCell::new(IterState::Zip { inners }))
                };
                Ok(Value::Iter(Rc::new(RefCell::new(IterState::Map { func, inner }))))
            }
            "filtrer" | "filter" => {
                let Some(func) = args.get(0).cloned() else { return self.err("ErreurType", "filtrer attend une fonction") };
                let Some(seq) = args.get(1) else { return self.err("ErreurType", "filtrer attend un itérable") };
                let inner = self.as_iterator(seq)?;
                Ok(Value::Iter(Rc::new(RefCell::new(IterState::Filter { func, inner }))))
            }
            "trier" | "sorted" => {
                let Some(seq) = args.get(0) else { return self.err("ErreurType", "trier attend un itérable") };
                let items = self.collect(seq)?;
                let key = kw(&kwargs, &["key", "cle", "clé"]);
                let reverse = kw(&kwargs, &["reverse", "inverse"])
                    .map(|v| self.truthy(&v))
                    .unwrap_or(false);
                let out = self.sort_values(items, key, reverse)?;
                Ok(list_val(out))
            }
            "inverser" | "reversed" => {
                let Some(seq) = args.get(0) else { return self.err("ErreurType", "inverser attend un itérable") };
                let mut items = self.collect(seq)?;
                items.reverse();
                Ok(list_val(items))
            }
            "somme" | "sum" => {
                let Some(seq) = args.get(0) else { return self.err("ErreurType", "somme attend un itérable") };
                let items = self.collect(seq)?;
                let mut acc = args.get(1).cloned().unwrap_or(Value::Int(0));
                for it in items {
                    acc = self.apply_binop(BinOp::Add, acc, it)?;
                }
                Ok(acc)
            }
            "maximum" | "max" | "minimum" | "min" => {
                let is_max = name == "maximum" || name == "max";
                let values: Vec<Value> = if args.len() == 1 {
                    self.collect(&args[0])?
                } else if args.is_empty() {
                    return self.err("ErreurType", format!("{} attend au moins un argument", name));
                } else {
                    args.clone()
                };
                if values.is_empty() {
                    if let Some(d) = kw(&kwargs, &["default", "defaut", "défaut"]) {
                        return Ok(d);
                    }
                    return self.err("ErreurValeur", format!("{} attend une séquence non vide", name));
                }
                let key = kw(&kwargs, &["key", "cle", "clé"]);
                let mut best = values[0].clone();
                let mut best_key = match &key {
                    Some(Value::None) | None => best.clone(),
                    Some(f) => self.call_value(f, vec![best.clone()], Vec::new())?,
                };
                for v in values.into_iter().skip(1) {
                    let k = match &key {
                        Some(Value::None) | None => v.clone(),
                        Some(f) => self.call_value(f, vec![v.clone()], Vec::new())?,
                    };
                    let better = if is_max {
                        self.compare(&k, &best_key)? == Ordering::Greater
                    } else {
                        self.compare(&k, &best_key)? == Ordering::Less
                    };
                    if better {
                        best = v;
                        best_key = k;
                    }
                }
                Ok(best)
            }
            "absolu" | "abs" => {
                let Some(v) = args.get(0) else { return self.err("ErreurType", "absolu attend un argument") };
                match v {
                    Value::Int(n) => Ok(Value::Int(n.wrapping_abs())),
                    Value::Float(f) => Ok(Value::Float(f.abs())),
                    Value::Bool(b) => Ok(Value::Int(*b as i64)),
                    other => self.err("ErreurType", format!("absolu attend un nombre, pas « {} »", other.type_name())),
                }
            }
            "arrondir" | "round" => {
                let x = self.f64_arg(&args, 0, "arrondir")?;
                match args.get(1) {
                    None | Some(Value::None) => {
                        let r = x.round_ties_even();
                        if r.is_finite() && r.abs() < 9.2e18 {
                            Ok(Value::Int(r as i64))
                        } else {
                            Ok(Value::Float(r))
                        }
                    }
                    Some(v) => {
                        let n = self.as_int_val(v, "arrondir")?;
                        let p = 10f64.powi(n as i32);
                        Ok(Value::Float((x * p).round_ties_even() / p))
                    }
                }
            }
            "tous" | "all" => {
                let Some(seq) = args.get(0) else { return self.err("ErreurType", "tous attend un itérable") };
                let items = self.collect(seq)?;
                Ok(Value::Bool(items.iter().all(|v| self.truthy(v))))
            }
            "any" | "certains" => {
                let Some(seq) = args.get(0) else { return self.err("ErreurType", "certains attend un itérable") };
                let items = self.collect(seq)?;
                Ok(Value::Bool(items.iter().any(|v| self.truthy(v))))
            }
            "aucun" => {
                // En français, « aucun » signifie « pas un seul » (négation de any).
                let Some(seq) = args.get(0) else { return self.err("ErreurType", "aucun attend un itérable") };
                let items = self.collect(seq)?;
                Ok(Value::Bool(!items.iter().any(|v| self.truthy(v))))
            }
            "suivant" | "next" => {
                let Some(itv) = args.get(0) else { return self.err("ErreurType", "suivant attend un itérateur") };
                let it = self.as_iterator(itv)?;
                let next = {
                    let mut b = it.borrow_mut();
                    self.iter_next(&mut b)?
                };
                match next {
                    Some(v) => Ok(v),
                    None => {
                        if let Some(d) = args.get(1) {
                            Ok(d.clone())
                        } else {
                            self.err("ErreurArret", "plus d'éléments dans l'itérateur")
                        }
                    }
                }
            }
            "iter" | "iterer" => {
                let Some(v) = args.get(0) else { return self.err("ErreurType", "iter attend un itérable") };
                if let Value::Iter(rc) = v {
                    Ok(Value::Iter(rc.clone()))
                } else {
                    let it = self.as_iterator(v)?;
                    Ok(Value::Iter(it))
                }
            }
            "ouvrir" | "open" => {
                let path = self.str_arg(&args, 0, "ouvrir")?;
                let mode = match args.get(1) {
                    Some(Value::Str(s)) => s.to_string(),
                    _ => match kw(&kwargs, &["mode"]) {
                        Some(Value::Str(s)) => s.to_string(),
                        _ => "r".to_string(),
                    },
                };
                if mode.starts_with('r') {
                    match std::fs::read_to_string(&path) {
                        Ok(content) => Ok(Value::File(Rc::new(RefCell::new(FileObj {
                            path,
                            content,
                            pos: 0,
                            writer: None,
                            closed: false,
                        })))),
                        Err(_) => self.err("ErreurFichier", format!("impossible d'ouvrir le fichier « {} »", path)),
                    }
                } else if mode.starts_with('a') || mode.starts_with('w') {
                    let mut opts = std::fs::OpenOptions::new();
                    opts.write(true).create(true);
                    if mode.starts_with('a') {
                        opts.append(true);
                    } else {
                        opts.truncate(true);
                    }
                    match opts.open(&path) {
                        Ok(f) => Ok(Value::File(Rc::new(RefCell::new(FileObj {
                            path,
                            content: String::new(),
                            pos: 0,
                            writer: Some(f),
                            closed: false,
                        })))),
                        Err(_) => self.err("ErreurFichier", format!("impossible d'ouvrir le fichier « {} » en écriture", path)),
                    }
                } else {
                    self.err("ErreurValeur", format!("mode d'ouverture « {} » non pris en charge", mode))
                }
            }
            "aide" | "help" => {
                let text = "Frython 2 — langage de programmation en français.\nCommandes : frython fichier.fy, frython -c \"code\", frython (console).\nMots-clés : si, sinonsi, sinon, tantque, pour, dans, déf, retourner, classe, essayer, sauf, enfin, lever, importer, de, comme.\nFonctions : afficher, saisir, longueur, intervalle, liste, dictionnaire, ensemble, tuple, chaine, entier, decimal, type, trier, somme, maximum, minimum, mapper, filtrer, enumerer, zipper, ouvrir, arrondir, absolu.\nModules natifs : mathématiques/math, aleatoire/random, temps/time, systeme/sys,\n  regex/re (expressions régulières), empreintes/hashlib (SHA-256), fichiers/os (système de fichiers),\n  image (PPM : niveaux de gris, flou, contours), parallelisme/threading (multithread natif).\nPaquets : importez des fichiers .fy ou des dossiers avec __init__.fy (FRYTHONPATH, ~/.frython/paquets).\n";
                print!("{}", text);
                let _ = std::io::stdout().flush();
                Ok(Value::None)
            }
            "sortir" | "exit" | "quitter" => {
                let code = match args.get(0) {
                    Some(v) => self.as_int_val(v, "sortir")? as i32,
                    None => 0,
                };
                let _ = std::io::stdout().flush();
                std::process::exit(code);
            }
            "puissance" | "pow" => {
                let Some(x) = args.get(0).cloned() else { return self.err("ErreurType", "puissance attend deux arguments") };
                let Some(y) = args.get(1).cloned() else { return self.err("ErreurType", "puissance attend deux arguments") };
                self.apply_binop(BinOp::Pow, x, y)
            }
            "divmod" => {
                if args.len() < 2 {
                    return self.err("ErreurType", "divmod attend deux arguments");
                }
                let a = args[0].clone();
                let b = args[1].clone();
                let q = self.apply_binop(BinOp::FloorDiv, a.clone(), b.clone())?;
                let r = self.apply_binop(BinOp::Mod, a, b)?;
                Ok(tuple_val(vec![q, r]))
            }
            "caractere" | "chr" => {
                let n = self.int_arg(&args, 0, "caractere")?;
                match char::from_u32(n as u32) {
                    Some(c) => Ok(Value::str(c.to_string())),
                    None => self.err("ErreurValeur", format!("{} n'est pas un code de caractère valide", n)),
                }
            }
            "ordinal" | "ord" => {
                let s = self.str_arg(&args, 0, "ordinal")?;
                let mut chars = s.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) => Ok(Value::Int(c as i64)),
                    _ => self.err("ErreurType", "ordinal attend une chaîne d'un seul caractère"),
                }
            }
            "super" => match self.self_stack.last() {
                Some((inst, cls)) => Ok(Value::Super(Rc::new(SuperProxy { instance: inst.clone(), class: cls.clone() }))),
                None => self.err("ErreurRuntime", "« super() » ne peut être utilisé que dans une méthode"),
            },
            "estinstance" | "isinstance" => {
                if args.len() < 2 {
                    return self.err("ErreurType", "estinstance attend deux arguments");
                }
                let ok = match (&args[0], &args[1]) {
                    (Value::Instance(i), Value::Class(c)) => Rc::ptr_eq(&i.class, c) || {
                        let mut found = false;
                        let mut stack: Vec<Rc<Class>> = i.class.bases.clone();
                        while let Some(b) = stack.pop() {
                            if Rc::ptr_eq(&b, c) {
                                found = true;
                                break;
                            }
                            stack.extend(b.bases.clone());
                        }
                        found
                    },
                    (Value::Exc(e), Value::Class(c)) if c.is_error => {
                        e.kind == c.name.as_ref() || e.bases.iter().any(|b| b == c.name.as_ref())
                    }
                    (v, Value::TypeName(t)) => v.type_name() == &***t,
                    _ => false,
                };
                Ok(Value::Bool(ok))
            }
            "identite" => Ok(args.get(0).cloned().unwrap_or(Value::None)),
            other => self.err("ErreurNom", format!("fonction native inconnue : « {} »", other)),
        }
    }

    pub fn sort_values(&mut self, items: Vec<Value>, key: Option<Value>, reverse: bool) -> Result<Vec<Value>, Value> {
        // Chemins rapides sans comparaison interprétée (entiers / chaînes).
        if !matches!(&key, Some(f) if !matches!(f, Value::None)) {
            if items.iter().all(|v| matches!(v, Value::Int(_))) {
                let mut nums: Vec<i64> = items
                    .into_iter()
                    .map(|v| match v {
                        Value::Int(n) => n,
                        _ => 0,
                    })
                    .collect();
                nums.sort_unstable();
                if reverse {
                    nums.reverse();
                }
                return Ok(nums.into_iter().map(Value::Int).collect());
            }
            if items.iter().all(|v| matches!(v, Value::Str(_))) {
                let mut pairs: Vec<(String, Value)> = items
                    .into_iter()
                    .map(|v| match &v {
                        Value::Str(s) => (s.to_string(), v.clone()),
                        _ => (String::new(), v),
                    })
                    .collect();
                if reverse {
                    pairs.sort_by(|a, b| b.0.cmp(&a.0));
                } else {
                    pairs.sort_by(|a, b| a.0.cmp(&b.0));
                }
                return Ok(pairs.into_iter().map(|(_, v)| v).collect());
            }
        }
        let mut keyed: Vec<(Value, Value)> = Vec::with_capacity(items.len());
        for it in items {
            let k = match &key {
                Some(f) if !matches!(f, Value::None) => {
                    let f = f.clone();
                    self.call_value(&f, vec![it.clone()], Vec::new())?
                }
                _ => it.clone(),
            };
            keyed.push((k, it));
        }
        let mut err: Option<Value> = None;
        keyed.sort_by(|a, b| {
            if err.is_some() {
                return Ordering::Equal;
            }
            match self.compare(&a.0, &b.0) {
                Ok(o) => {
                    if reverse {
                        o.reverse()
                    } else {
                        o
                    }
                }
                Err(e) => {
                    err = Some(e);
                    Ordering::Equal
                }
            }
        });
        if let Some(e) = err {
            return Err(e);
        }
        Ok(keyed.into_iter().map(|(_, v)| v).collect())
    }

    // ------------------------------------------------------------------
    // Méthodes des types natifs
    // ------------------------------------------------------------------

    pub fn call_method(&mut self, recv: &Value, name: &str, args: Vec<Value>, kwargs: Vec<(String, Value)>) -> Result<Value, Value> {
        if let Some(res) = self.call_method_ext(recv, name, &args, &kwargs) {
            return res;
        }
        match recv {
            Value::Str(s) => self.str_method(s, name, &args, &kwargs),
            Value::List(l) => self.list_method(l, name, &args, &kwargs),
            Value::Dict(d) => self.dict_method(d, name, &args, &kwargs, false),
            Value::Set(d) => self.dict_method(d, name, &args, &kwargs, true),
            Value::File(f) => self.file_method(f, name, &args),
            Value::Generator(g) => self.generator_method(g, name, &args),
            Value::Regex(r) => self.regex_method(r.clone(), name, &args),
            Value::Image(img) => self.image_method(img.clone(), name, &args),
            _ => self.err("ErreurAttribut", format!("l'objet de type « {} » n'a pas de méthode « {} »", recv.type_name(), name)),
        }
    }

    fn generator_method(&mut self, g: &Rc<RefCell<GeneratorState>>, name: &str, args: &[Value]) -> Result<Value, Value> {
        match name {
            "suivant" | "next" | "__next__" => match self.resume_generator(g, Value::None)? {
                crate::interp::GenOutcome::Yielded(v) => Ok(v),
                crate::interp::GenOutcome::Returned(_) => self.err("ErreurArret", "plus d'éléments dans le générateur"),
            },
            "envoyer" | "send" => {
                let sent = args.get(0).cloned().unwrap_or(Value::None);
                let was_started = g.borrow().started;
                if !was_started && !matches!(sent, Value::None) {
                    return self.err("ErreurType", "envoyer une valeur non nulle à un générateur qui n'a pas démarré");
                }
                match self.resume_generator(g, sent)? {
                    crate::interp::GenOutcome::Yielded(v) => Ok(v),
                    crate::interp::GenOutcome::Returned(_) => self.err("ErreurArret", "plus d'éléments dans le générateur"),
                }
            }
            "fermer" | "close" => {
                let mut b = g.borrow_mut();
                b.done = true;
                b.locals.clear();
                b.operands.clear();
                Ok(Value::None)
            }
            "__iter__" => Ok(Value::Generator(g.clone())),
            _ => self.err("ErreurAttribut", format!("un générateur n'a pas de méthode « {} »", name)),
        }
    }

    pub(crate) fn format_template(&mut self, template: &str, args: &[Value], kwargs: &[(String, Value)]) -> Result<String, Value> {
        let chars: Vec<char> = template.chars().collect();
        let mut out = String::new();
        let mut i = 0usize;
        let mut auto_idx = 0usize;
        while i < chars.len() {
            let c = chars[i];
            if c == '{' {
                if i + 1 < chars.len() && chars[i + 1] == '{' {
                    out.push('{');
                    i += 2;
                    continue;
                }
                let mut j = i + 1;
                let mut depth = 1i32;
                let mut end = None;
                while j < chars.len() {
                    if chars[j] == '{' {
                        depth += 1;
                    } else if chars[j] == '}' {
                        depth -= 1;
                        if depth == 0 {
                            end = Some(j);
                            break;
                        }
                    }
                    j += 1;
                }
                let Some(endpos) = end else { return self.err("ErreurValeur", "accolade non fermée dans une chaîne de format") };
                let inner: String = chars[i + 1..endpos].iter().collect();
                // Sépare la spécification après le premier « : » de premier niveau.
                let mut spec: Option<String> = None;
                let mut conv: Option<char> = None;
                let mut field = inner.clone();
                if let Some(colon) = inner.find(':') {
                    field = inner[..colon].to_string();
                    spec = Some(inner[colon + 1..].to_string());
                }
                if field.ends_with("!r") {
                    conv = Some('r');
                    field.truncate(field.len() - 2);
                } else if field.ends_with("!s") {
                    conv = Some('s');
                    field.truncate(field.len() - 2);
                }
                // Résout la racine (numéro automatique, index ou nom).
                let root_end = field.find(|ch: char| ch == '.' || ch == '[').unwrap_or(field.len());
                let root = &field[..root_end];
                let mut val = if root.is_empty() {
                    let idx = auto_idx;
                    auto_idx += 1;
                    args.get(idx).cloned().ok_or_else(|| self.make_exc("ErreurIndex", "pas assez d'arguments pour format"))?
                } else if let Ok(n) = root.parse::<usize>() {
                    auto_idx = n + 1;
                    args.get(n).cloned().ok_or_else(|| self.make_exc("ErreurIndex", format!("argument {} absent pour format", n)))?
                } else if let Some((_, v)) = kwargs.iter().find(|(k, _)| k == root) {
                    v.clone()
                } else {
                    return self.err("ErreurCle", format!("argument nommé « {} » absent pour format", root));
                };
                // Attributs et index chaînés : {0.nom}, {1[cle]}.
                let mut rest = &field[root_end..];
                while !rest.is_empty() {
                    if let Some(r2) = rest.strip_prefix('.') {
                        let e = r2.find(|ch: char| ch == '.' || ch == '[').unwrap_or(r2.len());
                        let attr = &r2[..e];
                        val = self.get_attr(&val, attr)?;
                        rest = &r2[e..];
                    } else if let Some(r2) = rest.strip_prefix('[') {
                        let Some(close) = r2.find(']') else { return self.err("ErreurValeur", "index non fermé dans format") };
                        let keytxt = &r2[..close];
                        let key = if let Ok(n) = keytxt.parse::<i64>() {
                            Value::Int(n)
                        } else {
                            Value::str(keytxt.trim_matches(|c| c == '\'' || c == '"').to_string())
                        };
                        val = self.get_index(&val, &key)?;
                        rest = &r2[close + 1..];
                    } else {
                        return self.err("ErreurValeur", format!("champ de format invalide : {}", field));
                    }
                }
                let rendered = match &spec {
                    Some(sp) if !sp.is_empty() => self.format_spec(&val, sp, conv)?,
                    _ => {
                        if conv == Some('r') {
                            self.to_display(&val, true)?
                        } else {
                            self.to_display(&val, false)?
                        }
                    }
                };
                out.push_str(&rendered);
                i = endpos + 1;
            } else if c == '}' {
                if i + 1 < chars.len() && chars[i + 1] == '}' {
                    out.push('}');
                    i += 2;
                } else {
                    return self.err("ErreurValeur", "accolade « } » seule dans une chaîne de format");
                }
            } else {
                out.push(c);
                i += 1;
            }
        }
        Ok(out)
    }

    fn str_method(&mut self, s: &str, name: &str, args: &[Value], kwargs: &[(String, Value)]) -> Result<Value, Value> {
        let text = s.to_string();
        match name {
            "format" | "formater" => Ok(Value::str(self.format_template(&text, args, kwargs)?)),
            "majuscule" | "upper" => Ok(Value::str(text.to_uppercase())),
            "minuscule" | "lower" => Ok(Value::str(text.to_lowercase())),
            "capitaliser" | "capitalize" => {
                let mut out = String::new();
                for (i, c) in text.chars().enumerate() {
                    if i == 0 {
                        out.extend(c.to_uppercase());
                    } else {
                        out.extend(c.to_lowercase());
                    }
                }
                Ok(Value::str(out))
            }
            "titrer" | "title" | "titre" => {
                let mut out = String::new();
                let mut prev_alpha = false;
                for c in text.chars() {
                    if c.is_alphabetic() {
                        if prev_alpha {
                            out.extend(c.to_lowercase());
                        } else {
                            out.extend(c.to_uppercase());
                        }
                        prev_alpha = true;
                    } else {
                        out.push(c);
                        prev_alpha = false;
                    }
                }
                Ok(Value::str(out))
            }
            "remplacer" | "replace" => {
                let old = match args.get(0) {
                    Some(Value::Str(x)) => x.to_string(),
                    _ => return self.err("ErreurType", "remplacer attend deux chaînes"),
                };
                let new = match args.get(1) {
                    Some(Value::Str(x)) => x.to_string(),
                    _ => return self.err("ErreurType", "remplacer attend deux chaînes"),
                };
                let out = match args.get(2) {
                    Some(v) => {
                        let n = self.as_int_val(v, "remplacer")?;
                        if n < 0 {
                            text.replace(&old, &new)
                        } else {
                            text.replacen(&old, &new, n as usize)
                        }
                    }
                    None => text.replace(&old, &new),
                };
                Ok(Value::str(out))
            }
            "diviser" | "split" | "decouper" => {
                let sep = match args.get(0) {
                    None | Some(Value::None) => None,
                    Some(Value::Str(x)) => Some(x.to_string()),
                    Some(other) => return self.err("ErreurType", format!("diviser attend une chaîne, pas « {} »", other.type_name())),
                };
                let maxsplit = match args.get(1) {
                    Some(v) => Some(self.as_int_val(v, "diviser")?),
                    None => None,
                };
                match sep {
                    None => {
                        let limit = maxsplit.unwrap_or(-1);
                        let parts: Vec<Value> = if limit < 0 {
                            text.split_whitespace().map(|p| Value::str(p.to_string())).collect()
                        } else if limit == 0 {
                            let reste = text.trim_start();
                            if reste.is_empty() { Vec::new() } else { vec![Value::str(reste.to_string())] }
                        } else {
                            let mut out: Vec<Value> = Vec::new();
                            let mut reste = text.trim_start();
                            let mut restant = limit;
                            while restant > 0 && !reste.is_empty() {
                                match reste.find(char::is_whitespace) {
                                    Some(pos) => {
                                        out.push(Value::str(reste[..pos].to_string()));
                                        reste = reste[pos..].trim_start();
                                        restant -= 1;
                                    }
                                    None => break,
                                }
                            }
                            if !reste.is_empty() {
                                out.push(Value::str(reste.to_string()));
                            }
                            out
                        };
                        Ok(list_val(parts))
                    }
                    Some(sep) => {
                        if sep.is_empty() {
                            return self.err("ErreurValeur", "le séparateur de diviser ne peut pas être vide");
                        }
                        let parts: Vec<Value> = match maxsplit {
                            Some(n) if n >= 0 => text.splitn((n + 1) as usize, sep.as_str()).map(|p| Value::str(p.to_string())).collect(),
                            _ => text.split(sep.as_str()).map(|p| Value::str(p.to_string())).collect(),
                        };
                        Ok(list_val(parts))
                    }
                }
            }
            "joindre" | "join" => {
                let Some(iter) = args.get(0) else { return self.err("ErreurType", "joindre attend un itérable") };
                let items = self.collect(iter)?;
                let mut parts = Vec::with_capacity(items.len());
                for it in items {
                    match it {
                        Value::Str(x) => parts.push(x.to_string()),
                        other => return self.err("ErreurType", format!("joindre attend des chaînes, pas « {} »", other.type_name())),
                    }
                }
                Ok(Value::str(parts.join(&text)))
            }
            "supprimer_espaces" | "strip" | "nettoyer" => {
                let out = match args.get(0) {
                    Some(Value::Str(chars)) => {
                        let set: Vec<char> = chars.chars().collect();
                        text.trim_matches(|c| set.contains(&c)).to_string()
                    }
                    _ => text.trim().to_string(),
                };
                Ok(Value::str(out))
            }
            "supprimer_espaces_gauche" | "lstrip" => {
                let out = match args.get(0) {
                    Some(Value::Str(chars)) => {
                        let set: Vec<char> = chars.chars().collect();
                        text.trim_start_matches(|c| set.contains(&c)).to_string()
                    }
                    _ => text.trim_start().to_string(),
                };
                Ok(Value::str(out))
            }
            "supprimer_espaces_droite" | "rstrip" => {
                let out = match args.get(0) {
                    Some(Value::Str(chars)) => {
                        let set: Vec<char> = chars.chars().collect();
                        text.trim_end_matches(|c| set.contains(&c)).to_string()
                    }
                    _ => text.trim_end().to_string(),
                };
                Ok(Value::str(out))
            }
            "commencer_par" | "startswith" | "commence_par" => {
                let p = self.str_arg(args, 0, "commencer_par")?;
                Ok(Value::Bool(text.starts_with(&p)))
            }
            "finir_par" | "endswith" | "finit_par" => {
                let p = self.str_arg(args, 0, "finir_par")?;
                Ok(Value::Bool(text.ends_with(&p)))
            }
            "trouver" | "find" => {
                let sub = self.str_arg(args, 0, "trouver")?;
                let start = match args.get(1) {
                    Some(v) => self.as_int_val(v, "trouver")?.max(0) as usize,
                    None => 0,
                };
                Ok(Value::Int(find_sub(&text, &sub, start, false).map(|i| i as i64).unwrap_or(-1)))
            }
            "rfind" => {
                let sub = self.str_arg(args, 0, "rfind")?;
                let start = match args.get(1) {
                    Some(v) => self.as_int_val(v, "rfind")?.max(0) as usize,
                    None => 0,
                };
                Ok(Value::Int(find_sub(&text, &sub, start, true).map(|i| i as i64).unwrap_or(-1)))
            }
            "compter" | "count" => {
                let sub = self.str_arg(args, 0, "compter")?;
                Ok(Value::Int(count_sub(&text, &sub) as i64))
            }
            "indice" | "index" => {
                let sub = self.str_arg(args, 0, "indice")?;
                match find_sub(&text, &sub, 0, false) {
                    Some(i) => Ok(Value::Int(i as i64)),
                    None => self.err("ErreurValeur", format!("la sous-chaîne « {} » est introuvable", sub)),
                }
            }
            "est_alpha" | "isalpha" => Ok(Value::Bool(!text.is_empty() && text.chars().all(|c| c.is_alphabetic()))),
            "est_digit" | "isdigit" => Ok(Value::Bool(!text.is_empty() && text.chars().all(|c| c.is_ascii_digit()))),
            "est_alphanum" | "isalnum" => Ok(Value::Bool(!text.is_empty() && text.chars().all(|c| c.is_alphanumeric()))),
            "est_espace" | "isspace" => Ok(Value::Bool(!text.is_empty() && text.chars().all(|c| c.is_whitespace()))),
            "est_majuscule" | "isupper" => {
                let has = text.chars().any(|c| c.is_alphabetic());
                Ok(Value::Bool(has && text.chars().all(|c| !c.is_alphabetic() || c.is_uppercase())))
            }
            "est_minuscule" | "islower" => {
                let has = text.chars().any(|c| c.is_alphabetic());
                Ok(Value::Bool(has && text.chars().all(|c| !c.is_alphabetic() || c.is_lowercase())))
            }
            "est_numerique" | "isnumeric" => Ok(Value::Bool(!text.is_empty() && text.chars().all(|c| c.is_numeric()))),
            "centrer" | "center" => {
                let w = self.int_arg(args, 0, "centrer")?.max(0) as usize;
                let fill = args.get(1).map(|v| match v {
                    Value::Str(x) => x.chars().next().unwrap_or(' '),
                    _ => ' ',
                }).unwrap_or(' ');
                Ok(Value::str(pad_text(&text, w, fill, '^')))
            }
            "aligner_gauche" | "ljust" | "justifier_a_gauche" => {
                let w = self.int_arg(args, 0, "aligner_gauche")?.max(0) as usize;
                let fill = args.get(1).map(|v| match v {
                    Value::Str(x) => x.chars().next().unwrap_or(' '),
                    _ => ' ',
                }).unwrap_or(' ');
                Ok(Value::str(pad_text(&text, w, fill, '<')))
            }
            "aligner_droite" | "rjust" | "justifier_a_droite" => {
                let w = self.int_arg(args, 0, "aligner_droite")?.max(0) as usize;
                let fill = args.get(1).map(|v| match v {
                    Value::Str(x) => x.chars().next().unwrap_or(' '),
                    _ => ' ',
                }).unwrap_or(' ');
                Ok(Value::str(pad_text(&text, w, fill, '>')))
            }
            "remplir_zeros" | "zfill" => {
                let w = self.int_arg(args, 0, "remplir_zeros")?.max(0) as usize;
                let len = text.chars().count();
                if len >= w {
                    return Ok(Value::str(text));
                }
                let pad = w - len;
                let zeros: String = std::iter::repeat('0').take(pad).collect();
                if let Some(rest) = text.strip_prefix('-') {
                    Ok(Value::str(format!("-{}{}", zeros, rest)))
                } else if let Some(rest) = text.strip_prefix('+') {
                    Ok(Value::str(format!("+{}{}", zeros, rest)))
                } else {
                    Ok(Value::str(format!("{}{}", zeros, text)))
                }
            }
            "encoder" | "encode" => Ok(Value::Bytes(Rc::new(text.into_bytes()))),
            _ => {
                self.err("ErreurAttribut", format!("la chaîne de caractères n'a pas de méthode « {} »", name))
            }
        }
    }

    fn list_method(&mut self, l: &Rc<RefCell<ListData>>, name: &str, args: &[Value], kwargs: &[(String, Value)]) -> Result<Value, Value> {
        match name {
            "ajouter" | "append" => {
                let Some(v) = args.get(0).cloned() else { return self.err("ErreurType", "ajouter attend un argument") };
                l.borrow_mut().push(v);
                Ok(Value::None)
            }
            "inserer" | "insert" => {
                if args.len() < 2 {
                    return self.err("ErreurType", "inserer attend deux arguments");
                }
                let mut idx = self.as_int_val(&args[0], "inserer")?;
                let len = l.borrow().len() as i64;
                if idx < 0 {
                    idx += len;
                }
                let idx = idx.clamp(0, len) as usize;
                l.borrow_mut().insert(idx, args[1].clone());
                Ok(Value::None)
            }
            "etendre" | "extend" | "ajouter_tout" => {
                let Some(iter) = args.get(0) else { return self.err("ErreurType", "etendre attend un itérable") };
                let items = self.collect(iter)?;
                l.borrow_mut().extend(items);
                Ok(Value::None)
            }
            "retirer" | "remove" => {
                let Some(v) = args.get(0) else { return self.err("ErreurType", "retirer attend un argument") };
                let len = l.borrow().len();
                let mut found = None;
                for i in 0..len {
                    let it = l.borrow().get(i);
                    if self.values_equal(&it, v)? {
                        found = Some(i);
                        break;
                    }
                }
                match found {
                    Some(i) => {
                        l.borrow_mut().remove(i);
                        Ok(Value::None)
                    }
                    None => self.err("ErreurValeur", "retirer : élément introuvable dans la liste"),
                }
            }
            "extraire" | "pop" => {
                let len = l.borrow().len();
                if len == 0 {
                    return self.err("ErreurIndex", "extraire sur une liste vide");
                }
                let idx = match args.get(0) {
                    Some(v) => self.as_int_val(v, "extraire")?,
                    None => -1,
                };
                let i = if idx < 0 { idx + len as i64 } else { idx };
                if i < 0 || i >= len as i64 {
                    return self.err("ErreurIndex", format!("indice {} hors limites (longueur {})", idx, len));
                }
                Ok(l.borrow_mut().remove(i as usize))
            }
            "vider" | "clear" => {
                l.borrow_mut().clear();
                Ok(Value::None)
            }
            "copier" | "copy" => Ok(list_from_data(l.borrow().clone_data())),
            "trier" | "sort" => {
                let key = kw(kwargs, &["key", "cle", "clé"]);
                let reverse = kw(kwargs, &["reverse", "inverse"]).map(|v| self.truthy(&v)).unwrap_or(false);
                let has_key = matches!(&key, Some(f) if !matches!(f, Value::None));
                if !has_key && l.borrow_mut().sort_in_place(reverse) {
                    return Ok(Value::None);
                }
                let items = l.borrow().to_vec();
                let sorted = self.sort_values(items, key, reverse)?;
                l.borrow_mut().replace(sorted);
                Ok(Value::None)
            }
            "inverser" | "reverse" => {
                l.borrow_mut().reverse();
                Ok(Value::None)
            }
            "compter" | "count" => {
                let Some(v) = args.get(0) else { return self.err("ErreurType", "compter attend un argument") };
                let len = l.borrow().len();
                let mut n = 0i64;
                for i in 0..len {
                    let it = l.borrow().get(i);
                    if self.values_equal(&it, v)? {
                        n += 1;
                    }
                }
                Ok(Value::Int(n))
            }
            "indice" | "index" => {
                let Some(v) = args.get(0) else { return self.err("ErreurType", "indice attend un argument") };
                let len = l.borrow().len();
                for i in 0..len {
                    let it = l.borrow().get(i);
                    if self.values_equal(&it, v)? {
                        return Ok(Value::Int(i as i64));
                    }
                }
                self.err("ErreurValeur", "indice : élément introuvable dans la liste")
            }
            _ => {
                self.err("ErreurAttribut", format!("la liste n'a pas de méthode « {} »", name))
            }
        }
    }

    fn dict_method(&mut self, d: &Rc<RefCell<DictData>>, name: &str, args: &[Value], kwargs: &[(String, Value)], is_set: bool) -> Result<Value, Value> {
        if is_set {
            let frozen = d.borrow().frozen;
            if frozen && matches!(
                name,
                "ajouter" | "ajouter_ensemble" | "add" | "retirer" | "remove" | "ecarter" | "discard"
                    | "supprimer_si_existe" | "vider" | "clear" | "mettre_a_jour" | "update"
                    | "extraire_aleatoire" | "pop" | "union_sur_place" | "difference_sur_place"
                    | "intersection_sur_place" | "difference_symetrique_sur_place" | "difference_update"
                    | "intersection_update" | "symmetric_difference_update"
            ) {
                return self.err("ErreurType", "un ensemble figé est immuable");
            }
            match name {
                "ajouter" | "ajouter_ensemble" | "add" => {
                    let Some(v) = args.get(0).cloned() else { return self.err("ErreurType", "ajouter attend un argument") };
                    if !d.borrow_mut().get_or_insert_empty(v.clone()) {
                        return self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", v.type_name()));
                    }
                    return Ok(Value::None);
                }
                "retirer" | "remove" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "retirer attend un argument") };
                    let Some(k) = key_of(v) else { return self.err("ErreurType", "clé non hachable") };
                    let removed = d.borrow_mut().remove(&k);
                    if removed.is_none() {
                        return self.err("ErreurCle", "retirer : élément absent de l'ensemble");
                    }
                    return Ok(Value::None);
                }
                "ecarter" | "discard" | "supprimer_si_existe" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "ecarter attend un argument") };
                    if let Some(k) = key_of(v) {
                        d.borrow_mut().remove(&k);
                    }
                    return Ok(Value::None);
                }
                "union" | "intersection" | "difference" => {
                    let Some(other) = args.get(0) else { return self.err("ErreurType", format!("{} attend un ensemble", name)) };
                    let other_keys: Vec<Key> = match other {
                        Value::Set(o) => o.borrow().index.keys().cloned().collect(),
                        Value::Dict(o) => o.borrow().index.keys().cloned().collect(),
                        v => {
                            let items = self.collect(v)?;
                            let mut ks = Vec::new();
                            for it in items {
                                if let Some(k) = key_of(&it) {
                                    ks.push(k);
                                }
                            }
                            ks
                        }
                    };
                    let out = dict_rc();
                    let mine = d.borrow().entries.clone();
                    {
                        let mut ob = out.borrow_mut();
                        match name {
                            "union" => {
                                for (k, _) in &mine {
                                    ob.get_or_insert_empty(k.clone());
                                }
                                for k in &other_keys {
                                    ob.index.entry(k.clone()).or_insert(0);
                                }
                                let mut data = DictData::new();
                                for (k, _) in &mine {
                                    data.get_or_insert_empty(k.clone());
                                }
                                for k in &other_keys {
                                    if !data.index.contains_key(k) {
                                        data.index.insert(k.clone(), data.entries.len());
                                        let kv = key_to_value(k);
                                        data.entries.push((kv, Value::None));
                                    }
                                }
                                *ob = data;
                            }
                            "intersection" => {
                                let other_has = |k: &Key| other_keys.contains(k);
                                for (k, _) in &mine {
                                    if let Some(kk) = key_of(k) {
                                        if other_has(&kk) {
                                            ob.get_or_insert_empty(k.clone());
                                        }
                                    }
                                }
                            }
                            _ => {
                                for (k, _) in &mine {
                                    if let Some(kk) = key_of(k) {
                                        if !other_keys.contains(&kk) {
                                            ob.get_or_insert_empty(k.clone());
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if frozen {
                        out.borrow_mut().frozen = true;
                    }
                    return Ok(Value::Set(out));
                }
                "vider" | "clear" => {
                    d.borrow_mut().clear();
                    return Ok(Value::None);
                }
                "copier" | "copy" => {
                    let out = if frozen { dict_rc_frozen() } else { dict_rc() };
                    for (k, _) in d.borrow().entries.clone() {
                        out.borrow_mut().get_or_insert_empty(k);
                    }
                    return Ok(Value::Set(out));
                }
                "est_sous_ensemble" | "issubset" => {
                    let Some(other) = args.get(0) else { return self.err("ErreurType", "est_sous_ensemble attend un ensemble") };
                    let ok = match other {
                        Value::Set(o) | Value::Dict(o) => d.borrow().index.keys().all(|k| o.borrow().index.contains_key(k)),
                        _ => return self.err("ErreurType", "est_sous_ensemble attend un ensemble"),
                    };
                    return Ok(Value::Bool(ok));
                }
                "est_sur_ensemble" | "issuperset" => {
                    let Some(other) = args.get(0) else { return self.err("ErreurType", "est_sur_ensemble attend un ensemble") };
                    let ok = match other {
                        Value::Set(o) | Value::Dict(o) => o.borrow().index.keys().all(|k| d.borrow().index.contains_key(k)),
                        _ => return self.err("ErreurType", "est_sur_ensemble attend un ensemble"),
                    };
                    return Ok(Value::Bool(ok));
                }
                _ => return self.err("ErreurAttribut", format!("l'ensemble n'a pas de méthode « {} »", name)),
            }
        }
        match name {
            "cles" | "keys" => Ok(list_val(d.borrow().entries.iter().map(|(k, _)| k.clone()).collect())),
            "valeurs" | "values" => Ok(list_val(d.borrow().entries.iter().map(|(_, v)| v.clone()).collect())),
            "elements" | "items" => Ok(list_val(
                d.borrow().entries.iter().map(|(k, v)| tuple_val(vec![k.clone(), v.clone()])).collect(),
            )),
            "obtenir" | "get" => {
                let Some(k) = args.get(0) else { return self.err("ErreurType", "obtenir attend une clé") };
                let Some(key) = key_of(k) else { return Ok(args.get(1).cloned().unwrap_or(Value::None)) };
                let found = d.borrow().get(&key).cloned();
                Ok(found.unwrap_or_else(|| args.get(1).cloned().unwrap_or(Value::None)))
            }
            "mettre_a_jour" | "update" => {
                if let Some(other) = args.get(0) {
                    match other {
                        Value::Dict(o) => {
                            let entries = o.borrow().entries.clone();
                            for (k, v) in entries {
                                d.borrow_mut().insert(k, v);
                            }
                        }
                        v => {
                            let items = self.collect(v)?;
                            for it in items {
                                let pair = match &it {
                                    Value::Tuple(t) => t.as_ref().clone(),
                                    Value::List(l) => l.borrow().to_vec(),
                                    _ => return self.err("ErreurType", "mettre_a_jour attend des paires (clé, valeur)"),
                                };
                                if pair.len() != 2 {
                                    return self.err("ErreurValeur", "mettre_a_jour attend des paires de taille 2");
                                }
                                if !d.borrow_mut().insert(pair[0].clone(), pair[1].clone()) {
                                    return self.err("ErreurType", "clé non hachable");
                                }
                            }
                        }
                    }
                }
                for (k, v) in kwargs {
                    d.borrow_mut().insert(Value::str(k.clone()), v.clone());
                }
                Ok(Value::None)
            }
            "extraire" | "pop" | "retirer" => {
                let Some(k) = args.get(0) else { return self.err("ErreurType", "extraire attend une clé") };
                let Some(key) = key_of(k) else { return self.err("ErreurType", "clé non hachable") };
                let removed = d.borrow_mut().remove(&key);
                match removed {
                    Some(v) => Ok(v),
                    None => {
                        if let Some(dv) = args.get(1) {
                            Ok(dv.clone())
                        } else {
                            let ks = self.to_display(k, true)?;
                            self.err("ErreurCle", ks)
                        }
                    }
                }
            }
            "vider" | "clear" => {
                d.borrow_mut().clear();
                Ok(Value::None)
            }
            "copier" | "copy" => {
                let out = dict_rc();
                for (k, v) in d.borrow().entries.clone() {
                    out.borrow_mut().insert(k, v);
                }
                Ok(Value::Dict(out))
            }
            "definir_defaut" | "setdefault" | "defini" | "obtenir_ou_creer" | "extraire_defaut" => {
                let Some(k) = args.get(0) else { return self.err("ErreurType", "definir_defaut attend une clé") };
                let Some(key) = key_of(k) else { return self.err("ErreurType", "clé non hachable") };
                let existing = d.borrow().get(&key).cloned();
                match existing {
                    Some(v) => Ok(v),
                    None => {
                        let def = args.get(1).cloned().unwrap_or(Value::None);
                        d.borrow_mut().insert(k.clone(), def.clone());
                        Ok(def)
                    }
                }
            }
            _ => self.err("ErreurAttribut", format!("le dictionnaire n'a pas de méthode « {} »", name)),
        }
    }

    fn file_method(&mut self, f: &Rc<RefCell<FileObj>>, name: &str, args: &[Value]) -> Result<Value, Value> {
        match name {
            "lire" | "read" => {
                let mut b = f.borrow_mut();
                if b.closed {
                    return self.err("ErreurValeur", "lecture sur un fichier fermé");
                }
                let len = b.content.len();
                let pos = b.pos.min(len);
                if args.is_empty() {
                    let out = b.content[pos..].to_string();
                    b.pos = len;
                    return Ok(Value::str(out));
                }
                let count = match args.get(0) {
                    Some(Value::Int(n)) => (*n).max(0) as usize,
                    _ => len.saturating_sub(pos),
                };
                let rest = &b.content[pos..];
                let mut adv = 0usize;
                let mut taken = 0usize;
                for ch in rest.chars() {
                    if taken >= count {
                        break;
                    }
                    adv += ch.len_utf8();
                    taken += 1;
                }
                let out = rest[..adv].to_string();
                b.pos = pos + adv;
                Ok(Value::str(out))
            }
            "lire_ligne" | "readline" => {
                let mut b = f.borrow_mut();
                if b.closed {
                    return self.err("ErreurValeur", "lecture sur un fichier fermé");
                }
                let len = b.content.len();
                let pos = b.pos.min(len);
                if pos >= len {
                    return Ok(Value::str(""));
                }
                let rest = &b.content[pos..];
                match rest.find('\n') {
                    Some(i) => {
                        let line = rest[..=i].to_string();
                        b.pos = pos + i + 1;
                        Ok(Value::str(line))
                    }
                    None => {
                        let line = rest.to_string();
                        b.pos = len;
                        Ok(Value::str(line))
                    }
                }
            }
            "ecrire" | "write" => {
                let text = match args.get(0) {
                    Some(v) => self.to_display(v, false)?,
                    None => return self.err("ErreurType", "ecrire attend une chaîne"),
                };
                let mut b = f.borrow_mut();
                if b.closed {
                    return self.err("ErreurValeur", "écriture sur un fichier fermé");
                }
                match &mut b.writer {
                    Some(w) => {
                        let _ = w.write_all(text.as_bytes());
                        let _ = w.flush();
                        Ok(Value::Int(text.len() as i64))
                    }
                    None => self.err("ErreurValeur", "le fichier n'est pas ouvert en écriture"),
                }
            }
            "fermer" | "close" => {
                let mut b = f.borrow_mut();
                b.writer.take();
                b.closed = true;
                Ok(Value::None)
            }
            "lire_lignes" | "lignes" | "lines" => {
                let b = f.borrow();
                if b.closed {
                    return self.err("ErreurValeur", "lecture sur un fichier fermé");
                }
                let pos = b.pos.min(b.content.len());
                let rest = &b.content[pos..];
                Ok(list_val(rest.lines().map(|l| Value::str(l.to_string())).collect()))
            }
            _ => self.err("ErreurAttribut", format!("le fichier n'a pas de méthode « {} »", name)),
        }
    }
}

fn key_to_value(k: &Key) -> Value {
    match k {
        Key::None => Value::None,
        Key::Int(n) => Value::Int(*n),
        Key::Float(bits) => Value::Float(f64::from_bits(*bits)),
        Key::Str(s) => Value::Str(s.clone()),
        Key::Tuple(items) => tuple_val(items.iter().map(key_to_value).collect()),
        Key::FrozenSet(items) => {
            let d = dict_rc_frozen();
            for it in items {
                d.borrow_mut().get_or_insert_empty(key_to_value(it));
            }
            Value::Set(d)
        }
    }
}

fn find_sub(hay: &str, sub: &str, from_char: usize, rfind: bool) -> Option<usize> {
    let hay_chars: Vec<char> = hay.chars().collect();
    let sub_chars: Vec<char> = sub.chars().collect();
    if sub_chars.is_empty() {
        return Some(from_char.min(hay_chars.len()));
    }
    if sub_chars.len() > hay_chars.len() {
        return None;
    }
    let start = from_char.min(hay_chars.len());
    let mut result = None;
    let mut i = start;
    while i + sub_chars.len() <= hay_chars.len() {
        if hay_chars[i..i + sub_chars.len()] == sub_chars[..] {
            result = Some(i);
            if !rfind {
                return result;
            }
        }
        i += 1;
    }
    result
}

fn count_sub(hay: &str, sub: &str) -> usize {
    if sub.is_empty() {
        return hay.chars().count() + 1;
    }
    let hay_chars: Vec<char> = hay.chars().collect();
    let sub_chars: Vec<char> = sub.chars().collect();
    let mut n = 0;
    let mut i = 0;
    while i + sub_chars.len() <= hay_chars.len() {
        if hay_chars[i..i + sub_chars.len()] == sub_chars[..] {
            n += 1;
            i += sub_chars.len();
        } else {
            i += 1;
        }
    }
    n
}

fn pad_text(text: &str, width: usize, fill: char, align: char) -> String {
    let len = text.chars().count();
    if len >= width {
        return text.to_string();
    }
    let pad = width - len;
    let (left, right) = match align {
        '<' => (0, pad),
        '>' => (pad, 0),
        _ => (pad / 2, pad - pad / 2),
    };
    let mut out = String::new();
    for _ in 0..left {
        out.push(fill);
    }
    out.push_str(text);
    for _ in 0..right {
        out.push(fill);
    }
    out
}

