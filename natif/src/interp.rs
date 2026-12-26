//! Interpréteur natif Frython : exécution de l'arbre syntaxique.

use crate::ast::*;
use crate::parser::parse_source;
use crate::value::*;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub enum Flow {
    Normal,
    Return(Value),
    Yield(Value),
    Break,
    Continue,
}

pub enum Num {
    I(i64),
    F(f64),
}

pub enum GenOutcome {
    Yielded(Value),
    Returned(Value),
}

pub struct Interpreter {
    pub globals: EnvRef,
    pub call_stack: Vec<Rc<str>>,
    pub self_stack: Vec<(Value, Rc<Class>)>,
    pub current_file: String,
    pub args: Vec<String>,
    pub start_time: Instant,
    pub rng_state: u64,
    pub recursion_limit: usize,
    pub fast: bool,
    pub fast_globals: std::collections::HashMap<String, usize>,
    pub gslots: Vec<Value>,
    pub frames: Vec<Vec<Value>>,
    pub frame_pool: Vec<Vec<Value>>,
    pub vstack: Vec<Value>,
    pub vm_bases: Vec<usize>,
    pub mode_stack: Vec<u8>,
    pub builtin_env: EnvRef,
    pub loaded_modules: std::collections::HashMap<String, Value>,
    pub regex_cache: std::collections::HashMap<String, Rc<crate::regex::Regex>>,
}

pub const BUILTINS: &[&str] = &[
    "afficher", "print", "saisir", "input", "longueur", "len", "intervalle", "range", "liste",
    "list", "tuple", "dictionnaire", "dict", "ensemble", "set", "chaine", "str", "repr", "entier",
    "int", "decimal", "float", "booleen", "bool", "type", "enumerer", "enumerate", "zipper", "zip",
    "mapper", "map", "filtrer", "filter", "trier", "sorted", "inverser", "reversed", "somme", "sum",
    "maximum", "max", "minimum", "min", "absolu", "abs", "arrondir", "round", "tous", "all",
    "aucun", "any", "certains", "suivant", "next", "iter", "iterer", "ouvrir", "open", "aide",
    "help", "sortir", "exit", "quitter", "puissance", "pow", "divmod", "caractere", "chr",
    "ordinal", "ord", "super", "estinstance", "isinstance", "identite", "eval", "évaluer", "exec",
    "exécuter", "format", "formater",
];

/// Noms français et alias anglais des fonctions intégrées ajoutées.
pub const BUILTINS_EXT: &[&str] = &[
    "hexadecimal", "hex", "binaire", "bin", "octal", "oct", "appelable", "callable",
    "repertoire", "dir", "variables_globales", "globals", "variables_locales", "locals",
    "a_attribut", "hasattr", "obtenir_attribut", "getattr", "definir_attribut", "setattr",
    "supprimer_attribut", "delattr", "identifiant", "id", "hacher", "hash",
    "sous_classe", "est_sous_classe", "issubclass", "est_instance", "instance_de",
    "octets", "bytes", "tableau_octets", "bytearray", "tableau", "complexe", "complex",
    "vue_memoire", "memoryview", "objet", "object", "propriete", "property",
    "methode_statique", "staticmethod", "statique", "methode_classe", "classmethod", "classique",
    "fige", "ensemble_fige", "frozenset", "tranche", "slice", "point_arret", "breakpoint",
    "en_ascii", "ascii", "compiler", "compile", "iterer_async", "aiter", "prochain_async",
    "anext", "suivant_async", "prochain", "representation", "division_modulo",
    "evaluer", "executer", "variables",
];

pub const ERROR_NAMES: &[&str] = &[
    "Erreur", "Exception", "ErreurValeur", "ValueError", "ErreurType", "TypeError", "ErreurNom",
    "NameError", "ErreurIndex", "IndexError", "ErreurCle", "KeyError", "ErreurDivisionZero",
    "ZeroDivisionError", "ErreurFichier", "FileNotFoundError", "ErreurPermission",
    "PermissionError", "ErreurAttribut", "AttributeError", "ErreurRecursion", "RecursionError",
    "ErreurSyntaxe", "SyntaxError", "ErreurAssertion", "AssertionError", "ErreurImport",
    "ImportError", "ModuleNotFoundError", "ErreurDebordement", "OverflowError", "ErreurArret",
    "StopIteration", "ErreurFinFichier", "EOFError", "InterruptionClavier", "KeyboardInterrupt",
    "ErreurOS", "OSError", "IOError", "ErreurRuntime", "RuntimeError", "ErreurTimeout",
    "TimeoutError", "ErreurUnicode", "UnicodeError",
];

/// Crée une classe d'erreur prédéfinie (ou son parent).
fn classe_erreur(kind: &'static str, base: Option<&Rc<Class>>) -> Rc<Class> {
    Rc::new(Class {
        name: Rc::from(kind),
        bases: base.into_iter().cloned().collect(),
        methods: FxMap::default(),
        attrs: FxMap::default(),
        is_error: true,
    })
}

fn bases_erreur_canonique(canon: &str) -> Vec<String> {
    if canon == "Erreur" {
        Vec::new()
    } else {
        vec![canon.to_string(), "Erreur".to_string()]
    }
}

/// Noms des classes parentes d'une classe d'erreur (hors elle-même).
fn noms_bases_erreur(cls: &Rc<Class>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut stack: Vec<Rc<Class>> = cls.bases.clone();
    while let Some(b) = stack.pop() {
        if b.is_error {
            let nom = b.name.to_string();
            if !out.contains(&nom) {
                out.push(nom);
            }
        }
        stack.extend(b.bases.clone());
    }
    out
}

impl Interpreter {
    pub fn new() -> Self {
        // Les erreurs prédéfinies sont de vraies classes : on peut en hériter
        // pour créer ses propres erreurs (classe ErreurConfig(Erreur): ...).
        let racine = classe_erreur("Erreur", None);
        let mut classes_erreur: std::collections::HashMap<&'static str, Rc<Class>> =
            std::collections::HashMap::new();
        classes_erreur.insert("Erreur", racine.clone());
        for kind in ERROR_KINDS {
            classes_erreur.insert(kind, classe_erreur(kind, Some(&racine)));
        }
        let valeur_builtin = |name: &str| -> Value {
            match canonical_error(name) {
                Some(canon) => Value::Class(
                    classes_erreur.get(canon).cloned().unwrap_or_else(|| racine.clone()),
                ),
                None => Value::Builtin(Rc::new(name.into())),
            }
        };
        let builtin_env = Env::new(None);
        {
            let mut b = builtin_env.borrow_mut();
            for name in BUILTINS.iter().chain(BUILTINS_EXT.iter()).chain(ERROR_NAMES.iter()) {
                b.vars.insert(Rc::from(*name), valeur_builtin(name));
            }
        }
        let globals = Env::new(None);
        {
            let mut g = globals.borrow_mut();
            for name in BUILTINS.iter().chain(BUILTINS_EXT.iter()).chain(ERROR_NAMES.iter()) {
                g.vars.insert(Rc::from(*name), valeur_builtin(name));
            }
        }
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e3779b97f4a7c15)
            | 1;
        Interpreter {
            globals,
            call_stack: Vec::new(),
            self_stack: Vec::new(),
            current_file: "<stdin>".to_string(),
            args: Vec::new(),
            start_time: Instant::now(),
            rng_state: seed.wrapping_mul(0x2545F4914F6CDD1D) | 1,
            recursion_limit: 800,
            fast: false,
            fast_globals: std::collections::HashMap::new(),
            gslots: Vec::new(),
            frames: Vec::new(),
            frame_pool: Vec::new(),
            vstack: Vec::with_capacity(64),
            vm_bases: Vec::new(),
            mode_stack: Vec::new(),
            builtin_env,
            loaded_modules: std::collections::HashMap::new(),
            regex_cache: std::collections::HashMap::new(),
        }
    }

    pub(crate) fn trace_strings(&self) -> Vec<String> {
        self.call_stack.iter().map(|s| s.to_string()).collect()
    }

    pub fn make_exc(&self, kind: &str, msg: impl Into<String>) -> Value {
        let canon = canonical_error(kind).unwrap_or(kind);
        Value::Exc(Rc::new(Exception {
            kind: canon.to_string(),
            message: msg.into(),
            trace: self.trace_strings(),
            bases: bases_erreur_canonique(canon),
        }))
    }

    pub fn err<T>(&self, kind: &str, msg: impl Into<String>) -> Result<T, Value> {
        Err(self.make_exc(kind, msg))
    }

    fn type_err_bin(&self, op: &str, a: &Value, b: &Value) -> Result<Value, Value> {
        self.err(
            "ErreurType",
            format!("opérateur « {} » non pris en charge entre « {} » et « {} »", op, a.type_name(), b.type_name()),
        )
    }

    pub fn run(&mut self, source: &str, filename: &str) -> Result<(), String> {
        self.current_file = filename.to_string();
        let stmts = parse_source(source)
            .map_err(|e| crate::diagnostic::formater_source(source, filename, &e))?;
        let globals = self.globals.clone();
        let result = if crate::resolver::can_use_fast(&stmts) {
            let resolved = crate::resolver::resolve_module(stmts);
            self.fast = true;
            self.fast_globals = resolved.global_map.clone();
            let base = resolved.globals.len();
            self.gslots = resolved.globals;
            self.frames.clear();
            let int_script = crate::intvm::compile_script(&resolved.stmts, &resolved.global_map)
                .filter(|s| crate::intvm::script_applicable(self, s));
            if let Some(script) = int_script {
                crate::intvm::run_script(self, &script).map(|_| Flow::Normal)
            } else if let Some(code) = crate::vm::compile_module(&resolved.stmts, base, &resolved.global_map) {
                self.gslots.resize(base + code.n_globals_extra, Value::None);
                self.run_vm(&code, &globals)
            } else {
                self.exec_block(&resolved.stmts, &globals)
            }
        } else {
            self.fast = false;
            self.exec_block(&stmts, &globals)
        };
        match result {
            Ok(_) => Ok(()),
            Err(exc) => Err(self.format_exception_source(&exc, Some(source), Some(filename))),
        }
    }

    pub fn eval_env_for(&mut self, globals_arg: Option<&Value>, locals_arg: Option<&Value>) -> Result<EnvRef, Value> {
        let env = Env::new(Some(self.globals.clone()));
        if self.fast {
            let mut e = env.borrow_mut();
            for (name, &i) in self.fast_globals.iter() {
                if let Some(v) = self.gslots.get(i) {
                    e.vars.insert(Rc::from(name.as_str()), v.clone());
                }
            }
        }
        let load_dict = |arg: Option<&Value>| -> Result<(), Value> {
            if let Some(Value::Dict(d)) = arg {
                let entries = d.borrow().entries.clone();
                let mut e = env.borrow_mut();
                for (k, v) in entries {
                    if let Value::Str(s) = k {
                        e.vars.insert(Rc::from(&**s), v);
                    }
                }
            } else if let Some(other) = arg {
                if !matches!(other, Value::None) {
                    return self.err("ErreurType", "eval/exec attend un dictionnaire pour l'environnement");
                }
            }
            Ok(())
        };
        load_dict(globals_arg)?;
        if locals_arg.is_some() {
            load_dict(locals_arg)?;
        }
        Ok(env)
    }

    pub fn sync_eval_env(&mut self, env: &EnvRef, globals_arg: Option<&Value>, locals_arg: Option<&Value>) {
        let vars = env.borrow().vars.clone();
        let store_dict = |arg: Option<&Value>| {
            if let Some(Value::Dict(d)) = arg {
                let mut b = d.borrow_mut();
                for (k, v) in vars.iter() {
                    b.insert(Value::str(k.to_string()), v.clone());
                }
            }
        };
        let provided = matches!(globals_arg, Some(Value::Dict(_))) || matches!(locals_arg, Some(Value::Dict(_)));
        store_dict(globals_arg);
        if locals_arg.is_some() {
            store_dict(locals_arg);
        }
        if !provided {
            for (k, v) in vars.into_iter() {
                if self.fast {
                    if let Some(&i) = self.fast_globals.get(k.as_ref()) {
                        if i < self.gslots.len() {
                            self.gslots[i] = v.clone();
                        }
                    }
                }
                self.globals.borrow_mut().set(&k, v);
            }
        }
    }

    pub(crate) fn set_binding(&mut self, env: &EnvRef, name: &str, val: Value) {
        if self.fast {
            if let Some(&i) = self.fast_globals.get(name) {
                if i < self.gslots.len() {
                    self.gslots[i] = val;
                    return;
                }
            }
        }
        env.borrow_mut().set(name, val);
    }

    // ------------------------------------------------------------------
    // Modules et paquets
    // ------------------------------------------------------------------

    /// Charge un module natif ou un module/paquet Frython.
    pub fn load_module_value(&mut self, name: &str) -> Result<Value, Value> {
        if let Ok(canon) = self.resolve_module(name) {
            return Ok(Value::Module(Rc::new(canon.into())));
        }
        self.load_user_module(name)
    }

    pub fn module_roots(&self) -> Vec<PathBuf> {
        let mut roots = Vec::new();
        let p = Path::new(&self.current_file);
        if let Some(d) = p.parent() {
            if !d.as_os_str().is_empty() {
                roots.push(d.to_path_buf());
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            if let Some(d) = p.parent() {
                if !d.as_os_str().is_empty() {
                    roots.push(d.join("bibliotheque"));
                }
            }
            roots.push(cwd.join("bibliotheque"));
            roots.push(cwd);
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(d) = exe.parent() {
                roots.push(d.join("bibliotheque"));
                roots.push(d.join("paquets"));
            }
        }
        if let Ok(fp) = std::env::var("FRYTHONPATH") {
            for part in std::env::split_paths(&fp) {
                if !part.as_os_str().is_empty() {
                    roots.push(part);
                }
            }
        }
        if let Ok(fp) = std::env::var("PYTHONPATH") {
            for part in std::env::split_paths(&fp) {
                if !part.as_os_str().is_empty() {
                    roots.push(part);
                }
            }
        }
        // Paquets Python purs installés localement (site-packages / dist-packages).
        let mut py_bases: Vec<PathBuf> = Vec::new();
        if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
            if !home.is_empty() {
                roots.push(PathBuf::from(&home).join(".frython").join("paquets"));
                py_bases.push(PathBuf::from(&home).join("AppData").join("Local").join("Programs").join("Python"));
                py_bases.push(PathBuf::from(&home).join("AppData").join("Roaming").join("Python"));
                py_bases.push(PathBuf::from(&home).join(".local").join("lib"));
            }
        }
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            if !local.is_empty() {
                py_bases.push(PathBuf::from(&local).join("Programs").join("Python"));
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            if !appdata.is_empty() {
                py_bases.push(PathBuf::from(&appdata).join("Python"));
            }
        }
        py_bases.push(PathBuf::from("C:\\Python"));
        for base in py_bases {
            if let Ok(rd) = std::fs::read_dir(&base) {
                for ent in rd.flatten() {
                    let p = ent.path();
                    if p.is_dir() {
                        for sub in [p.join("Lib").join("site-packages"), p.join("Lib").join("dist-packages"), p.join("site-packages")] {
                            if sub.is_dir() {
                                roots.push(sub);
                            }
                        }
                        if p.file_name().and_then(|n| n.to_str()).map(|n| n.starts_with("Python") && n.len() > 6).unwrap_or(false) {
                            let sub = p.join("site-packages");
                            if sub.is_dir() {
                                roots.push(sub);
                            }
                        }
                    }
                }
            }
        }
        roots
    }

    fn load_user_module(&mut self, full: &str) -> Result<Value, Value> {
        if let Some(v) = self.loaded_modules.get(full) {
            return Ok(v.clone());
        }
        let parts: Vec<&str> = full.split('.').collect();
        if parts.is_empty() || parts.iter().any(|p| p.is_empty()) {
            return self.err("ErreurImport", format!("nom de module invalide « {} »", full));
        }
        if parts.len() > 1 {
            let parent_name = parts[..parts.len() - 1].join(".");
            let parent = self.load_user_module(&parent_name)?;
            let Value::UserModule(pm) = parent else {
                return self.err("ErreurImport", format!("« {} » n'est pas un paquet", parent_name));
            };
            let Some(pdir) = pm.package_dir.clone() else {
                return self.err("ErreurImport", format!("le module « {} » n'est pas un paquet", parent_name));
            };
            let name = parts[parts.len() - 1];
            let base = PathBuf::from(&pdir);
            for ext in ["fy", "py"] {
                let f = base.join(format!("{}.{}", name, ext));
                if f.is_file() {
                    let mv = self.execute_module_file(full, &f, None)?;
                    pm.env.borrow_mut().set(name, mv.clone());
                    return Ok(mv);
                }
            }
            let dir = base.join(name);
            for init_name in ["__init__.fy", "__init__.py"] {
                let init = dir.join(init_name);
                if init.is_file() {
                    let mv = self.execute_module_file(full, &init, Some(dir))?;
                    pm.env.borrow_mut().set(name, mv.clone());
                    return Ok(mv);
                }
            }
            // Paquet d'un seul fichier installé par fryfri : <nom>/<nom>.fy
            let principal = dir.join(format!("{}.fy", name));
            if principal.is_file() {
                let mv = self.execute_module_file(full, &principal, Some(dir))?;
                pm.env.borrow_mut().set(name, mv.clone());
                return Ok(mv);
            }
            if dir.is_dir() {
                // Paquet namespace (dossier sans __init__).
                let mv = self.namespace_module(full, &dir);
                pm.env.borrow_mut().set(name, mv.clone());
                return Ok(mv);
            }
            return self.err("ErreurImport", format!("sous-module « {} » introuvable dans le paquet « {} »", name, parent_name));
        }
        for root in self.module_roots() {
            for ext in ["fy", "py"] {
                let f = root.join(format!("{}.{}", parts[0], ext));
                if f.is_file() {
                    return self.execute_module_file(full, &f, None);
                }
            }
            let dir = root.join(parts[0]);
            for init_name in ["__init__.fy", "__init__.py"] {
                let init = dir.join(init_name);
                if init.is_file() {
                    return self.execute_module_file(full, &init, Some(dir));
                }
            }
            // Paquet installé par fryfri : dossier <nom>/<nom>.fy
            let principal = dir.join(format!("{}.fy", parts[0]));
            if principal.is_file() {
                return self.execute_module_file(full, &principal, Some(dir));
            }
            if dir.is_dir() {
                return Ok(self.namespace_module(full, &dir));
            }
        }
        self.err(
            "ErreurImport",
            format!("module « {} » introuvable (chemins : dossier du script, dossier courant, FRYTHONPATH, ~/.frython/paquets, bibliotheque)", full),
        )
    }

    fn namespace_module(&mut self, full_name: &str, dir: &Path) -> Value {
        if let Some(v) = self.loaded_modules.get(full_name) {
            return v.clone();
        }
        let env = Env::new(Some(self.builtin_env.clone()));
        env.borrow_mut().set("__name__", Value::str(full_name));
        env.borrow_mut().set("__file__", Value::str(dir.to_string_lossy().to_string()));
        env.borrow_mut().set("__path__", list_val(vec![Value::str(dir.to_string_lossy().to_string())]));
        let um = Rc::new(UserModule {
            name: full_name.to_string(),
            env,
            package_dir: Some(dir.to_string_lossy().to_string()),
        });
        let mv = Value::UserModule(um);
        self.loaded_modules.insert(full_name.to_string(), mv.clone());
        mv
    }

    fn execute_module_file(&mut self, full_name: &str, path: &Path, package_dir: Option<PathBuf>) -> Result<Value, Value> {
        let src = std::fs::read_to_string(path).map_err(|e| {
            self.make_exc("ErreurImport", format!("impossible de lire le module « {} » : {}", path.display(), e))
        })?;
        let pkg_str = package_dir.as_ref().map(|p| p.to_string_lossy().to_string());
        let path_str = path.to_string_lossy().to_string();
        let stmts = parse_source(&src).map_err(|e| {
            let detail = crate::diagnostic::formater_source(&src, &path_str, &e);
            self.make_exc("ErreurSyntaxe", detail)
        })?;
        let mod_env = Env::new(Some(self.builtin_env.clone()));
        let um = Rc::new(UserModule {
            name: full_name.to_string(),
            env: mod_env.clone(),
            package_dir: pkg_str.clone(),
        });
        let mv = Value::UserModule(um);
        mod_env.borrow_mut().set("__name__", Value::str(full_name));
        mod_env.borrow_mut().set("__file__", Value::str(path_str.clone()));
        if let Some(p) = &pkg_str {
            mod_env.borrow_mut().set("__paquet__", Value::str(p.clone()));
        }
        self.loaded_modules.insert(full_name.to_string(), mv.clone());
        let saved_fast = self.fast;
        let saved_file = std::mem::replace(&mut self.current_file, path_str);
        self.fast = false;
        let res = self.exec_block(&stmts, &mod_env);
        self.fast = saved_fast;
        self.current_file = saved_file;
        match res {
            Ok(_) => Ok(mv),
            Err(exc) => {
                self.loaded_modules.remove(full_name);
                Err(exc)
            }
        }
    }

    /// Formate une exception avec, si disponible, le source et le nom du fichier
    /// pour afficher l'extrait de code et un conseil.
    pub fn format_exception_source(
        &self,
        v: &Value,
        source: Option<&str>,
        nom: Option<&str>,
    ) -> String {
        match v {
            Value::Exc(e) => {
                if e.kind == "ErreurSyntaxe" && e.message.starts_with("Erreur de syntaxe —") {
                    return e.message.clone();
                }
                let fichier = nom.unwrap_or(&self.current_file);
                crate::diagnostic::formater_execution(
                    fichier,
                    source,
                    &e.kind,
                    &e.message,
                    &e.trace,
                )
            }
            other => format!("Erreur : objet de type « {} »", other.type_name()),
        }
    }

    pub fn exec_block(&mut self, stmts: &[Stmt], env: &EnvRef) -> Result<Flow, Value> {
        for s in stmts {
            match self.exec_stmt(s, env)? {
                Flow::Normal => {}
                f => return Ok(f),
            }
        }
        Ok(Flow::Normal)
    }

    pub(crate) fn exec_stmt(&mut self, stmt: &Stmt, env: &EnvRef) -> Result<Flow, Value> {
        match stmt {
            Stmt::Expr(e) => {
                self.eval(e, env)?;
                Ok(Flow::Normal)
            }
            Stmt::Assign(targets, rhs) => {
                let val = self.eval(rhs, env)?;
                for t in targets {
                    self.assign_target(t, val.clone(), env)?;
                }
                Ok(Flow::Normal)
            }
            Stmt::AugAssign(target, op, rhs) => {
                let current = self.load_target(target, env)?;
                let rval = self.eval(rhs, env)?;
                let newval = self.apply_binop(*op, current, rval)?;
                self.assign_target(target, newval, env)?;
                Ok(Flow::Normal)
            }
            Stmt::If(cond, body, otherwise) => {
                let c = self.eval(cond, env)?;
                if self.truthy(&c) {
                    self.exec_block(body, env)
                } else {
                    self.exec_block(otherwise, env)
                }
            }
            Stmt::While(cond, body) => {
                loop {
                    let c = self.eval(cond, env)?;
                    if !self.truthy(&c) {
                        break;
                    }
                    match self.exec_block(body, env)? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::For(target, iter, body) => {
                let itv = self.eval(iter, env)?;
                let it = self.as_iterator(&itv)?;
                loop {
                    let next = {
                        let mut b = it.borrow_mut();
                        self.iter_next(&mut b)?
                    };
                    let Some(item) = next else { break };
                    self.assign_target(target, item, env)?;
                    match self.exec_block(body, env)? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        _ => {}
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::With(items, body) => self.exec_with(items, body, env),
            Stmt::Def(d) => {
                let mut val = if (d.is_async || crate::ast::block_has_yield(&d.body)) && !d.is_fast {
                    let resolved = crate::resolver::resolve_function_locals(d);
                    match crate::vm::compile_function_code(&resolved) {
                        Some(code) => Value::Func(Rc::new(Function {
                            name: Rc::from(d.name.as_str()),
                            params: Rc::new(resolved.params.clone()),
                            body: Some(Rc::new(Vec::new())),
                            lambda_expr: None,
                            closure: env.clone(),
                            n_locals: code.n_locals,
                            is_fast: true,
                            simple_params: resolved.params.iter().all(|p| p.kind == ParamKind::Normal && p.default.is_none()),
                            is_generator: true,
                            is_async: d.is_async,
                            code: Some(code),
                            int_fn: None,
                        })),
                        None => self.make_function(d.name.clone(), &resolved.params, Some(&resolved.body), None, env.clone(), resolved.n_locals, false),
                    }
                } else {
                    self.make_function(d.name.clone(), &d.params, Some(&d.body), None, env.clone(), d.n_locals, d.is_fast)
                };
                for dec in d.decorators.iter().rev() {
                    let dv = self.eval(dec, env)?;
                    val = self.call_value(&dv, vec![val], Vec::new())?;
                }
                self.set_binding(env, &d.name, val);
                Ok(Flow::Normal)
            }
            Stmt::Return(e) => {
                let v = match e {
                    Some(e) => self.eval(e, env)?,
                    None => Value::None,
                };
                Ok(Flow::Return(v))
            }
            Stmt::Break => Ok(Flow::Break),
            Stmt::Continue => Ok(Flow::Continue),
            Stmt::Pass => Ok(Flow::Normal),
            Stmt::Global(names) => {
                let mut e = env.borrow_mut();
                for n in names {
                    e.globals.push(n.clone());
                }
                Ok(Flow::Normal)
            }
            Stmt::Nonlocal(names) => {
                let mut e = env.borrow_mut();
                for n in names {
                    e.nonlocals.push(n.clone());
                }
                Ok(Flow::Normal)
            }
            Stmt::ClassDef { name, bases, body, decorators } => {
                let mut base_classes = Vec::new();
                for b in bases {
                    let bv = self.eval(b, env)?;
                    match bv {
                        Value::Class(c) => base_classes.push(c),
                        other => return self.err("ErreurType", format!("une classe ne peut hériter que d'une classe, pas de « {} »", other.type_name())),
                    }
                }
                let class_env = Env::new(Some(env.clone()));
                self.exec_block(body, &class_env)?;
                let snapshot: Vec<(Rc<str>, Value)> = class_env
                    .borrow()
                    .vars
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                let mut methods: FxMap<Rc<str>, Value> = FxMap::default();
                let mut attrs: FxMap<Rc<str>, Value> = FxMap::default();
                for (k, v) in snapshot {
                    if matches!(v, Value::Func(_) | Value::Builtin(_) | Value::Bound(_) | Value::Method(_) | Value::Property(_) | Value::StaticMethod(_) | Value::ClassMethod(_)) {
                        methods.insert(k, v);
                    } else if let Value::Str(_) = &v {
                        // chaîne de documentation : ignorée
                    } else {
                        attrs.insert(k, v);
                    }
                }
                let is_error = base_classes.iter().any(|b| b.is_error);
                let cls = Rc::new(Class {
                    name: Rc::from(name.as_str()),
                    bases: base_classes,
                    methods,
                    attrs,
                    is_error,
                });
                let mut cls_val = Value::Class(cls);
                for dec in decorators.iter().rev() {
                    let dv = self.eval(dec, env)?;
                    cls_val = self.call_value(&dv, vec![cls_val], Vec::new())?;
                }
                env.borrow_mut().set(name, cls_val);
                Ok(Flow::Normal)
            }
            Stmt::Import(items) => {
                for (module, alias) in items {
                    let mv = self.load_module_value(module)?;
                    if let Some(a) = alias {
                        self.set_binding(env, a, mv);
                    } else {
                        let top = module.split('.').next().unwrap_or(module);
                        if top == module {
                            self.set_binding(env, top, mv);
                        } else {
                            let topv = self.loaded_modules.get(top).cloned().unwrap_or(mv);
                            self.set_binding(env, top, topv);
                        }
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::FromImport { module, names } => {
                let modv = self.load_module_value(module)?;
                for (n, alias) in names {
                    if n == "*" {
                        match &modv {
                            Value::UserModule(m) => {
                                let vars: Vec<(Rc<str>, Value)> = m.env.borrow().vars.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                                for (k, v) in vars {
                                    if !k.starts_with('_') {
                                        self.set_binding(env, &k, v);
                                    }
                                }
                            }
                            _ => return self.err("ErreurImport", "importation « * » indisponible pour ce module natif"),
                        }
                        continue;
                    }
                    let v = match self.get_attr(&modv, n) {
                        Ok(v) => v,
                        Err(attr_err) => {
                            let sous_module = match &modv {
                                Value::UserModule(m) if m.package_dir.is_some() => Some(format!("{}.{}", module, n)),
                                _ => None,
                            };
                            match sous_module {
                                Some(full) => match self.load_user_module(&full) {
                                    Ok(v) => v,
                                    Err(_) => return Err(attr_err),
                                },
                                None => return Err(attr_err),
                            }
                        }
                    };
                    let bind = alias.clone().unwrap_or_else(|| n.clone());
                    self.set_binding(env, &bind, v);
                }
                Ok(Flow::Normal)
            }
            Stmt::Try { body, handlers, finally } => {
                let result = match self.exec_block(body, env) {
                    Ok(f) => Ok(f),
                    Err(exc) => self.handle_exception(exc, handlers, env),
                };
                if let Some(fin) = finally {
                    match self.exec_block(fin, env) {
                        Ok(Flow::Normal) => {}
                        Ok(other) => return Ok(other),
                        Err(e) => return Err(e),
                    }
                }
                result
            }
            Stmt::Raise(e) => {
                let exc = match e {
                    None => Rc::new(Exception { kind: "Erreur".into(), message: String::new(), trace: self.trace_strings(), bases: Vec::new() }),
                    Some(expr) => {
                        let v = self.eval(expr, env)?;
                        match v {
                            Value::Exc(e) => return Err(Value::Exc(e)),
                            Value::Builtin(name) => match canonical_error(&name) {
                                Some(canon) => Rc::new(Exception {
                                    kind: canon.to_string(),
                                    message: String::new(),
                                    trace: self.trace_strings(),
                                    bases: bases_erreur_canonique(canon),
                                }),
                                None => return self.err("ErreurType", format!("« {} » n'est pas une erreur", name)),
                            },
                            Value::Class(c) if c.is_error => Rc::new(Exception {
                                kind: c.name.to_string(),
                                message: String::new(),
                                trace: self.trace_strings(),
                                bases: noms_bases_erreur(&c),
                            }),
                            Value::Str(s) => Rc::new(Exception { kind: "Erreur".into(), message: s.to_string(), trace: self.trace_strings(), bases: Vec::new() }),
                            other => return self.err("ErreurType", format!("impossible de lever un objet de type « {} »", other.type_name())),
                        }
                    }
                };
                Err(Value::Exc(exc))
            }
            Stmt::Assert(cond, msg, line) => {
                let c = self.eval(cond, env)?;
                if !self.truthy(&c) {
                    let m = match msg {
                        Some(m) => {
                            let v = self.eval(m, env)?;
                            self.to_display(&v, false)?
                        }
                        None => "condition fausse".to_string(),
                    };
                    return Err(self.make_exc("ErreurAssertion", format!("ligne {} : {}", line, m)));
                }
                Ok(Flow::Normal)
            }
            Stmt::Delete(targets) => {
                for t in targets {
                    match t {
                        Target::Name(n) => {
                            if !Env::remove(env, n) {
                                return self.err("ErreurNom", format!("le nom « {} » n'est pas défini", n));
                            }
                        }
                        Target::Index(o, i) => {
                            let ov = self.eval(o, env)?;
                            let iv = self.eval(i, env)?;
                            self.del_index(&ov, &iv)?;
                        }
                        Target::Attr(o, name) => {
                            let ov = self.eval(o, env)?;
                            match &ov {
                                Value::Instance(inst) => {
                                    inst.fields.borrow_mut().remove(name.as_str());
                                }
                                _ => return self.err("ErreurAttribut", "suppression d'attribut impossible"),
                            }
                        }
                        Target::Local(i) => self.local_set(*i, Value::None),
                        Target::Global(i) => {
                            if *i < self.gslots.len() {
                                self.gslots[*i] = Value::None;
                            }
                        }
                        Target::Tuple(_) => return self.err("ErreurType", "suppression multiple non prise en charge"),
                    }
                }
                Ok(Flow::Normal)
            }
        }
    }

    fn handle_exception(&mut self, exc: Value, handlers: &[ExceptHandler], env: &EnvRef) -> Result<Flow, Value> {
        let Value::Exc(exc_rc) = exc.clone() else {
            return Err(exc);
        };
        for h in handlers {
            let matched = match &h.types {
                None => true,
                Some(exprs) => {
                    let mut m = false;
                    for te in exprs {
                        let tv = self.eval(te, env)?;
                        if self.type_value_matches(&tv, &exc_rc)? {
                            m = true;
                            break;
                        }
                    }
                    m
                }
            };
            if matched {
                if let Some(name) = &h.name {
                    env.borrow_mut().set(name, exc.clone());
                }
                return self.exec_block(&h.body, env);
            }
        }
        Err(exc)
    }

    fn type_value_matches(&self, tv: &Value, exc: &Exception) -> Result<bool, Value> {
        let correspond = |nom: &str| -> bool {
            exc.kind == nom || exc.bases.iter().any(|b| b == nom) || nom == "Erreur" || exc.kind == "Erreur"
        };
        match tv {
            Value::Tuple(items) => {
                for it in items.iter() {
                    if self.type_value_matches(it, exc)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Value::Builtin(name) => match canonical_error(name) {
                Some(canon) => Ok(correspond(canon)),
                None => self.err("ErreurType", format!("« {} » n'est pas un type d'erreur", name)),
            },
            Value::Class(c) => {
                if c.is_error {
                    Ok(correspond(&c.name))
                } else {
                    self.err("ErreurType", format!("« {} » n'est pas un type d'erreur", c.name))
                }
            }
            Value::Str(s) => Ok(match canonical_error(s) {
                Some(canon) => correspond(canon),
                None => {
                    let texte: &str = s;
                    texte == exc.kind.as_str()
                }
            }),
            Value::Exc(e) => Ok(e.kind == exc.kind),
            _ => Ok(false),
        }
    }

    pub fn make_function(&self, name: String, params: &[Param], body: Option<&[Stmt]>, lambda: Option<&Expr>, closure: EnvRef, n_locals: usize, is_fast: bool) -> Value {
        let simple_params = params.iter().all(|p| p.kind == ParamKind::Normal && p.default.is_none());
        let is_generator = body.map(crate::ast::block_has_yield).unwrap_or(false);
        Value::Func(Rc::new(Function {
            name: Rc::from(name.as_str()),
            params: Rc::new(params.to_vec()),
            body: body.map(|b| Rc::new(b.to_vec())),
            lambda_expr: lambda.map(|e| Rc::new(e.clone())),
            closure,
            n_locals,
            is_fast,
            simple_params,
            is_generator,
            is_async: false,
            code: None,
            int_fn: None,
        }))
    }

    /// Crée l'état suspendu d'un générateur ou d'une coroutine sans exécuter
    /// son corps. Les paramètres sont liés dans la trame locale.
    pub fn make_generator(&mut self, func: &Rc<Function>, args: &[Value], kwargs: &[(String, Value)], recv: Option<Value>) -> Result<Value, Value> {
        let some_code = func.code.clone();
        let Some(code) = some_code else {
            return self.err("ErreurRuntime", format!("le générateur « {} » n'est pas compilable dans ce contexte", func.name));
        };
        let params = &func.params;
        let mut frame = vec![Value::None; func.n_locals.max(params.len())];
        let mut pos_idx = 0usize;
        let first_normal = params.iter().position(|p| p.kind == ParamKind::Normal);
        for (i, p) in params.iter().enumerate() {
            match p.kind {
                ParamKind::VarArgs => {
                    let rest = if pos_idx < args.len() { args[pos_idx..].to_vec() } else { Vec::new() };
                    frame[i] = tuple_val(rest);
                    pos_idx = args.len();
                }
                ParamKind::KwArgs => {
                    let d = dict_rc();
                    for (k, v) in kwargs {
                        d.borrow_mut().insert(Value::str(k.clone()), v.clone());
                    }
                    frame[i] = Value::Dict(d);
                }
                ParamKind::Normal => {
                    if Some(i) == first_normal && recv.is_some() {
                        frame[i] = recv.clone().unwrap();
                        continue;
                    }
                    if let Some((_, v)) = kwargs.iter().find(|(k, _)| k == &p.name) {
                        frame[i] = v.clone();
                    } else if pos_idx < args.len() {
                        frame[i] = args[pos_idx].clone();
                        pos_idx += 1;
                    } else if let Some(d) = &p.default {
                        let global_env = self.globals.clone();
                        frame[i] = self.eval(d, &global_env)?;
                    } else {
                        return self.err("ErreurType", format!("la fonction « {} » attend l'argument « {} »", func.name, p.name));
                    }
                }
            }
        }
        if pos_idx < args.len() && !params.iter().any(|p| p.kind == ParamKind::VarArgs) {
            return self.err("ErreurType", format!("la fonction « {} » accepte au plus {} argument(s)", func.name, params.len()));
        }
        let state = GeneratorState {
            code,
            env: func.closure.clone(),
            name: func.name.clone(),
            ip: 0,
            locals: frame,
            operands: Vec::new(),
            stack_base: 0,
            started: false,
            done: false,
            is_async: func.is_async,
        };
        Ok(Value::Generator(Rc::new(RefCell::new(state))))
    }

    /// Reprend un générateur : `Yielded(v)` pour un rendement, `Returned(v)`
    /// à la fin (ou si le générateur est déjà terminé).
    pub fn resume_generator(&mut self, gen: &Rc<RefCell<GeneratorState>>, sent: Value) -> Result<GenOutcome, Value> {
        let (code, env, ip_start, frame, operands, started, gen_name) = {
            let mut g = gen.borrow_mut();
            if g.done {
                return Ok(GenOutcome::Returned(Value::None));
            }
            let started = g.started;
            let frame = if started {
                g.locals.clone()
            } else {
                g.started = true;
                std::mem::take(&mut g.locals)
            };
            let ip_start = if started { g.ip } else { 0 };
            let operands = if started { std::mem::take(&mut g.operands) } else { Vec::new() };
            (g.code.clone(), g.env.clone(), ip_start, frame, operands, started, g.name.clone())
        };
        let base = self.vstack.len();
        {
            let mut g = gen.borrow_mut();
            g.stack_base = base;
        }
        self.vstack.extend(operands);
        if started {
            self.vstack.push(sent);
        }
        self.frames.push(frame);
        self.call_stack.push(gen_name);
        let res = self.vm_loop_gen(&code, &env, gen.clone(), ip_start);
        self.call_stack.pop();
        match res {
            Ok(Flow::Yield(v)) => Ok(GenOutcome::Yielded(v)),
            Ok(Flow::Return(v)) => {
                self.frames.pop();
                self.vstack.truncate(base);
                let mut g = gen.borrow_mut();
                g.done = true;
                g.locals.clear();
                g.operands.clear();
                Ok(GenOutcome::Returned(v))
            }
            Ok(Flow::Normal) => {
                self.frames.pop();
                self.vstack.truncate(base);
                let mut g = gen.borrow_mut();
                g.done = true;
                g.locals.clear();
                g.operands.clear();
                Ok(GenOutcome::Returned(Value::None))
            }
            Ok(Flow::Break) | Ok(Flow::Continue) => {
                self.frames.pop();
                self.vstack.truncate(base);
                let mut g = gen.borrow_mut();
                g.done = true;
                Err(self.make_exc("ErreurRuntime", "flux invalide hors d'une boucle dans un générateur"))
            }
            Err(e) => {
                self.frames.pop();
                self.vstack.truncate(base);
                let mut g = gen.borrow_mut();
                g.done = true;
                g.locals.clear();
                g.operands.clear();
                Err(e)
            }
        }
    }

    pub fn drive_coroutine(&mut self, gen: &Rc<RefCell<GeneratorState>>) -> Result<Value, Value> {
        loop {
            match self.resume_generator(gen, Value::None)? {
                GenOutcome::Yielded(_) => continue,
                GenOutcome::Returned(v) => return Ok(v),
            }
        }
    }

    /// Lit une variable locale selon le mode de trame courant (pile ou dictionnaire).
    #[inline]
    pub fn local_get(&self, i: usize) -> Value {
        if let Some(&1) = self.mode_stack.last() {
            if let Some(&b) = self.vm_bases.last() {
                return self.vstack.get(b + i).cloned().unwrap_or(Value::None);
            }
        }
        self.frames.last().and_then(|f| f.get(i)).cloned().unwrap_or(Value::None)
    }

    #[inline]
    pub fn local_set(&mut self, i: usize, v: Value) {
        if let Some(&1) = self.mode_stack.last() {
            if let Some(&b) = self.vm_bases.last() {
                if b + i < self.vstack.len() {
                    self.vstack[b + i] = v;
                    return;
                }
            }
        }
        if let Some(frame) = self.frames.last_mut() {
            if i < frame.len() {
                frame[i] = v;
            }
        }
    }

    fn load_target(&mut self, t: &Target, env: &EnvRef) -> Result<Value, Value> {
        match t {
            Target::Name(n) => env
                .get(n)
                .ok_or_else(|| self.make_exc("ErreurNom", format!("le nom « {} » n'est pas défini", n))),
            Target::Local(i) => Ok(self.local_get(*i)),
            Target::Global(i) => Ok(self.gslots.get(*i).cloned().unwrap_or(Value::None)),
            Target::Index(o, i) => {
                let ov = self.eval(o, env)?;
                let iv = self.eval(i, env)?;
                self.get_index(&ov, &iv)
            }
            Target::Attr(o, name) => {
                let ov = self.eval(o, env)?;
                self.get_attr(&ov, name)
            }
            Target::Tuple(_) => self.err("ErreurType", "cible multiple invalide ici"),
        }
    }

    pub fn assign_target(&mut self, t: &Target, val: Value, env: &EnvRef) -> Result<(), Value> {
        match t {
            Target::Name(n) => {
                Env::assign(env, n, val);
                Ok(())
            }
            Target::Local(i) => {
                self.local_set(*i, val);
                Ok(())
            }
            Target::Global(i) => {
                if *i < self.gslots.len() {
                    self.gslots[*i] = val;
                }
                Ok(())
            }
            Target::Tuple(items) => {
                let vals: Vec<Value> = match &val {
                    Value::Tuple(t) => t.as_ref().clone(),
                    Value::List(l) => l.borrow().to_vec(),
                    Value::Str(s) => s.chars().map(|c| Value::str(c.to_string())).collect(),
                    other => self.collect(other)?,
                };
                if vals.len() != items.len() {
                    return self.err(
                        "ErreurValeur",
                        format!("impossible de déballer {} valeur(s) dans {} variable(s)", vals.len(), items.len()),
                    );
                }
                for (t, v) in items.iter().zip(vals.into_iter()) {
                    self.assign_target(t, v, env)?;
                }
                Ok(())
            }
            Target::Index(o, i) => {
                let ov = self.eval(o, env)?;
                let iv = self.eval(i, env)?;
                self.set_index(&ov, &iv, val)
            }
            Target::Attr(o, name) => {
                let ov = self.eval(o, env)?;
                self.set_attr(&ov, name, val)
            }
        }
    }

    // ------------------------------------------------------------------
    // Évaluation des expressions
    // ------------------------------------------------------------------

    pub fn eval(&mut self, expr: &Expr, env: &EnvRef) -> Result<Value, Value> {
        match expr {
            Expr::Int(n) => Ok(Value::Int(*n)),
            Expr::Float(f) => Ok(Value::Float(*f)),
            Expr::Str(s) => Ok(Value::str(s.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::None => Ok(Value::None),
            Expr::Ellipsis => Ok(Value::Ellipsis),
            Expr::Walrus(name, expr) => {
                let valeur = self.eval(expr, env)?;
                Env::assign(env, name, valeur.clone());
                Ok(valeur)
            }
            Expr::Name(n) => env
                .get(n)
                .ok_or_else(|| self.make_exc("ErreurNom", format!("le nom « {} » n'est pas défini", n))),
            Expr::Local(i) => Ok(self.local_get(*i)),
            Expr::Global(i) => Ok(self.gslots.get(*i).cloned().unwrap_or(Value::None)),
            Expr::List(items) => {
                let mut out = Vec::with_capacity(items.len());
                for it in items {
                    out.push(self.eval(it, env)?);
                }
                Ok(list_val(out))
            }
            Expr::Tuple(items) => {
                let mut out = Vec::with_capacity(items.len());
                for it in items {
                    out.push(self.eval(it, env)?);
                }
                Ok(tuple_val(out))
            }
            Expr::Set(items) => {
                let d = dict_rc();
                for it in items {
                    let v = self.eval(it, env)?;
                    if !d.borrow_mut().get_or_insert_empty(v.clone()) {
                        return self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", v.type_name()));
                    }
                }
                Ok(Value::Set(d))
            }
            Expr::Dict(pairs) => {
                let d = dict_rc();
                for (k, v) in pairs {
                    let kv = self.eval(k, env)?;
                    let vv = self.eval(v, env)?;
                    if !d.borrow_mut().insert(kv.clone(), vv) {
                        return self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", kv.type_name()));
                    }
                }
                Ok(Value::Dict(d))
            }
            Expr::Unary(op, e) => {
                let v = self.eval(e, env)?;
                self.apply_unary(*op, v)
            }
            Expr::Binary(op, a, b) => {
                let av = self.eval(a, env)?;
                let bv = self.eval(b, env)?;
                self.apply_binop(*op, av, bv)
            }
            Expr::BoolOp(op, a, b) => {
                let av = self.eval(a, env)?;
                match op {
                    BoolOp::And => {
                        if self.truthy(&av) {
                            self.eval(b, env)
                        } else {
                            Ok(av)
                        }
                    }
                    BoolOp::Or => {
                        if self.truthy(&av) {
                            Ok(av)
                        } else {
                            self.eval(b, env)
                        }
                    }
                }
            }
            Expr::Compare(first, ops) => {
                let mut left = self.eval(first, env)?;
                for (op, rhs_expr) in ops {
                    let right = self.eval(rhs_expr, env)?;
                    let res = self.apply_compare(*op, &left, &right)?;
                    if !res {
                        return Ok(Value::Bool(false));
                    }
                    left = right;
                }
                Ok(Value::Bool(true))
            }
            Expr::IfExp { cond, then, otherwise } => {
                let c = self.eval(cond, env)?;
                if self.truthy(&c) {
                    self.eval(then, env)
                } else {
                    self.eval(otherwise, env)
                }
            }
            Expr::Call { func, args } => {
                let f = self.eval(func, env)?;
                // Chemin rapide sans allocation pour les appels positionnels simples.
                if args.len() == 1 {
                    if let Arg::Pos(e) = &args[0] {
                        let a0 = self.eval(e, env)?;
                        return self.call_value_with_args(&f, std::slice::from_ref(&a0));
                    }
                }
                if !args.is_empty() && args.len() <= 8 && args.iter().all(|a| matches!(a, Arg::Pos(_))) {
                    let mut buf: [Value; 8] = std::array::from_fn(|_| Value::None);
                    let mut n = 0usize;
                    for a in args {
                        if let Arg::Pos(e) = a {
                            buf[n] = self.eval(e, env)?;
                            n += 1;
                        }
                    }
                    return self.call_value_with_args(&f, &buf[..n]);
                }
                let mut pos = Vec::new();
                let mut kwargs: Vec<(String, Value)> = Vec::new();
                for a in args {
                    match a {
                        Arg::Pos(e) => pos.push(self.eval(e, env)?),
                        Arg::Kw(n, e) => kwargs.push((n.clone(), self.eval(e, env)?)),
                        Arg::Star(e) => {
                            let v = self.eval(e, env)?;
                            let items = self.collect(&v)?;
                            pos.extend(items);
                        }
                        Arg::KwStar(e) => {
                            let v = self.eval(e, env)?;
                            if let Value::Dict(d) = v {
                                let entries = d.borrow().entries.clone();
                                for (k, val) in entries {
                                    let ks = self.to_display(&k, false)?;
                                    kwargs.push((ks, val));
                                }
                            } else {
                                return self.err("ErreurType", "** attend un dictionnaire");
                            }
                        }
                    }
                }
                self.call_value(&f, pos, kwargs)
            }
            Expr::Attr(obj, name) => {
                let ov = self.eval(obj, env)?;
                self.get_attr(&ov, name)
            }
            Expr::Index(obj, idx) => {
                let ov = self.eval(obj, env)?;
                let iv = self.eval(idx, env)?;
                self.get_index(&ov, &iv)
            }
            Expr::Slice(a, b, c) => {
                let f = |me: &mut Self, e: &Option<Box<Expr>>, env: &EnvRef| -> Result<Option<i64>, Value> {
                    match e {
                        None => Ok(None),
                        Some(x) => {
                            let v = me.eval(x, env)?;
                            match v {
                                Value::None => Ok(None),
                                Value::Int(n) => Ok(Some(n)),
                                Value::Bool(b) => Ok(Some(b as i64)),
                                other => me.err("ErreurType", format!("indice de tranche invalide : « {} »", other.type_name())),
                            }
                        }
                    }
                };
                Ok(Value::Slice(Rc::new(SliceV {
                    start: f(self, a, env)?,
                    stop: f(self, b, env)?,
                    step: f(self, c, env)?,
                })))
            }
            Expr::Lambda(params, body) => Ok(self.make_function("<lambda>".into(), params, None, Some(body), env.clone(), 0, false)),
            Expr::FString(parts) => {
                let mut out = String::new();
                for p in parts {
                    match p {
                        FPart::Lit(s) => out.push_str(s),
                        FPart::Val { expr, conv, spec } => {
                            let v = self.eval(expr, env)?;
                            let s = match spec {
                                Some(sp) => self.format_spec(&v, sp, *conv)?,
                                None => {
                                    let r = if *conv == Some('r') {
                                        self.to_display(&v, true)?
                                    } else {
                                        self.to_display(&v, false)?
                                    };
                                    r
                                }
                            };
                            out.push_str(&s);
                        }
                    }
                }
                Ok(Value::str(out))
            }
            Expr::Yield(_) => self.err("ErreurRuntime", "rendement hors d'une fonction génératrice"),
            Expr::Await(inner) => {
                let v = self.eval(inner, env)?;
                match v {
                    Value::Generator(g) => self.drive_coroutine(&g),
                    other => self.err("ErreurType", format!("attendre attend une coroutine, pas « {} »", other.type_name())),
                }
            }
            Expr::ListComp(body, clauses) => {
                let mut out = Vec::new();
                self.comp_list(body, clauses, 0, env, &mut out)?;
                Ok(list_val(out))
            }
            Expr::SetComp(body, clauses) => {
                let d = dict_rc();
                self.comp_set(body, clauses, 0, env, &d)?;
                Ok(Value::Set(d))
            }
            Expr::DictComp(k, v, clauses) => {
                let d = dict_rc();
                self.comp_dict(k, v, clauses, 0, env, &d)?;
                Ok(Value::Dict(d))
            }
        }
    }

    fn comp_list(&mut self, body: &Expr, clauses: &[Clause], i: usize, env: &EnvRef, out: &mut Vec<Value>) -> Result<(), Value> {
        if i == clauses.len() {
            let v = self.eval(body, env)?;
            out.push(v);
            return Ok(());
        }
        match &clauses[i] {
            Clause::For(t, iter) => {
                let itv = self.eval(iter, env)?;
                let it = self.as_iterator(&itv)?;
                let child = Env::new(Some(env.clone()));
                loop {
                    let next = {
                        let mut b = it.borrow_mut();
                        self.iter_next(&mut b)?
                    };
                    let Some(item) = next else { break };
                    self.assign_target(t, item, &child)?;
                    self.comp_list(body, clauses, i + 1, &child, out)?;
                }
                Ok(())
            }
            Clause::If(cond) => {
                let c = self.eval(cond, env)?;
                if self.truthy(&c) {
                    self.comp_list(body, clauses, i + 1, env, out)?;
                }
                Ok(())
            }
        }
    }

    fn comp_set(&mut self, body: &Expr, clauses: &[Clause], i: usize, env: &EnvRef, out: &Rc<RefCell<DictData>>) -> Result<(), Value> {
        if i == clauses.len() {
            let v = self.eval(body, env)?;
            if !out.borrow_mut().get_or_insert_empty(v.clone()) {
                return self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", v.type_name()));
            }
            return Ok(());
        }
        match &clauses[i] {
            Clause::For(t, iter) => {
                let itv = self.eval(iter, env)?;
                let it = self.as_iterator(&itv)?;
                let child = Env::new(Some(env.clone()));
                loop {
                    let next = {
                        let mut b = it.borrow_mut();
                        self.iter_next(&mut b)?
                    };
                    let Some(item) = next else { break };
                    self.assign_target(t, item, &child)?;
                    self.comp_set(body, clauses, i + 1, &child, out)?;
                }
                Ok(())
            }
            Clause::If(cond) => {
                let c = self.eval(cond, env)?;
                if self.truthy(&c) {
                    self.comp_set(body, clauses, i + 1, env, out)?;
                }
                Ok(())
            }
        }
    }

    fn comp_dict(&mut self, k: &Expr, v: &Expr, clauses: &[Clause], i: usize, env: &EnvRef, out: &Rc<RefCell<DictData>>) -> Result<(), Value> {
        if i == clauses.len() {
            let kv = self.eval(k, env)?;
            let vv = self.eval(v, env)?;
            if !out.borrow_mut().insert(kv.clone(), vv) {
                return self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", kv.type_name()));
            }
            return Ok(());
        }
        match &clauses[i] {
            Clause::For(t, iter) => {
                let itv = self.eval(iter, env)?;
                let it = self.as_iterator(&itv)?;
                let child = Env::new(Some(env.clone()));
                loop {
                    let next = {
                        let mut b = it.borrow_mut();
                        self.iter_next(&mut b)?
                    };
                    let Some(item) = next else { break };
                    self.assign_target(t, item, &child)?;
                    self.comp_dict(k, v, clauses, i + 1, &child, out)?;
                }
                Ok(())
            }
            Clause::If(cond) => {
                let c = self.eval(cond, env)?;
                if self.truthy(&c) {
                    self.comp_dict(k, v, clauses, i + 1, env, out)?;
                }
                Ok(())
            }
        }
    }

    // ------------------------------------------------------------------
    // Appels
    // ------------------------------------------------------------------

    pub fn call_value_with_args(&mut self, f: &Value, args: &[Value]) -> Result<Value, Value> {
        match f {
            Value::Func(func) => {
                if func.is_fast {
                    self.call_fast_function(func, args, &[], None)
                } else {
                    self.call_function(func, args.to_vec(), Vec::new(), None)
                }
            }
            Value::Bound(b) => {
                if b.func.is_fast {
                    self.call_fast_function(&b.func, args, &[], Some(b.recv.clone()))
                } else {
                    self.call_function(&b.func, args.to_vec(), Vec::new(), Some(b.recv.clone()))
                }
            }
            _ => self.call_value(f, args.to_vec(), Vec::new()),
        }
    }

    pub fn call_value(&mut self, f: &Value, args: Vec<Value>, kwargs: Vec<(String, Value)>) -> Result<Value, Value> {
        match f {
            Value::Func(func) => self.call_function(func, args, kwargs, None),
            Value::Bound(b) => self.call_function(&b.func, args, kwargs, Some(b.recv.clone())),
            Value::Builtin(name) => self.call_builtin(name, args, kwargs),
            Value::Method(m) => self.call_method(&m.recv, &m.name, args, kwargs),
            Value::Class(cls) => self.instantiate(cls, args, kwargs),
            other => self.err("ErreurType", format!("l'objet de type « {} » n'est pas appelable", other.type_name())),
        }
    }

    pub fn instantiate(&mut self, cls: &Rc<Class>, args: Vec<Value>, kwargs: Vec<(String, Value)>) -> Result<Value, Value> {
        if cls.is_error {
            return self.instantiate_erreur(cls, args, kwargs);
        }
        let inst = Rc::new(Instance { class: cls.clone(), fields: RefCell::new(FxMap::default()) });
        let inst_val = Value::Instance(inst);
        if let Some(m) = cls.find_method("__init__") {
            let bound = match m {
                Value::Func(f) => Value::Bound(Rc::new(BoundFn { recv: inst_val.clone(), func: f })),
                other => other,
            };
            self.call_value(&bound, args, kwargs)?;
        } else if !args.is_empty() || !kwargs.is_empty() {
            return self.err("ErreurType", format!("la classe « {} » n'accepte aucun argument", cls.name));
        }
        Ok(inst_val)
    }

    /// Construit une erreur à partir d'une classe d'erreur : `ErreurValeur("message")`
    /// ou une sous-classe personnalisée (`classe ErreurConfig(Erreur): ...`).
    fn instantiate_erreur(
        &mut self,
        cls: &Rc<Class>,
        args: Vec<Value>,
        kwargs: Vec<(String, Value)>,
    ) -> Result<Value, Value> {
        let message_defaut = kwargs
            .iter()
            .find(|(k, _)| k == "message")
            .map(|(_, v)| v.clone())
            .or_else(|| args.first().cloned());
        let mut message = match &message_defaut {
            Some(v) => self.to_display(v, false)?,
            None => String::new(),
        };
        if let Some(m) = cls.methods.get("__init__").cloned() {
            if !kwargs.is_empty() {
                return self.err(
                    "ErreurType",
                    format!("l'erreur « {} » avec __init__ n'accepte pas d'argument nommé", cls.name),
                );
            }
            let inst = Rc::new(Instance { class: cls.clone(), fields: RefCell::new(FxMap::default()) });
            let inst_val = Value::Instance(inst.clone());
            let bound = match m {
                Value::Func(f) => Value::Bound(Rc::new(BoundFn { recv: inst_val.clone(), func: f })),
                other => other,
            };
            self.call_value(&bound, args, Vec::new())?;
            let message_lu = match inst.fields.borrow().get("message").cloned() {
                Some(Value::Str(s)) => Some(s.to_string()),
                _ => None,
            };
            if let Some(m) = message_lu {
                message = m;
            }
        } else {
            if args.len() > 1 {
                return self.err(
                    "ErreurType",
                    format!(
                        "l'erreur « {} » attend un seul message, {} reçus",
                        cls.name,
                        args.len()
                    ),
                );
            }
            if let Some((k, _)) = kwargs.iter().find(|(k, _)| k != "message") {
                return self.err(
                    "ErreurType",
                    format!("l'erreur « {} » n'accepte pas d'argument nommé « {} »", cls.name, k),
                );
            }
        }
        Ok(Value::Exc(Rc::new(Exception {
            kind: cls.name.to_string(),
            message,
            trace: self.trace_strings(),
            bases: noms_bases_erreur(cls),
        })))
    }

    pub fn call_function(&mut self, func: &Rc<Function>, args: Vec<Value>, kwargs: Vec<(String, Value)>, recv: Option<Value>) -> Result<Value, Value> {
        if self.call_stack.len() >= self.recursion_limit {
            return self.err("ErreurRecursion", "profondeur maximale d'appels dépassée");
        }
        if func.is_generator {
            return self.make_generator(func, &args, &kwargs, recv);
        }
        if func.is_fast {
            return self.call_fast_function(func, &args, &kwargs, recv);
        }
        let env = Env::new(Some(func.closure.clone()));
        let params = &func.params;
        let first_normal = params.iter().position(|p| p.kind == ParamKind::Normal);
        let simple = kwargs.is_empty() && params.iter().all(|p| p.kind == ParamKind::Normal);
        if simple {
            // Chemin rapide : arguments positionnels uniquement, paramètres simples.
            let mut pos_idx = 0usize;
            let mut e = env.borrow_mut();
            for (i, p) in params.iter().enumerate() {
                if Some(i) == first_normal && recv.is_some() {
                    e.set(&p.name, recv.clone().unwrap());
                    continue;
                }
                if pos_idx < args.len() {
                    let v = args[pos_idx].clone();
                    pos_idx += 1;
                    e.set(&p.name, v);
                } else if let Some(d) = &p.default {
                    drop(e);
                    let v = self.eval(d, &env)?;
                    e = env.borrow_mut();
                    e.set(&p.name, v);
                } else {
                    return self.err(
                        "ErreurType",
                        format!("la fonction « {} » attend l'argument « {} »", func.name, p.name),
                    );
                }
            }
            drop(e);
            if pos_idx < args.len() {
                return self.err(
                    "ErreurType",
                    format!(
                        "la fonction « {} » accepte au plus {} argument(s), {} reçu(s)",
                        func.name,
                        params.len(),
                        args.len()
                    ),
                );
            }
        } else {
        let mut pos_idx = 0usize;
        let mut used_kw: Vec<String> = Vec::new();
        let mut varargs_param: Option<&Param> = None;
        let mut kwargs_param: Option<&Param> = None;
        for (i, p) in params.iter().enumerate() {
            match p.kind {
                ParamKind::VarArgs => {
                    varargs_param = Some(p);
                }
                ParamKind::KwArgs => {
                    kwargs_param = Some(p);
                }
                ParamKind::Normal => {
                    if Some(i) == first_normal && recv.is_some() {
                        env.borrow_mut().set(&p.name, recv.clone().unwrap());
                        continue;
                    }
                    let mut val: Option<Value> = None;
                    if let Some(pos) = kwargs.iter().position(|(k, _)| k == &p.name) {
                        val = Some(kwargs[pos].1.clone());
                        used_kw.push(p.name.clone());
                    } else if pos_idx < args.len() {
                        val = Some(args[pos_idx].clone());
                        pos_idx += 1;
                    } else if let Some(d) = &p.default {
                        val = Some(self.eval(d, &env)?);
                    }
                    match val {
                        Some(v) => {
                            env.borrow_mut().set(&p.name, v);
                        }
                        None => {
                            return self.err(
                                "ErreurType",
                                format!("la fonction « {} » attend l'argument « {} »", func.name, p.name),
                            )
                        }
                    }
                }
            }
        }
        if pos_idx < args.len() {
            if let Some(vp) = varargs_param {
                let rest: Vec<Value> = args[pos_idx..].to_vec();
                env.borrow_mut().set(&vp.name, tuple_val(rest));
            } else {
                return self.err(
                    "ErreurType",
                    format!(
                        "la fonction « {} » accepte au plus {} argument(s), {} reçu(s)",
                        func.name,
                        pos_idx,
                        args.len()
                    ),
                );
            }
        } else if let Some(vp) = varargs_param {
            env.borrow_mut().set(&vp.name, tuple_val(Vec::new()));
        }
        let mut extra_kw: Vec<(String, Value)> = Vec::new();
        for (k, v) in &kwargs {
            if !used_kw.contains(k) {
                if kwargs_param.is_none() {
                    return self.err(
                        "ErreurType",
                        format!("la fonction « {} » ne prend pas d'argument nommé « {} »", func.name, k),
                    );
                }
                extra_kw.push((k.clone(), v.clone()));
            }
        }
        if let Some(kp) = kwargs_param {
            let d = dict_rc();
            for (k, v) in extra_kw {
                d.borrow_mut().insert(Value::str(k), v);
            }
            env.borrow_mut().set(&kp.name, Value::Dict(d));
        }
        }

        self.call_stack.push(func.name.clone());
        let pushed_self = if let Some(Value::Instance(inst)) = &recv {
            self.self_stack.push((recv.clone().unwrap(), inst.class.clone()));
            true
        } else {
            false
        };
        let result = if let Some(body) = &func.body {
            match self.exec_block(body, &env) {
                Ok(Flow::Return(v)) => Ok(v),
                Ok(_) => Ok(Value::None),
                Err(e) => Err(e),
            }
        } else {
            let e = func.lambda_expr.as_ref().unwrap();
            self.eval(e, &env)
        };
        self.call_stack.pop();
        if pushed_self {
            self.self_stack.pop();
        }
        result
    }

    fn call_fast_function(&mut self, func: &Rc<Function>, args: &[Value], kwargs: &[(String, Value)], recv: Option<Value>) -> Result<Value, Value> {
        if self.call_stack.len() >= self.recursion_limit {
            return self.err("ErreurRecursion", "profondeur maximale d'appels dépassée");
        }
        if func.is_generator {
            return self.make_generator(func, args, kwargs, recv);
        }
        let global_env = self.globals.clone();
        // Chemin ultra-rapide : fonction compilée simple, arguments déjà sur la pile.
        if func.simple_params && kwargs.is_empty() && recv.is_none() {
            if let Some(code) = &func.code {
                if !code.uses_frames() && args.len() == func.params.len() {
                    let arg_start = self.vstack.len();
                    for a in args {
                        self.vstack.push(a.clone());
                    }
                    for _ in args.len()..code.n_locals {
                        self.vstack.push(Value::None);
                    }
                    return self.vm_run_stack_frame(func, code, &global_env, arg_start);
                }
            }
        }
        let params = &func.params;
        let mut frame = self.frame_pool.pop().unwrap_or_default();
        frame.resize(func.n_locals, Value::None);
        for slot in frame.iter_mut() {
            *slot = Value::None;
        }
        let simple = recv.is_none()
            && kwargs.is_empty()
            && params.iter().all(|p| p.kind == ParamKind::Normal && p.default.is_none());
        if simple {
            if args.len() != params.len() {
                return self.err(
                    "ErreurType",
                    format!(
                        "la fonction « {} » attend {} argument(s), {} reçu(s)",
                        func.name,
                        params.len(),
                        args.len()
                    ),
                );
            }
            for (i, a) in args.iter().enumerate() {
                frame[i] = a.clone();
            }
        } else {
        let first_normal = params.iter().position(|p| p.kind == ParamKind::Normal);
        let mut pos_idx = 0usize;
        let mut used_kw: Vec<String> = Vec::new();
        let mut varargs_idx: Option<usize> = None;
        let mut kwargs_idx: Option<usize> = None;
        for (i, p) in params.iter().enumerate() {
            match p.kind {
                ParamKind::VarArgs => varargs_idx = Some(i),
                ParamKind::KwArgs => kwargs_idx = Some(i),
                ParamKind::Normal => {
                    if Some(i) == first_normal && recv.is_some() {
                        frame[i] = recv.clone().unwrap();
                        continue;
                    }
                    if let Some(pos) = kwargs.iter().position(|(k, _)| k == &p.name) {
                        frame[i] = kwargs[pos].1.clone();
                        used_kw.push(p.name.clone());
                    } else if pos_idx < args.len() {
                        frame[i] = args[pos_idx].clone();
                        pos_idx += 1;
                    } else if let Some(d) = &p.default {
                        frame[i] = self.eval(d, &global_env)?;
                    } else {
                        return self.err(
                            "ErreurType",
                            format!("la fonction « {} » attend l'argument « {} »", func.name, p.name),
                        );
                    }
                }
            }
        }
        if let Some(vi) = varargs_idx {
            let rest: Vec<Value> = if pos_idx < args.len() { args[pos_idx..].to_vec() } else { Vec::new() };
            frame[vi] = tuple_val(rest);
            pos_idx = args.len();
        }
        if pos_idx < args.len() {
            return self.err(
                "ErreurType",
                format!(
                    "la fonction « {} » accepte au plus {} argument(s), {} reçu(s)",
                    func.name,
                    params.len(),
                    args.len()
                ),
            );
        }
        if let Some(ki) = kwargs_idx {
            let d = dict_rc();
            for (k, v) in kwargs {
                if !used_kw.contains(k) {
                    d.borrow_mut().insert(Value::str(k.clone()), v.clone());
                }
            }
            frame[ki] = Value::Dict(d);
        } else {
            for (k, _) in kwargs {
                if !used_kw.contains(k) {
                    return self.err(
                        "ErreurType",
                        format!("la fonction « {} » ne prend pas d'argument nommé « {} »", func.name, k),
                    );
                }
            }
        }
        }
        self.call_stack.push(func.name.clone());
        self.frames.push(frame);
        self.mode_stack.push(0);
        let pushed_self = if let Some(Value::Instance(inst)) = &recv {
            self.self_stack.push((recv.clone().unwrap(), inst.class.clone()));
            true
        } else {
            false
        };
        let result = if let Some(code) = &func.code {
            match self.run_vm(code, &global_env) {
                Ok(Flow::Return(v)) => Ok(v),
                Ok(_) => Ok(Value::None),
                Err(e) => Err(e),
            }
        } else {
            let body = func.body.as_ref().unwrap();
            match self.exec_block(body, &global_env) {
                Ok(Flow::Return(v)) => Ok(v),
                Ok(_) => Ok(Value::None),
                Err(e) => Err(e),
            }
        };
        if let Some(frame) = self.frames.pop() {
            if self.frame_pool.len() < 256 {
                self.frame_pool.push(frame);
            }
        }
        self.mode_stack.pop();
        self.call_stack.pop();
        if pushed_self {
            self.self_stack.pop();
        }
        result
    }

    // ------------------------------------------------------------------
    // Itérateurs
    // ------------------------------------------------------------------

    pub fn as_iterator(&mut self, v: &Value) -> Result<Rc<RefCell<IterState>>, Value> {
        match v {
            Value::Iter(rc) => Ok(rc.clone()),
            Value::List(l) => Ok(Rc::new(RefCell::new(IterState::ListRef { list: l.clone(), idx: 0 }))),
            Value::Tuple(t) => Ok(Rc::new(RefCell::new(IterState::List { items: t.as_ref().clone(), idx: 0 }))),
            Value::Str(s) => Ok(Rc::new(RefCell::new(IterState::Str { chars: s.chars().collect(), idx: 0 }))),
            Value::Dict(d) => {
                let keys: Vec<Value> = d.borrow().entries.iter().map(|(k, _)| k.clone()).collect();
                Ok(Rc::new(RefCell::new(IterState::Dict { keys, idx: 0 })))
            }
            Value::Set(d) => {
                let keys: Vec<Value> = d.borrow().entries.iter().map(|(k, _)| k.clone()).collect();
                Ok(Rc::new(RefCell::new(IterState::Dict { keys, idx: 0 })))
            }
            Value::Range(r) => Ok(Rc::new(RefCell::new(IterState::Range { cur: r.start, stop: r.stop, step: r.step }))),
            Value::Generator(g) => Ok(Rc::new(RefCell::new(IterState::Generator { generator: g.clone() }))),
            Value::Bytes(b) => Ok(Rc::new(RefCell::new(IterState::Bytes { bytes: b.as_ref().clone(), idx: 0 }))),
            Value::ByteArray(b) => Ok(Rc::new(RefCell::new(IterState::Bytes { bytes: b.borrow().clone(), idx: 0 }))),
            Value::MemoryView(mv) => {
                let vals = self.memoryview_to_ints(mv)?;
                Ok(Rc::new(RefCell::new(IterState::Bytes { bytes: vals, idx: 0 })))
            }
            Value::File(f) => {
                if f.borrow().closed {
                    return self.err("ErreurValeur", "itération sur un fichier fermé");
                }
                Ok(Rc::new(RefCell::new(IterState::FileLines { file: f.clone() })))
            }
            _ => self.err("ErreurType", format!("l'objet de type « {} » n'est pas itérable", v.type_name())),
        }
    }

    pub fn iter_next(&mut self, it: &mut IterState) -> Result<Option<Value>, Value> {
        match it {
            IterState::Generator { generator } => {
                let g = generator.clone();
                match self.resume_generator(&g, Value::None)? {
                    GenOutcome::Yielded(v) => Ok(Some(v)),
                    GenOutcome::Returned(_) => Ok(None),
                }
            }
            IterState::List { items, idx } => {
                if *idx < items.len() {
                    let v = items[*idx].clone();
                    *idx += 1;
                    Ok(Some(v))
                } else {
                    Ok(None)
                }
            }
            IterState::ListRef { list, idx } => {
                let b = list.borrow();
                if *idx < b.len() {
                    let v = b.get(*idx);
                    drop(b);
                    *idx += 1;
                    Ok(Some(v))
                } else {
                    Ok(None)
                }
            }
            IterState::FileLines { file } => {
                let mut b = file.borrow_mut();
                if b.closed {
                    return Ok(None);
                }
                let len = b.content.len();
                let pos = b.pos.min(len);
                if pos >= len {
                    return Ok(None);
                }
                let rest = &b.content[pos..];
                let (line, adv) = match rest.find('\n') {
                    Some(i) => (rest[..=i].to_string(), i + 1),
                    None => (rest.to_string(), rest.len()),
                };
                b.pos = pos + adv;
                Ok(Some(Value::str(line)))
            }
            IterState::Range { cur, stop, step } => {
                let c = *cur;
                if (*step > 0 && c >= *stop) || (*step < 0 && c <= *stop) || *step == 0 {
                    return Ok(None);
                }
                match c.checked_add(*step) {
                    Some(n) => {
                        *cur = n;
                        Ok(Some(Value::Int(c)))
                    }
                    None => {
                        *cur = *stop;
                        Ok(Some(Value::Int(c)))
                    }
                }
            }
            IterState::Str { chars, idx } => {
                if *idx < chars.len() {
                    let c = chars[*idx];
                    *idx += 1;
                    Ok(Some(Value::str(c.to_string())))
                } else {
                    Ok(None)
                }
            }
            IterState::Bytes { bytes, idx } => {
                if *idx < bytes.len() {
                    let v = bytes[*idx] as i64;
                    *idx += 1;
                    Ok(Some(Value::Int(v)))
                } else {
                    Ok(None)
                }
            }
            IterState::Dict { keys, idx } => {
                if *idx < keys.len() {
                    let v = keys[*idx].clone();
                    *idx += 1;
                    Ok(Some(v))
                } else {
                    Ok(None)
                }
            }
            IterState::Enumerate { inner, idx } => {
                let next = {
                    let mut b = inner.borrow_mut();
                    self.iter_next(&mut b)?
                };
                match next {
                    Some(v) => {
                        let i = *idx;
                        *idx += 1;
                        Ok(Some(tuple_val(vec![Value::Int(i), v])))
                    }
                    None => Ok(None),
                }
            }
            IterState::Zip { inners } => {
                let mut vals = Vec::with_capacity(inners.len());
                for inner in inners.iter() {
                    let mut b = inner.borrow_mut();
                    match self.iter_next(&mut b)? {
                        Some(v) => vals.push(v),
                        None => return Ok(None),
                    }
                }
                Ok(Some(tuple_val(vals)))
            }
            IterState::Map { func, inner } => {
                let next = {
                    let mut b = inner.borrow_mut();
                    self.iter_next(&mut b)?
                };
                match next {
                    Some(v) => {
                        let f = func.clone();
                        Ok(Some(self.call_value(&f, vec![v], Vec::new())?))
                    }
                    None => Ok(None),
                }
            }
            IterState::Filter { func, inner } => {
                let func = func.clone();
                loop {
                    let next = {
                        let mut b = inner.borrow_mut();
                        self.iter_next(&mut b)?
                    };
                    let Some(v) = next else { return Ok(None) };
                    let keep = match &func {
                        Value::None => self.truthy(&v),
                        f => {
                            let f = f.clone();
                            let r = self.call_value(&f, vec![v.clone()], Vec::new())?;
                            self.truthy(&r)
                        }
                    };
                    if keep {
                        return Ok(Some(v));
                    }
                }
            }
        }
    }

    fn try_get_method(&mut self, obj: &Value, names: &[&str]) -> Option<Value> {
        for n in names {
            if let Ok(m) = self.get_attr(obj, n) {
                return Some(m);
            }
        }
        None
    }

    fn close_file_value(&self, obj: &Value) {
        if let Value::File(f) = obj {
            let mut b = f.borrow_mut();
            if !b.closed {
                b.closed = true;
            }
        }
    }

    fn exec_with(&mut self, items: &[WithItem], body: &[Stmt], env: &EnvRef) -> Result<Flow, Value> {
        if items.is_empty() {
            return self.exec_block(body, env);
        }
        let ctx = self.eval(&items[0].context, env)?;
        let is_file = matches!(ctx, Value::File(_));
        let enter_m = if is_file { None } else { self.try_get_method(&ctx, &["__enter__", "__entrer__"]) };
        let exit_m = if is_file { None } else { self.try_get_method(&ctx, &["__exit__", "__sortir__"]) };
        if enter_m.is_none() && !is_file {
            return self.err("ErreurType", format!("l'objet de type « {} » n'est pas un gestionnaire de contexte", ctx.type_name()));
        }
        if exit_m.is_none() && !is_file {
            return self.err("ErreurType", format!("l'objet de type « {} » n'a pas de méthode __exit__", ctx.type_name()));
        }
        let entered = match enter_m {
            Some(m) => self.call_value(&m, Vec::new(), Vec::new())?,
            None => ctx.clone(),
        };
        if let Some(target) = &items[0].target {
            self.assign_target(target, entered, env)?;
        }
        let result = self.exec_with(&items[1..], body, env);
        match result {
            Ok(flow) => {
                if let Some(m) = exit_m {
                    self.call_value(&m, vec![Value::None, Value::None, Value::None], Vec::new())?;
                } else {
                    self.close_file_value(&ctx);
                }
                Ok(flow)
            }
            Err(e) => {
                let suppressed = if let Some(m) = exit_m {
                    let ty = match &e {
                        Value::Exc(x) => Value::str(x.kind.clone()),
                        _ => Value::None,
                    };
                    let r = self.call_value(&m, vec![ty, e.clone(), Value::None], Vec::new())?;
                    self.truthy(&r)
                } else {
                    self.close_file_value(&ctx);
                    false
                };
                if suppressed {
                    Ok(Flow::Normal)
                } else {
                    Err(e)
                }
            }
        }
    }

    pub fn collect(&mut self, v: &Value) -> Result<Vec<Value>, Value> {
        let it = self.as_iterator(v)?;
        let mut out = Vec::new();
        loop {
            let next = {
                let mut b = it.borrow_mut();
                self.iter_next(&mut b)?
            };
            match next {
                Some(x) => out.push(x),
                None => break,
            }
        }
        Ok(out)
    }

    // ------------------------------------------------------------------
    // Attributs, indexation
    // ------------------------------------------------------------------

    pub fn get_attr(&mut self, obj: &Value, name: &str) -> Result<Value, Value> {
        match obj {
            Value::Instance(inst) => {
                if let Some(v) = inst.fields.borrow().get(name) {
                    return Ok(v.clone());
                }
                if let Some(m) = inst.class.find_method(name) {
                    return match m {
                        Value::Func(f) => Ok(Value::Bound(Rc::new(BoundFn { recv: obj.clone(), func: f }))),
                        Value::Property(p) => match &p.fget {
                            Some(g) => {
                                let g = g.clone();
                                self.call_value(&g, vec![obj.clone()], Vec::new())
                            }
                            None => self.err("ErreurAttribut", format!("la propriété « {} » n'a pas d'accesseur", name)),
                        },
                        Value::StaticMethod(inner) => Ok((*inner).clone()),
                        Value::ClassMethod(inner) => match inner.as_ref() {
                            Value::Func(f) => Ok(Value::Bound(Rc::new(BoundFn { recv: Value::Class(inst.class.clone()), func: f.clone() }))),
                            other => Ok(other.clone()),
                        },
                        other => Ok(other),
                    };
                }
                if let Some(a) = inst.class.find_attr(name) {
                    return Ok(a);
                }
                self.err("ErreurAttribut", format!("l'objet de type « {} » n'a pas d'attribut « {} »", inst.class.name, name))
            }
            Value::Class(cls) => {
                if name == "__name__" {
                    return Ok(Value::str(cls.name.to_string()));
                }
                if let Some(m) = cls.find_method(name) {
                    return match m {
                        Value::Property(p) => Ok(Value::Property(p)),
                        Value::StaticMethod(inner) => Ok((*inner).clone()),
                        Value::ClassMethod(inner) => match inner.as_ref() {
                            Value::Func(f) => Ok(Value::Bound(Rc::new(BoundFn { recv: Value::Class(cls.clone()), func: f.clone() }))),
                            other => Ok(other.clone()),
                        },
                        other => Ok(other),
                    };
                }
                if let Some(a) = cls.find_attr(name) {
                    return Ok(a);
                }
                self.err("ErreurAttribut", format!("la classe « {} » n'a pas d'attribut « {} »", cls.name, name))
            }
            Value::Super(sp) => {
                if let Some(m) = sp.class.find_method_in_bases(name) {
                    return Ok(match m {
                        Value::Func(f) => Value::Bound(Rc::new(BoundFn { recv: sp.instance.clone(), func: f })),
                        other => other,
                    });
                }
                for b in &sp.class.bases {
                    if let Some(a) = b.find_attr(name) {
                        return Ok(a);
                    }
                }
                self.err("ErreurAttribut", format!("« super » n'a pas d'attribut « {} »", name))
            }
            Value::Module(m) => {
                let m = m.clone();
                self.module_attr(&m, name)
            }
            Value::UserModule(m) => {
                if let Some(v) = m.env.borrow().vars.get(name) {
                    return Ok(v.clone());
                }
                self.err("ErreurAttribut", format!("le module « {} » n'a pas d'attribut « {} »", m.name, name))
            }
            Value::Exc(e) => match name {
                "message" => Ok(Value::str(e.message.clone())),
                "type" => Ok(Value::str(e.kind.clone())),
                "trace" => Ok(list_val(e.trace.iter().map(|x| Value::str(x.clone())).collect())),
                _ => self.err("ErreurAttribut", format!("une erreur n'a pas d'attribut « {} »", name)),
            },
            Value::Func(f) => match name {
                "__name__" => Ok(Value::str(f.name.to_string())),
                "__doc__" => Ok(Value::None),
                _ => self.err("ErreurAttribut", format!("une fonction n'a pas d'attribut « {} »", name)),
            },
            Value::TypeName(n) => match name {
                "__name__" => Ok(Value::Str(n.clone())),
                _ => Ok(Value::Method(Rc::new(MethodFn { recv: obj.clone(), name: Rc::from(name) }))),
            },
            Value::Regex(r) => match name {
                "motif" | "pattern" | "source" => Ok(Value::str(r.source().to_string())),
                "groupes" | "groups" => Ok(Value::Int(r.group_count() as i64)),
                _ => Ok(Value::Method(Rc::new(MethodFn { recv: obj.clone(), name: Rc::from(name) }))),
            },
            Value::Generator(_) | Value::Builtin(_) => Ok(Value::Method(Rc::new(MethodFn { recv: obj.clone(), name: Rc::from(name) }))),
            Value::Str(_) | Value::List(_) | Value::Dict(_) | Value::Set(_) | Value::Tuple(_) | Value::Range(..) | Value::File(_) | Value::Image(_)
            | Value::Int(_) | Value::Float(_) | Value::Bool(_) | Value::Slice(_) | Value::Bytes(_) | Value::ByteArray(_)
            | Value::Complex(_) | Value::MemoryView(_) | Value::Property(_) => {
                if matches!(obj, Value::File(_) | Value::Image(_)) || self.known_methods_for(obj).contains(&name) {
                    Ok(Value::Method(Rc::new(MethodFn { recv: obj.clone(), name: Rc::from(name) })))
                } else {
                    self.err("ErreurAttribut", format!("l'objet de type « {} » n'a pas d'attribut « {} »", obj.type_name(), name))
                }
            }
            _ => self.err(
                "ErreurAttribut",
                format!("l'objet de type « {} » n'a pas d'attribut « {} »", obj.type_name(), name),
            ),
        }
    }

    pub fn set_attr(&mut self, obj: &Value, name: &str, val: Value) -> Result<(), Value> {
        match obj {
            Value::Instance(inst) => {
                if let Some(Value::Property(p)) = inst.class.find_method(name) {
                    if let Some(setter) = &p.fset {
                        let setter = setter.clone();
                        let recv = obj.clone();
                        self.call_value(&setter, vec![recv, val], Vec::new())?;
                        return Ok(());
                    }
                    return self.err("ErreurAttribut", format!("la propriété « {} » n'a pas de modificateur", name));
                }
                inst.fields.borrow_mut().insert(Rc::from(name), val);
                Ok(())
            }
            Value::UserModule(m) => {
                m.env.borrow_mut().set(name, val);
                Ok(())
            }
            Value::Class(_) => {
                // On ne peut pas modifier les attributs d'une classe immuable.
                self.err("ErreurAttribut", "impossible de modifier les attributs d'une classe")
            }
            _ => self.err(
                "ErreurAttribut",
                format!("impossible de définir un attribut sur l'objet de type « {} »", obj.type_name()),
            ),
        }
    }

    fn as_index(&self, idx: &Value, len: usize) -> Result<usize, Value> {
        let raw = match idx {
            Value::Int(n) => *n,
            Value::Bool(b) => *b as i64,
            other => return self.err("ErreurType", format!("indice de type « {} » invalide", other.type_name())),
        };
        let n = len as i64;
        let i = if raw < 0 { raw + n } else { raw };
        if i < 0 || i >= n {
            return self.err("ErreurIndex", format!("indice {} hors limites (longueur {})", raw, len));
        }
        Ok(i as usize)
    }

    fn slice_indices(&self, len: usize, a: Option<i64>, b: Option<i64>, step: i64) -> Result<Vec<usize>, Value> {
        if step == 0 {
            return self.err("ErreurValeur", "le pas d'une tranche ne peut pas être nul");
        }
        let n = len as i64;
        let mut out = Vec::new();
        if step > 0 {
            let start = match a {
                Some(x) => {
                    let x = if x < 0 { x + n } else { x };
                    x.clamp(0, n)
                }
                None => 0,
            };
            let stop = match b {
                Some(x) => {
                    let x = if x < 0 { x + n } else { x };
                    x.clamp(0, n)
                }
                None => n,
            };
            let mut i = start;
            while i < stop {
                out.push(i as usize);
                i += step;
            }
        } else {
            let start = match a {
                Some(x) => {
                    let x = if x < 0 { x + n } else { x };
                    x.clamp(-1, n - 1)
                }
                None => n - 1,
            };
            let stop = match b {
                Some(x) => {
                    let x = if x < 0 { x + n } else { x };
                    x.clamp(-1, n - 1)
                }
                None => -1,
            };
            let mut i = start;
            while i > stop {
                out.push(i as usize);
                i += step;
            }
        }
        Ok(out)
    }

    pub fn get_index(&mut self, obj: &Value, idx: &Value) -> Result<Value, Value> {
        if let Value::Slice(sl) = idx {
            let step = sl.step.unwrap_or(1);
            match obj {
                Value::List(l) => {
                    let items = l.borrow();
                    let ids = self.slice_indices(items.len(), sl.start, sl.stop, step)?;
                    Ok(list_val(ids.into_iter().map(|i| items.get(i)).collect()))
                }
                Value::Tuple(t) => {
                    let ids = self.slice_indices(t.len(), sl.start, sl.stop, step)?;
                    Ok(tuple_val(ids.into_iter().map(|i| t[i].clone()).collect()))
                }
                Value::Str(s) => {
                    let chars: Vec<char> = s.chars().collect();
                    let ids = self.slice_indices(chars.len(), sl.start, sl.stop, step)?;
                    let out: String = ids.into_iter().map(|i| chars[i]).collect();
                    Ok(Value::str(out))
                }
                Value::Range(_) => {
                    let all: Vec<Value> = self.collect(obj)?;
                    let ids = self.slice_indices(all.len(), sl.start, sl.stop, step)?;
                    Ok(list_val(ids.into_iter().map(|i| all[i].clone()).collect()))
                }
                Value::Bytes(b) => {
                    let ids = self.slice_indices(b.len(), sl.start, sl.stop, step)?;
                    Ok(Value::Bytes(Rc::new(ids.into_iter().map(|i| b[i]).collect())))
                }
                Value::ByteArray(b) => {
                    let raw = b.borrow().clone();
                    let ids = self.slice_indices(raw.len(), sl.start, sl.stop, step)?;
                    Ok(Value::ByteArray(Rc::new(RefCell::new(ids.into_iter().map(|i| raw[i]).collect()))))
                }
                Value::MemoryView(mv) => self.memoryview_slice(mv, sl.start, sl.stop, step),
                _ => self.err("ErreurType", format!("l'objet de type « {} » n'accepte pas de tranche", obj.type_name())),
            }
        } else {
            match obj {
                Value::List(l) => {
                    let b = l.borrow();
                    let i = self.as_index(idx, b.len())?;
                    Ok(b.get(i))
                }
                Value::Tuple(t) => {
                    let i = self.as_index(idx, t.len())?;
                    Ok(t[i].clone())
                }
                Value::Str(s) => {
                    let chars: Vec<char> = s.chars().collect();
                    let i = self.as_index(idx, chars.len())?;
                    Ok(Value::str(chars[i].to_string()))
                }
                Value::Dict(d) => {
                    let Some(k) = key_of(idx) else {
                        return self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", idx.type_name()));
                    };
                    let found = { d.borrow().get(&k).cloned() };
                    match found {
                        Some(v) => Ok(v),
                        None => {
                            let key_s = self.to_display(idx, true)?;
                            self.err("ErreurCle", key_s)
                        }
                    }
                }
                Value::Range(r) => {
                    let len = range_len(r.start, r.stop, r.step);
                    let i = self.as_index(idx, len)?;
                    Ok(Value::Int(r.start + i as i64 * r.step))
                }
                Value::Bytes(b) => {
                    let i = self.as_index(idx, b.len())?;
                    Ok(Value::Int(b[i] as i64))
                }
                Value::ByteArray(b) => {
                    let raw = b.borrow();
                    let i = self.as_index(idx, raw.len())?;
                    Ok(Value::Int(raw[i] as i64))
                }
                Value::MemoryView(mv) => self.memoryview_get_index(mv, idx),
                _ => self.err("ErreurType", format!("l'objet de type « {} » n'est pas indexable", obj.type_name())),
            }
        }
    }

    pub fn set_index(&mut self, obj: &Value, idx: &Value, val: Value) -> Result<(), Value> {
        match obj {
            Value::List(l) => {
                let len = l.borrow().len();
                let i = self.as_index(idx, len)?;
                l.borrow_mut().set(i, val);
                Ok(())
            }
            Value::Dict(d) => {
                if !d.borrow_mut().insert(idx.clone(), val) {
                    return self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", idx.type_name()));
                }
                Ok(())
            }
            Value::ByteArray(b) => {
                let len = b.borrow().len();
                let i = self.as_index(idx, len)?;
                let v = self.as_int_val(&val, "tableau_octets")?;
                if !(0..=255).contains(&v) {
                    return self.err("ErreurValeur", "un octet doit être compris entre 0 et 255");
                }
                b.borrow_mut()[i] = v as u8;
                Ok(())
            }
            Value::MemoryView(mv) => {
                let i = self.as_index(idx, mv.borrow().len)?;
                let v = self.as_int_val(&val, "vue_memoire")?;
                self.memoryview_set_int(mv, i, v)
            }
            _ => self.err("ErreurType", format!("impossible de modifier un élément de type « {} »", obj.type_name())),
        }
    }

    fn del_index(&mut self, obj: &Value, idx: &Value) -> Result<(), Value> {
        match obj {
            Value::List(l) => {
                let len = l.borrow().len();
                let i = self.as_index(idx, len)?;
                l.borrow_mut().remove(i);
                Ok(())
            }
            Value::ByteArray(b) => {
                let len = b.borrow().len();
                let i = self.as_index(idx, len)?;
                b.borrow_mut().remove(i);
                Ok(())
            }
            Value::Dict(d) => {
                let Some(k) = key_of(idx) else {
                    return self.err("ErreurType", "clé non hachable");
                };
                let removed = d.borrow_mut().remove(&k);
                if removed.is_none() {
                    let key_s = self.to_display(idx, true)?;
                    return self.err("ErreurCle", key_s);
                }
                Ok(())
            }
            _ => self.err("ErreurType", "suppression d'élément impossible"),
        }
    }

    // ------------------------------------------------------------------
    // Opérateurs
    // ------------------------------------------------------------------

    pub fn truthy(&self, v: &Value) -> bool {
        match v {
            Value::None => false,
            Value::Ellipsis => true,
            Value::Bool(b) => *b,
            Value::Int(n) => *n != 0,
            Value::Float(f) => *f != 0.0,
            Value::Str(s) => !s.is_empty(),
            Value::List(l) => !l.borrow().is_empty(),
            Value::Tuple(t) => !t.is_empty(),
            Value::Dict(d) => d.borrow().len() != 0,
            Value::Set(d) => d.borrow().len() != 0,
            Value::Range(r) => range_len(r.start, r.stop, r.step) != 0,
            Value::Bytes(b) => !b.is_empty(),
            Value::ByteArray(b) => !b.borrow().is_empty(),
            Value::MemoryView(mv) => mv.borrow().len != 0 && !mv.borrow().released,
            _ => true,
        }
    }

    fn num_of(v: &Value) -> Option<Num> {
        match v {
            Value::Int(n) => Some(Num::I(*n)),
            Value::Float(f) => Some(Num::F(*f)),
            Value::Bool(b) => Some(Num::I(*b as i64)),
            _ => None,
        }
    }

    pub(crate) fn apply_unary(&mut self, op: UnOp, v: Value) -> Result<Value, Value> {
        match op {
            UnOp::Not => Ok(Value::Bool(!self.truthy(&v))),
            UnOp::Neg => match v {
                Value::Int(n) => match n.checked_neg() {
                    Some(r) => Ok(Value::Int(r)),
                    None => Ok(Value::Float(-(n as f64))),
                },
                Value::Float(f) => Ok(Value::Float(-f)),
                Value::Bool(b) => Ok(Value::Int(-(b as i64))),
                other => self.err("ErreurType", format!("opérateur « - » non pris en charge pour « {} »", other.type_name())),
            },
            UnOp::Pos => match v {
                Value::Int(n) => Ok(Value::Int(n)),
                Value::Float(f) => Ok(Value::Float(f)),
                Value::Bool(b) => Ok(Value::Int(b as i64)),
                other => self.err("ErreurType", format!("opérateur « + » non pris en charge pour « {} »", other.type_name())),
            },
            UnOp::Invert => match v {
                Value::Int(n) => Ok(Value::Int(!n)),
                Value::Bool(b) => Ok(Value::Int(!(b as i64))),
                other => self.err("ErreurType", format!("opérateur « ~ » non pris en charge pour « {} »", other.type_name())),
            },
        }
    }

    pub fn apply_binop(&mut self, op: BinOp, a: Value, b: Value) -> Result<Value, Value> {
        // Chemin rapide entier / entier (le plus fréquent dans les boucles).
        if let (Value::Int(x), Value::Int(y)) = (&a, &b) {
            match op {
                BinOp::Add => {
                    return Ok(match x.checked_add(*y) {
                        Some(r) => Value::Int(r),
                        None => Value::Float(*x as f64 + *y as f64),
                    })
                }
                BinOp::Sub => {
                    return Ok(match x.checked_sub(*y) {
                        Some(r) => Value::Int(r),
                        None => Value::Float(*x as f64 - *y as f64),
                    })
                }
                BinOp::Mul => {
                    return Ok(match x.checked_mul(*y) {
                        Some(r) => Value::Int(r),
                        None => Value::Float(*x as f64 * *y as f64),
                    })
                }
                BinOp::FloorDiv => {
                    if *y == 0 {
                        return self.err("ErreurDivisionZero", "division entière par zéro");
                    }
                    let q = x.wrapping_div(*y);
                    let r = x.wrapping_rem(*y);
                    let q = if r != 0 && ((r < 0) != (*y < 0)) { q - 1 } else { q };
                    return Ok(Value::Int(q));
                }
                BinOp::Mod => {
                    if *y == 0 {
                        return self.err("ErreurDivisionZero", "modulo par zéro");
                    }
                    let r = x.wrapping_rem(*y);
                    let r = if r != 0 && ((r < 0) != (*y < 0)) { r + *y } else { r };
                    return Ok(Value::Int(r));
                }
                _ => {}
            }
        }
        match op {
            BinOp::Add => match (&a, &b) {
                (Value::Int(x), Value::Int(y)) => Ok(match x.checked_add(*y) {
                    Some(r) => Value::Int(r),
                    None => Value::Float(*x as f64 + *y as f64),
                }),
                (Value::Str(x), Value::Str(y)) => {
                    let mut s = String::with_capacity(x.len() + y.len());
                    s.push_str(x);
                    s.push_str(y);
                    Ok(Value::str(s))
                }
                (Value::List(x), Value::List(y)) => {
                    let data = x.borrow().concat(&y.borrow());
                    Ok(list_from_data(data))
                }
                (Value::Tuple(x), Value::Tuple(y)) => {
                    let mut v = x.as_ref().clone();
                    v.extend(y.iter().cloned());
                    Ok(tuple_val(v))
                }
                _ => {
                    if let (Some(x), Some(y)) = (Self::num_of(&a), Self::num_of(&b)) {
                        self.num_binop(op, x, y)
                    } else {
                        self.type_err_bin("+", &a, &b)
                    }
                }
            },
            BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::FloorDiv | BinOp::Mod | BinOp::Pow => {
                if let (Some(x), Some(y)) = (Self::num_of(&a), Self::num_of(&b)) {
                    return self.num_binop(op, x, y);
                }
                if op == BinOp::Mul {
                    // Répétition de séquences : "ab" * 3, [1, 2] * 2
                    match (&a, &b) {
                        (Value::Str(s), Value::Int(n)) | (Value::Int(n), Value::Str(s)) => {
                            let count = (*n).max(0) as usize;
                            return Ok(Value::str(s.repeat(count)));
                        }
                        (Value::List(l), Value::Int(n)) | (Value::Int(n), Value::List(l)) => {
                            let count = (*n).max(0) as usize;
                            let data = l.borrow().repeat(count);
                            return Ok(Value::List(Rc::new(RefCell::new(data))));
                        }
                        (Value::Tuple(t), Value::Int(n)) | (Value::Int(n), Value::Tuple(t)) => {
                            let count = (*n).max(0) as usize;
                            let mut out = Vec::with_capacity(t.len() * count);
                            for _ in 0..count {
                                out.extend(t.iter().cloned());
                            }
                            return Ok(tuple_val(out));
                        }
                        _ => {}
                    }
                }
                let sym = match op {
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::FloorDiv => "//",
                    BinOp::Mod => "%",
                    _ => "**",
                };
                self.type_err_bin(sym, &a, &b)
            }
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::LShift | BinOp::RShift => {
                let x = self.as_int_val(&a, "opérateur bit à bit")?;
                let y = self.as_int_val(&b, "opérateur bit à bit")?;
                Ok(Value::Int(match op {
                    BinOp::BitAnd => x & y,
                    BinOp::BitOr => x | y,
                    BinOp::BitXor => x ^ y,
                    BinOp::LShift => x.wrapping_shl(y as u32),
                    _ => x.wrapping_shr(y as u32),
                }))
            }
            BinOp::MatMul => self.matmul_values(&a, &b),
        }
    }

    fn matmul_values(&mut self, a: &Value, b: &Value) -> Result<Value, Value> {
        fn elements(v: &Value) -> Option<Vec<Value>> {
            match v {
                Value::List(l) => Some(l.borrow().to_vec()),
                Value::Tuple(t) => Some(t.as_ref().clone()),
                _ => None,
            }
        }
        fn nombre(v: &Value) -> Option<f64> {
            match v {
                Value::Int(n) => Some(*n as f64),
                Value::Float(f) => Some(*f),
                Value::Bool(b) => Some(*b as i64 as f64),
                _ => None,
            }
        }
        fn tous_entiers(v: &Value) -> bool {
            match v {
                Value::List(l) => l.borrow().to_vec().iter().all(tous_entiers),
                Value::Tuple(t) => t.iter().all(tous_entiers),
                Value::Int(_) | Value::Bool(_) => true,
                _ => false,
            }
        }
        let Some(va) = elements(a) else { return self.type_err_bin("@", a, b) };
        let Some(vb) = elements(b) else { return self.type_err_bin("@", a, b) };
        let scalaire = va.iter().all(|x| nombre(x).is_some()) && vb.iter().all(|x| nombre(x).is_some());
        if scalaire {
            if va.len() != vb.len() {
                return self.err("ErreurValeur", "produit matriciel : dimensions incompatibles");
            }
            let mut acc = 0.0;
            for (x, y) in va.iter().zip(vb.iter()) {
                acc += nombre(x).unwrap() * nombre(y).unwrap();
            }
            if tous_entiers(a) && tous_entiers(b) {
                return Ok(Value::Int(acc as i64));
            }
            return Ok(Value::Float(acc));
        }
        let Some(lignes_b) = vb.iter().map(elements).collect::<Option<Vec<Vec<Value>>>>() else {
            return self.type_err_bin("@", a, b);
        };
        let Some(lignes_a) = va.iter().map(elements).collect::<Option<Vec<Vec<Value>>>>() else {
            return self.type_err_bin("@", a, b);
        };
        if lignes_a.is_empty() || lignes_b.is_empty() {
            return Ok(list_val(Vec::new()));
        }
        let k = lignes_b.len();
        let cols = lignes_b[0].len();
        if lignes_b.iter().any(|r| r.len() != cols) || lignes_a.iter().any(|r| r.len() != k) {
            return self.err("ErreurValeur", "produit matriciel : dimensions incompatibles");
        }
        let entiers = tous_entiers(a) && tous_entiers(b);
        let mut resultat = Vec::with_capacity(lignes_a.len());
        for ra in &lignes_a {
            let mut ligne = Vec::with_capacity(cols);
            for j in 0..cols {
                let mut acc = 0.0;
                for i in 0..k {
                    let Some(x) = nombre(&ra[i]) else { return self.type_err_bin("@", a, b) };
                    let Some(y) = nombre(&lignes_b[i][j]) else { return self.type_err_bin("@", a, b) };
                    acc += x * y;
                }
                ligne.push(if entiers { Value::Int(acc as i64) } else { Value::Float(acc) });
            }
            resultat.push(list_val(ligne));
        }
        Ok(list_val(resultat))
    }

    fn num_binop(&self, op: BinOp, x: Num, y: Num) -> Result<Value, Value> {
        let both_int = matches!((&x, &y), (Num::I(_), Num::I(_)));
        match op {
            BinOp::Div => {
                let (xf, yf) = (num_f(&x), num_f(&y));
                if yf == 0.0 {
                    return self.err("ErreurDivisionZero", "division par zéro");
                }
                Ok(Value::Float(xf / yf))
            }
            BinOp::FloorDiv => {
                if both_int {
                    let (Num::I(a), Num::I(b)) = (&x, &y) else { unreachable!() };
                    if *b == 0 {
                        return self.err("ErreurDivisionZero", "division entière par zéro");
                    }
                    let q = a.wrapping_div(*b);
                    let r = a.wrapping_rem(*b);
                    let q = if r != 0 && ((r < 0) != (*b < 0)) { q - 1 } else { q };
                    Ok(Value::Int(q))
                } else {
                    let (xf, yf) = (num_f(&x), num_f(&y));
                    if yf == 0.0 {
                        return self.err("ErreurDivisionZero", "division entière par zéro");
                    }
                    Ok(Value::Float((xf / yf).floor()))
                }
            }
            BinOp::Mod => {
                if both_int {
                    let (Num::I(a), Num::I(b)) = (&x, &y) else { unreachable!() };
                    if *b == 0 {
                        return self.err("ErreurDivisionZero", "modulo par zéro");
                    }
                    let r = a.wrapping_rem(*b);
                    let r = if r != 0 && ((r < 0) != (*b < 0)) { r + *b } else { r };
                    Ok(Value::Int(r))
                } else {
                    let (xf, yf) = (num_f(&x), num_f(&y));
                    if yf == 0.0 {
                        return self.err("ErreurDivisionZero", "modulo par zéro");
                    }
                    let mut r = xf % yf;
                    if r != 0.0 && ((r < 0.0) != (yf < 0.0)) {
                        r += yf;
                    }
                    Ok(Value::Float(r))
                }
            }
            BinOp::Pow => {
                if both_int {
                    let (Num::I(a), Num::I(b)) = (&x, &y) else { unreachable!() };
                    if *b >= 0 {
                        if let Some(r) = a.checked_pow(*b as u32) {
                            return Ok(Value::Int(r));
                        }
                        return Ok(Value::Float((*a as f64).powf(*b as f64)));
                    }
                    let af = *a as f64;
                    if af == 0.0 {
                        return self.err("ErreurDivisionZero", "0 ne peut pas être élevé à une puissance négative");
                    }
                    return Ok(Value::Float(af.powi(*b as i32)));
                }
                let (xf, yf) = (num_f(&x), num_f(&y));
                Ok(Value::Float(xf.powf(yf)))
            }
            BinOp::Sub => {
                if both_int {
                    let (Num::I(a), Num::I(b)) = (&x, &y) else { unreachable!() };
                    Ok(match a.checked_sub(*b) {
                        Some(r) => Value::Int(r),
                        None => Value::Float(*a as f64 - *b as f64),
                    })
                } else {
                    Ok(Value::Float(num_f(&x) - num_f(&y)))
                }
            }
            BinOp::Mul => {
                if both_int {
                    let (Num::I(a), Num::I(b)) = (&x, &y) else { unreachable!() };
                    Ok(match a.checked_mul(*b) {
                        Some(r) => Value::Int(r),
                        None => Value::Float(*a as f64 * *b as f64),
                    })
                } else {
                    Ok(Value::Float(num_f(&x) * num_f(&y)))
                }
            }
            BinOp::Add => {
                if both_int {
                    let (Num::I(a), Num::I(b)) = (&x, &y) else { unreachable!() };
                    Ok(match a.checked_add(*b) {
                        Some(r) => Value::Int(r),
                        None => Value::Float(*a as f64 + *b as f64),
                    })
                } else {
                    Ok(Value::Float(num_f(&x) + num_f(&y)))
                }
            }
            _ => unreachable!(),
        }
    }

    pub(crate) fn apply_compare(&mut self, op: CmpOp, a: &Value, b: &Value) -> Result<bool, Value> {
        match op {
            CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge => {
                if let (Value::Int(x), Value::Int(y)) = (a, b) {
                    return Ok(match op {
                        CmpOp::Lt => x < y,
                        CmpOp::Le => x <= y,
                        CmpOp::Gt => x > y,
                        _ => x >= y,
                    });
                }
                if let (Value::Float(x), Value::Float(y)) = (a, b) {
                    return Ok(match op {
                        CmpOp::Lt => x < y,
                        CmpOp::Le => x <= y,
                        CmpOp::Gt => x > y,
                        _ => x >= y,
                    });
                }
            }
            CmpOp::Eq => {
                if let (Value::Int(x), Value::Int(y)) = (a, b) {
                    return Ok(x == y);
                }
            }
            CmpOp::NotEq => {
                if let (Value::Int(x), Value::Int(y)) = (a, b) {
                    return Ok(x != y);
                }
            }
            _ => {}
        }
        match op {
            CmpOp::Eq => self.values_equal(a, b),
            CmpOp::NotEq => Ok(!self.values_equal(a, b)?),
            CmpOp::Lt => Ok(self.compare(a, b)? == Ordering::Less),
            CmpOp::Le => Ok(self.compare(a, b)? != Ordering::Greater),
            CmpOp::Gt => Ok(self.compare(a, b)? == Ordering::Greater),
            CmpOp::Ge => Ok(self.compare(a, b)? != Ordering::Less),
            CmpOp::In => self.contains(b, a),
            CmpOp::NotIn => Ok(!self.contains(b, a)?),
            CmpOp::Is => Ok(self.same_identity(a, b)),
            CmpOp::IsNot => Ok(!self.same_identity(a, b)),
        }
    }

    fn same_identity(&self, a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::None, Value::None) => true,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Int(x), Value::Int(y)) => x == y,
            (Value::Float(x), Value::Float(y)) => x == y,
            (Value::Str(x), Value::Str(y)) => x == y,
            (Value::List(x), Value::List(y)) => Rc::ptr_eq(x, y),
            (Value::Tuple(x), Value::Tuple(y)) => Rc::ptr_eq(x, y),
            (Value::Dict(x), Value::Dict(y)) => Rc::ptr_eq(x, y),
            (Value::Set(x), Value::Set(y)) => Rc::ptr_eq(x, y),
            (Value::Instance(x), Value::Instance(y)) => Rc::ptr_eq(x, y),
            (Value::Class(x), Value::Class(y)) => Rc::ptr_eq(x, y),
            (Value::Func(x), Value::Func(y)) => Rc::ptr_eq(x, y),
            _ => false,
        }
    }

    pub fn values_equal(&mut self, a: &Value, b: &Value) -> Result<bool, Value> {
        match (a, b) {
            (Value::None, Value::None) => Ok(true),
            (Value::Ellipsis, Value::Ellipsis) => Ok(true),
            (Value::Bytes(x), Value::Bytes(y)) => Ok(x == y),
            (Value::ByteArray(x), Value::ByteArray(y)) => Ok(*x.borrow() == *y.borrow()),
            (Value::Bytes(x), Value::ByteArray(y)) | (Value::ByteArray(y), Value::Bytes(x)) => Ok(*x.as_ref() == *y.borrow()),
            (Value::Complex(x), Value::Complex(y)) => Ok(x.re == y.re && x.im == y.im),
            (Value::Complex(x), Value::Int(y)) | (Value::Int(y), Value::Complex(x)) => Ok(x.im == 0.0 && x.re == *y as f64),
            (Value::Complex(x), Value::Float(y)) | (Value::Float(y), Value::Complex(x)) => Ok(x.im == 0.0 && x.re == *y),
            (Value::Complex(x), Value::Bool(y)) | (Value::Bool(y), Value::Complex(x)) => Ok(x.im == 0.0 && x.re == (*y as i64) as f64),
            (Value::Bool(x), Value::Bool(y)) => Ok(x == y),
            (Value::Int(x), Value::Int(y)) => Ok(x == y),
            (Value::Float(x), Value::Float(y)) => Ok(x == y),
            (Value::Int(x), Value::Float(y)) | (Value::Float(y), Value::Int(x)) => Ok((*x as f64) == *y),
            (Value::Bool(x), Value::Int(y)) | (Value::Int(y), Value::Bool(x)) => Ok((*x as i64) == *y),
            (Value::Bool(x), Value::Float(y)) | (Value::Float(y), Value::Bool(x)) => Ok((*x as i64 as f64) == *y),
            (Value::Str(x), Value::Str(y)) => Ok(x == y),
            (Value::List(x), Value::List(y)) => {
                if Rc::ptr_eq(x, y) {
                    return Ok(true);
                }
                let xv = x.borrow();
                let yv = y.borrow();
                if xv.len() != yv.len() {
                    return Ok(false);
                }
                match (&*xv, &*yv) {
                    (ListData::Ints(a), ListData::Ints(b)) => return Ok(a == b),
                    (ListData::Bools(a), ListData::Bools(b)) => return Ok(a.bytes == b.bytes),
                    _ => {}
                }
                for i in 0..xv.len() {
                    let xi = xv.get(i);
                    let yi = yv.get(i);
                    if !self.values_equal(&xi, &yi)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (Value::Tuple(x), Value::Tuple(y)) => {
                if x.len() != y.len() {
                    return Ok(false);
                }
                for (i, j) in x.iter().zip(y.iter()) {
                    if !self.values_equal(i, j)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (Value::List(_), Value::Tuple(_)) | (Value::Tuple(_), Value::List(_)) => {
                let xv = match a {
                    Value::List(l) => l.borrow().to_vec(),
                    Value::Tuple(t) => t.as_ref().clone(),
                    _ => unreachable!(),
                };
                let yv = match b {
                    Value::List(l) => l.borrow().to_vec(),
                    Value::Tuple(t) => t.as_ref().clone(),
                    _ => unreachable!(),
                };
                if xv.len() != yv.len() {
                    return Ok(false);
                }
                for (i, j) in xv.iter().zip(yv.iter()) {
                    if !self.values_equal(i, j)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (Value::Dict(x), Value::Dict(y)) => {
                let (xd, yd) = (x.borrow(), y.borrow());
                if xd.len() != yd.len() {
                    return Ok(false);
                }
                let entries = xd.entries.clone();
                for (k, v) in entries {
                    let Some(key) = key_of(&k) else { return Ok(false) };
                    let Some(other) = yd.get(&key) else { return Ok(false) };
                    if !self.values_equal(&v, other)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (Value::Set(x), Value::Set(y)) => {
                let (xd, yd) = (x.borrow(), y.borrow());
                if xd.len() != yd.len() {
                    return Ok(false);
                }
                Ok(xd.index.keys().all(|k| yd.index.contains_key(k)))
            }
            (Value::Range(r1), Value::Range(r2)) => {
                let v1: Vec<Value> = self.collect(&Value::Range(r1.clone()))?;
                let v2: Vec<Value> = self.collect(&Value::Range(r2.clone()))?;
                if v1.len() != v2.len() {
                    return Ok(false);
                }
                for (i, j) in v1.iter().zip(v2.iter()) {
                    if !self.values_equal(i, j)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            (Value::Exc(x), Value::Exc(y)) => Ok(x.kind == y.kind && x.message == y.message),
            (Value::Instance(x), Value::Instance(y)) => Ok(Rc::ptr_eq(x, y)),
            (Value::TypeName(x), Value::TypeName(y)) => Ok(x == y),
            (Value::Module(x), Value::Module(y)) => Ok(x == y),
            (Value::UserModule(x), Value::UserModule(y)) => Ok(Rc::ptr_eq(x, y)),
            (Value::Image(x), Value::Image(y)) => Ok(Rc::ptr_eq(x, y)),
            (Value::Regex(x), Value::Regex(y)) => Ok(Rc::ptr_eq(x, y)),
            (Value::Func(x), Value::Func(y)) => Ok(Rc::ptr_eq(x, y)),
            (Value::Class(x), Value::Class(y)) => Ok(Rc::ptr_eq(x, y)),
            _ => Ok(false),
        }
    }

    pub fn compare(&mut self, a: &Value, b: &Value) -> Result<Ordering, Value> {
        if let (Some(x), Some(y)) = (Self::num_of(a), Self::num_of(b)) {
            return Ok(match (x, y) {
                (Num::I(i), Num::I(j)) => i.cmp(&j),
                (x, y) => num_f(&x).partial_cmp(&num_f(&y)).unwrap_or(Ordering::Equal),
            });
        }
        match (a, b) {
            (Value::Str(x), Value::Str(y)) => Ok(x.cmp(y)),
            (Value::List(_), Value::List(_)) | (Value::Tuple(_), Value::Tuple(_)) | (Value::List(_), Value::Tuple(_)) | (Value::Tuple(_), Value::List(_)) => {
                let xv = self.collect(a)?;
                let yv = self.collect(b)?;
                for (i, j) in xv.iter().zip(yv.iter()) {
                    if !self.values_equal(i, j)? {
                        return self.compare(i, j);
                    }
                }
                Ok(xv.len().cmp(&yv.len()))
            }
            _ => self.err("ErreurType", format!("impossible de comparer « {} » et « {} »", a.type_name(), b.type_name())),
        }
    }

    pub fn contains(&mut self, container: &Value, item: &Value) -> Result<bool, Value> {
        match container {
            Value::Str(s) => match item {
                Value::Str(sub) => Ok(s.contains(&***sub)),
                _ => self.err("ErreurType", "« dans » sur une chaîne attend une chaîne"),
            },
            Value::List(l) => {
                let len = l.borrow().len();
                for i in 0..len {
                    let it = l.borrow().get(i);
                    if self.values_equal(&it, item)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Value::Tuple(t) => {
                for it in t.iter() {
                    if self.values_equal(it, item)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Value::Dict(d) => {
                let Some(k) = key_of(item) else { return Ok(false) };
                Ok(d.borrow().contains(&k))
            }
            Value::Set(d) => {
                let Some(k) = key_of(item) else { return Ok(false) };
                Ok(d.borrow().contains(&k))
            }
            Value::Range(r) => {
                let Some(n) = Self::int_of(item) else { return Ok(false) };
                let (a, b, s) = (r.start, r.stop, r.step);
                if s > 0 {
                    Ok(n >= a && n < b && (n - a) % s == 0)
                } else {
                    Ok(n <= a && n > b && (a - n) % (-s) == 0)
                }
            }
            Value::Bytes(b) => match item {
                Value::Int(n) => Ok((0..=255).contains(n) && b.contains(&(*n as u8))),
                Value::Bool(x) => Ok(b.contains(&(*x as u8))),
                Value::Bytes(sub) => Ok(b.windows(sub.len()).any(|w| w == sub.as_slice()) || sub.is_empty()),
                Value::ByteArray(sub) => {
                    let sub = sub.borrow();
                    Ok(b.windows(sub.len()).any(|w| w == sub.as_slice()) || sub.is_empty())
                }
                _ => self.err("ErreurType", "« dans » sur des octets attend un entier ou des octets"),
            },
            Value::ByteArray(b) => {
                let raw = b.borrow().clone();
                match item {
                    Value::Int(n) => Ok((0..=255).contains(n) && raw.contains(&(*n as u8))),
                    Value::Bool(x) => Ok(raw.contains(&(*x as u8))),
                    Value::Bytes(sub) => Ok(raw.windows(sub.len()).any(|w| w == sub.as_slice()) || sub.is_empty()),
                    Value::ByteArray(sub) => {
                        let sub = sub.borrow();
                        Ok(raw.windows(sub.len()).any(|w| w == sub.as_slice()) || sub.is_empty())
                    }
                    _ => self.err("ErreurType", "« dans » sur un tableau d'octets attend un entier ou des octets"),
                }
            }
            _ => self.err("ErreurType", format!("l'objet de type « {} » n'accepte pas « dans »", container.type_name())),
        }
    }

    pub fn as_int_val(&self, v: &Value, what: &str) -> Result<i64, Value> {
        match v {
            Value::Int(n) => Ok(*n),
            Value::Bool(b) => Ok(*b as i64),
            Value::Float(f) => Ok(*f as i64),
            other => self.err("ErreurType", format!("{} : un entier est attendu, pas « {} »", what, other.type_name())),
        }
    }

    pub fn int_of(v: &Value) -> Option<i64> {
        match v {
            Value::Int(n) => Some(*n),
            Value::Bool(b) => Some(*b as i64),
            _ => None,
        }
    }

    // ------------------------------------------------------------------
    // Affichage et formats
    // ------------------------------------------------------------------

    pub fn to_display(&mut self, v: &Value, repr: bool) -> Result<String, Value> {
        Ok(match v {
            Value::None => "Rien".to_string(),
            Value::Ellipsis => "Ellipsis".to_string(),
            Value::Bytes(b) => crate::ext_bytes::format_bytes_repr(b),
            Value::ByteArray(b) => format!("bytearray({})", crate::ext_bytes::format_bytes_repr(&b.borrow())), 
            Value::Complex(c) => crate::extensions::fmt_complex(c.re, c.im),
            Value::MemoryView(mv) => {
                let m = mv.borrow();
                if m.released {
                    "<vue_memoire libérée>".to_string()
                } else {
                    format!("<vue_memoire {} octets>", m.len)
                }
            }
            Value::Property(_) => "<propriete>".to_string(),
            Value::StaticMethod(_) => "<methode_statique>".to_string(),
            Value::ClassMethod(_) => "<methode_classe>".to_string(),
            Value::Bool(b) => if *b { "Vrai" } else { "Faux" }.to_string(),
            Value::Int(n) => n.to_string(),
            Value::Float(f) => fmt_float(*f),
            Value::Str(s) => {
                if repr {
                    repr_str(s)
                } else {
                    s.to_string()
                }
            }
            Value::List(l) => {
                let len = l.borrow().len();
                let mut parts = Vec::with_capacity(len);
                for i in 0..len {
                    let it = l.borrow().get(i);
                    parts.push(self.to_display(&it, true)?);
                }
                format!("[{}]", parts.join(", "))
            }
            Value::Tuple(t) => {
                let mut parts = Vec::with_capacity(t.len());
                for it in t.iter() {
                    parts.push(self.to_display(it, true)?);
                }
                if parts.len() == 1 {
                    format!("({},)", parts[0])
                } else {
                    format!("({})", parts.join(", "))
                }
            }
            Value::Dict(d) => {
                let entries = d.borrow().entries.clone();
                let mut parts = Vec::with_capacity(entries.len());
                for (k, v) in &entries {
                    let ks = self.to_display(k, true)?;
                    let vs = self.to_display(v, true)?;
                    parts.push(format!("{}: {}", ks, vs));
                }
                format!("{{{}}}", parts.join(", "))
            }
            Value::Set(d) => {
                let frozen = d.borrow().frozen;
                let entries = d.borrow().entries.clone();
                if entries.is_empty() {
                    if frozen { "ensemble_fige()".to_string() } else { "ensemble()".to_string() }
                } else {
                    let mut parts = Vec::with_capacity(entries.len());
                    for (k, _) in &entries {
                        parts.push(self.to_display(k, true)?);
                    }
                    if frozen {
                        format!("ensemble_fige({{{}}})", parts.join(", "))
                    } else {
                        format!("{{{}}}", parts.join(", "))
                    }
                }
            }
            Value::Range(r) => format!("intervalle({}, {}, {})", r.start, r.stop, r.step),
            Value::Iter(_) => "<itérateur>".to_string(),
            Value::Func(f) => format!("<fonction {}>", f.name),
            Value::Builtin(n) => format!("<fonction native {}>", n),
            Value::Bound(_) | Value::Method(_) => "<méthode>".to_string(),
            Value::Class(c) => format!("<classe {}>", c.name),
            Value::Instance(inst) => {
                let mut method = if repr {
                    inst.class.find_method("__repr__").or_else(|| inst.class.find_method("__str__"))
                } else {
                    inst.class.find_method("__str__").or_else(|| inst.class.find_method("__repr__"))
                };
                if method.is_none() && repr {
                    method = inst.class.find_method("__str__");
                }
                if let Some(Value::Func(f)) = method {
                    let bound = Value::Bound(Rc::new(BoundFn { recv: v.clone(), func: f }));
                    let r = self.call_value(&bound, Vec::new(), Vec::new())?;
                    if let Value::Str(s) = r {
                        return Ok(s.to_string());
                    }
                    self.to_display(&r, false)?
                } else {
                    format!("<objet {}>", inst.class.name)
                }
            }
            Value::Super(_) => "<super>".to_string(),
            Value::Module(m) => format!("<module {}>", m),
            Value::UserModule(m) => format!("<module {}>", m.name),
            Value::Image(img) => format!("<image {}x{}>", img.width, img.height),
            Value::Regex(r) => format!("<expression /{}/>", r.source()),
            Value::Exc(e) => {
                if repr {
                    format!("{}({})", e.kind, repr_str(&e.message))
                } else if e.message.is_empty() {
                    e.kind.clone()
                } else {
                    e.message.clone()
                }
            }
            Value::Slice(sl) => {
                let f = |x: Option<i64>| x.map(|n| n.to_string()).unwrap_or_default();
                format!("tranche({}:{}:{})", f(sl.start), f(sl.stop), f(sl.step))
            }
            Value::File(f) => format!("<fichier {}>", f.borrow().path),
            Value::Generator(g) => if g.borrow().is_async { "<coroutine>".to_string() } else { "<générateur>".to_string() },
            Value::TypeName(n) => n.to_string(),
        })
    }

    pub fn format_spec(&mut self, v: &Value, spec: &str, conv: Option<char>) -> Result<String, Value> {
        let chars: Vec<char> = spec.chars().collect();
        let mut i = 0usize;
        let mut fill = ' ';
        let mut align: Option<char> = None;
        if chars.len() >= 2 && matches!(chars[1], '<' | '>' | '^') {
            fill = chars[0];
            align = Some(chars[1]);
            i = 2;
        } else if !chars.is_empty() && matches!(chars[0], '<' | '>' | '^') {
            align = Some(chars[0]);
            i = 1;
        }
        let mut zero_pad = false;
        if i < chars.len() && chars[i] == '0' {
            zero_pad = true;
            i += 1;
        }
        let mut plus = false;
        if i < chars.len() && chars[i] == '+' {
            plus = true;
            i += 1;
        }
        let mut width = 0usize;
        while i < chars.len() && chars[i].is_ascii_digit() {
            width = width * 10 + chars[i].to_digit(10).unwrap_or(0) as usize;
            i += 1;
        }
        let mut precision: Option<usize> = None;
        if i < chars.len() && chars[i] == '.' {
            i += 1;
            let mut p = 0usize;
            while i < chars.len() && chars[i].is_ascii_digit() {
                p = p * 10 + chars[i].to_digit(10).unwrap_or(0) as usize;
                i += 1;
            }
            precision = Some(p);
        }
        let ty = if i < chars.len() { Some(chars[i]) } else { None };

        let mut numeric = false;
        let mut base_str: String;
        if conv == Some('r') {
            base_str = self.to_display(v, true)?;
        } else if matches!(ty, Some('f') | Some('e') | Some('E') | Some('%')) {
            let f = match v {
                Value::Int(n) => *n as f64,
                Value::Float(x) => *x,
                Value::Bool(b) => *b as i64 as f64,
                other => {
                    return self.err("ErreurType", format!("format numérique attendu, pas « {} »", other.type_name()))
                }
            };
            let prec = precision.unwrap_or(6);
            numeric = true;
            base_str = match ty {
                Some('e') => fmt_sci(f, prec, false),
                Some('E') => fmt_sci(f, prec, true),
                Some('%') => format!("{:.*}%", prec, f * 100.0),
                _ => format!("{:.*}", prec, f),
            };
        } else if ty == Some('d') {
            let n = self.as_int_val(v, "format d")?;
            numeric = true;
            base_str = n.to_string();
        } else if matches!(ty, Some('x') | Some('X') | Some('o') | Some('b')) {
            let n = self.as_int_val(v, "format entier")?;
            numeric = true;
            base_str = match ty {
                Some('x') => format!("{:x}", n),
                Some('X') => format!("{:X}", n),
                Some('o') => format!("{:o}", n),
                _ => format!("{:b}", n),
            };
        } else if ty.is_none() || ty == Some('s') {
            if let (Value::Float(f), Some(p)) = (v, precision) {
                base_str = format!("{:.*}", p, f);
                numeric = true;
            } else if let (Value::Str(s), Some(p)) = (v, precision) {
                base_str = s.chars().take(p).collect();
            } else {
                base_str = self.to_display(v, false)?;
                numeric = matches!(v, Value::Int(_) | Value::Float(_) | Value::Bool(_));
            }
        } else {
            return self.err("ErreurValeur", format!("spécification de format « {} » non prise en charge", spec));
        }

        if plus && numeric && !base_str.starts_with('-') && !base_str.starts_with('+') {
            base_str.insert(0, '+');
        }
        let len = base_str.chars().count();
        if width > len {
            let pad = width - len;
            if zero_pad && align.is_none() && numeric {
                if base_str.starts_with('-') || base_str.starts_with('+') {
                    let sign = base_str.remove(0);
                    let mut s = String::new();
                    s.push(sign);
                    for _ in 0..pad {
                        s.push('0');
                    }
                    s.push_str(&base_str);
                    return Ok(s);
                }
                let mut s = String::new();
                for _ in 0..pad {
                    s.push('0');
                }
                s.push_str(&base_str);
                return Ok(s);
            }
            let a = align.unwrap_or(if numeric { '>' } else { '<' });
            match a {
                '<' => {
                    for _ in 0..pad {
                        base_str.push(fill);
                    }
                }
                '>' => {
                    let mut s = String::new();
                    for _ in 0..pad {
                        s.push(fill);
                    }
                    s.push_str(&base_str);
                    base_str = s;
                }
                '^' => {
                    let left = pad / 2;
                    let right = pad - left;
                    let mut s = String::new();
                    for _ in 0..left {
                        s.push(fill);
                    }
                    s.push_str(&base_str);
                    for _ in 0..right {
                        s.push(fill);
                    }
                    base_str = s;
                }
                _ => {}
            }
        }
        Ok(base_str)
    }
}

pub fn range_len(start: i64, stop: i64, step: i64) -> usize {
    if step > 0 {
        if start >= stop {
            0
        } else {
            ((stop - start - 1) / step + 1) as usize
        }
    } else if step < 0 {
        if start <= stop {
            0
        } else {
            ((start - stop - 1) / (-step) + 1) as usize
        }
    } else {
        0
    }
}

pub fn num_f(n: &Num) -> f64 {
    match n {
        Num::I(i) => *i as f64,
        Num::F(f) => *f,
    }
}

pub fn fmt_float(f: f64) -> String {
    if f.is_nan() {
        return "nan".to_string();
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    if f == 0.0 {
        return if f.is_sign_negative() { "-0.0".to_string() } else { "0.0".to_string() };
    }
    if f.fract() == 0.0 && f.abs() < 1e16 {
        format!("{:.1}", f)
    } else {
        format!("{}", f)
    }
}

fn fmt_sci(f: f64, prec: usize, upper: bool) -> String {
    let s = format!("{:.*e}", prec, f);
    // Rust écrit « 1.23e2 » ; on rapproche de Python : « 1.23e+02 ».
    if let Some((mant, exp)) = s.split_once('e') {
        let (sign, digits) = if let Some(rest) = exp.strip_prefix('-') {
            ("-", rest)
        } else {
            ("+", exp)
        };
        let digits = if digits.len() < 2 { format!("0{}", digits) } else { digits.to_string() };
        let out = format!("{}e{}{}", mant, sign, digits);
        if upper {
            out.to_uppercase()
        } else {
            out
        }
    } else {
        s
    }
}

pub fn repr_str(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::new();
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}
