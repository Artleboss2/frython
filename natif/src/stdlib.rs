//! Modules natifs Frython : expressions régulières, empreintes SHA-256,
//! fichiers, images, parallélisme. Écrits en Rust, sans dépendance externe.

use crate::builtins::kw;
use crate::crypto::sha256_hex;
use crate::image::{self, ImageV};
use crate::interp::Interpreter;
use crate::regex::Regex;
use crate::value::*;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::sync_channel;

pub fn resolve_builtin(name: &str) -> Option<&'static str> {
    Some(match name {
        "regex" | "re" | "expressions" | "expressions_regulieres" | "expressions_régulières" => "regex",
        "sha" | "sha256" | "empreintes" | "hashlib" | "crypto" | "cryptographie" => "sha",
        "fs" | "os" | "fichiers" | "fichier" | "systeme_fichiers" => "fs",
        "image" | "images" => "image",
        "parallel" | "parallelisme" | "parallélisme" | "threads" | "threading" | "multiprocessing" => "parallel",
        _ => return None,
    })
}

pub fn module_attr(interp: &mut Interpreter, module: &str, name: &str) -> Option<Result<Value, Value>> {
    let b = |s: &str| Ok::<Value, Value>(Value::Builtin(Rc::new(s.to_string())));
    match module {
        "regex" => Some(match name {
            "compiler" | "compile" | "compiler_motif" => b("regex::compiler"),
            "chercher" | "search" | "trouver" => b("regex::chercher"),
            "correspond" | "match" | "correspondre" => b("regex::correspond"),
            "trouver_tous" | "findall" | "find_all" | "tous" => b("regex::trouver_tous"),
            "remplacer" | "sub" | "replace" => b("regex::remplacer"),
            "diviser" | "split" => b("regex::diviser"),
            _ => Err(interp.make_exc("ErreurAttribut", format!("le module « regex » n'a pas d'attribut « {} »", name))),
        }),
        "sha" => Some(match name {
            "sha256" | "empreinte" | "hash" | "hexdigest" => b("sha::sha256"),
            "sha256_fichier" | "hash_fichier" | "sha256_file" => b("sha::sha256_fichier"),
            _ => Err(interp.make_exc("ErreurAttribut", format!("le module « empreintes » n'a pas d'attribut « {} »", name))),
        }),
        "fs" => Some(match name {
            "parcourir" | "walk" | "walkdir" => b("fs::parcourir"),
            "lister" | "listdir" | "ls" => b("fs::lister"),
            "existe" | "exists" => b("fs::existe"),
            "taille" | "size" => b("fs::taille"),
            "nom" | "basename" => b("fs::nom"),
            "extension" | "ext" => b("fs::extension"),
            "lire_texte" | "read_text" | "lire" => b("fs::lire_texte"),
            "ecrire_texte" | "write_text" | "écrire_texte" => b("fs::ecrire_texte"),
            "creer_dossier" | "mkdir" | "créer_dossier" => b("fs::creer_dossier"),
            "supprimer" | "effacer" | "retirer" | "remove" | "rm" => b("fs::supprimer"),
            "joindre" | "join" => b("fs::joindre"),
            "dossier_parent" | "parent" | "dirname" => b("fs::dossier_parent"),
            "dossier_temporaire" | "tempdir" | "tmp" => b("fs::dossier_temporaire"),
            "dossier_personnel" | "dossier_utilisateur" | "home" | "home_dir" => b("fs::dossier_personnel"),
            _ => Err(interp.make_exc("ErreurAttribut", format!("le module « fichiers » n'a pas d'attribut « {} »", name))),
        }),
        "image" => Some(match name {
            "charger" | "load" | "ouvrir" => b("image::charger"),
            "enregistrer" | "save" => b("image::enregistrer"),
            "largeur" | "width" => b("image::largeur"),
            "hauteur" | "height" => b("image::hauteur"),
            "niveaux_gris" | "gris" | "grayscale" => b("image::gris"),
            "flou" | "blur" => b("image::flou"),
            "contours" | "edges" | "sobel" => b("image::contours"),
            "appliquer" | "apply" | "filtrer" => b("image::appliquer"),
            _ => Err(interp.make_exc("ErreurAttribut", format!("le module « image » n'a pas d'attribut « {} »", name))),
        }),
        "parallel" => Some(match name {
            "nb_coeurs" | "cpus" | "cpu_count" => b("parallel::nb_coeurs"),
            "empreintes_fichiers" | "hash_files" => b("parallel::empreintes_fichiers"),
            "analyser_journal" | "analyze_log" | "analyser_log" => b("parallel::analyser_journal"),
            "traiter_images" | "process_images" => b("parallel::traiter_images"),
            _ => Err(interp.make_exc("ErreurAttribut", format!("le module « parallélisme » n'a pas d'attribut « {} »", name))),
        }),
        _ => None,
    }
}

pub fn call_module(
    interp: &mut Interpreter,
    module: &str,
    fname: &str,
    args: Vec<Value>,
    kwargs: Vec<(String, Value)>,
) -> Option<Result<Value, Value>> {
    if !matches!(module, "regex" | "sha" | "fs" | "image" | "parallel") {
        return None;
    }
    Some(dispatch(interp, module, fname, &args, &kwargs))
}

fn s_arg(interp: &Interpreter, args: &[Value], i: usize, what: &str) -> Result<String, Value> {
    match args.get(i) {
        Some(Value::Str(s)) => Ok(s.to_string()),
        Some(other) => interp.err("ErreurType", format!("{} : une chaîne est attendue, pas « {} »", what, other.type_name())),
        None => interp.err("ErreurType", format!("{} : argument manquant", what)),
    }
}

fn i_arg(interp: &Interpreter, args: &[Value], i: usize, what: &str, default: Option<i64>) -> Result<i64, Value> {
    match args.get(i) {
        Some(Value::Int(n)) => Ok(*n),
        Some(Value::Bool(b)) => Ok(*b as i64),
        Some(other) => interp.err("ErreurType", format!("{} : un entier est attendu, pas « {} »", what, other.type_name())),
        None => match default {
            Some(d) => Ok(d),
            None => interp.err("ErreurType", format!("{} : argument manquant", what)),
        },
    }
}

fn img_arg<'a>(interp: &Interpreter, args: &'a [Value], i: usize, what: &str) -> Result<&'a Rc<ImageV>, Value> {
    match args.get(i) {
        Some(Value::Image(img)) => Ok(img),
        Some(other) => interp.err("ErreurType", format!("{} : une image est attendue, pas « {} »", what, other.type_name())),
        None => interp.err("ErreurType", format!("{} : argument manquant", what)),
    }
}

fn string_list(interp: &mut Interpreter, v: &Value, what: &str) -> Result<Vec<String>, Value> {
    Ok(string_values(interp, v, what)?.into_iter().map(|s| s.as_str().to_string()).collect())
}

fn string_values(interp: &mut Interpreter, v: &Value, what: &str) -> Result<Vec<Rc<String>>, Value> {
    let items = interp.collect(v).map_err(|_| interp.make_exc("ErreurType", format!("{} : une liste de chaînes est attendue", what)))?;
    let mut out = Vec::with_capacity(items.len());
    for it in items {
        match it {
            Value::Str(s) => out.push(s),
            other => return interp.err("ErreurType", format!("{} : chaîne attendue, pas « {} »", what, other.type_name())),
        }
    }
    Ok(out)
}

fn dispatch(interp: &mut Interpreter, module: &str, fname: &str, args: &[Value], kwargs: &[(String, Value)]) -> Result<Value, Value> {
    match (module, fname) {
        // ------------------------- regex -------------------------
        ("regex", "compiler") => {
            let pat = s_arg(interp, args, 0, "regex.compiler")?;
            let re = interp.get_regex(&pat)?;
            Ok(Value::Regex(re))
        }
        ("regex", "chercher") => {
            let (re, text) = regex_and_text(interp, args, "regex.chercher", true)?;
            match re.find(&text) {
                Some(s) => Ok(Value::str(s)),
                None => Ok(Value::None),
            }
        }
        ("regex", "correspond") => {
            let (re, text) = regex_and_text(interp, args, "regex.correspond", true)?;
            let ok = match re.captures_ranges(&text) {
                Some(caps) => caps.get(0).and_then(|x| *x).map(|(a, b)| a == 0 && b == text.len()).unwrap_or(false),
                None => false,
            };
            Ok(Value::Bool(ok))
        }
        ("regex", "trouver_tous") => {
            let (re, text) = regex_and_text(interp, args, "regex.trouver_tous", true)?;
            Ok(list_val(re.find_all(&text).into_iter().map(Value::str).collect()))
        }
        ("regex", "remplacer") => {
            let (re, text) = regex_and_text(interp, args, "regex.remplacer", true)?;
            let rep = s_arg(interp, args, 2, "regex.remplacer")?;
            Ok(Value::str(re.replace(&text, &rep)))
        }
        ("regex", "diviser") => {
            let (re, text) = regex_and_text(interp, args, "regex.diviser", true)?;
            Ok(list_val(re.split(&text).into_iter().map(Value::str).collect()))
        }

        // ------------------------- sha -------------------------
        ("sha", "sha256") => {
            let text = match args.get(0) {
                Some(Value::Str(s)) => s.to_string(),
                Some(other) => return interp.err("ErreurType", format!("sha256 : une chaîne est attendue, pas « {} »", other.type_name())),
                None => return interp.err("ErreurType", "sha256 : argument manquant"),
            };
            Ok(Value::str(sha256_hex(text.as_bytes())))
        }
        ("sha", "sha256_fichier") => {
            let path = match args.get(0) {
                Some(Value::Str(s)) => s.to_string(),
                Some(Value::Str(_)) => unreachable!(),
                Some(other) => return interp.err("ErreurType", format!("sha256_fichier : un chemin est attendu, pas « {} »", other.type_name())),
                None => return interp.err("ErreurType", "sha256_fichier : argument manquant"),
            };
            match crate::crypto::sha256_file_hex(Path::new(&path)) {
                Ok(h) => Ok(Value::str(h)),
                Err(e) => interp.err("ErreurFichier", format!("sha256_fichier : {} : {}", path, e)),
            }
        }

        // ------------------------- fs -------------------------
        ("fs", "parcourir") => {
            let dir = s_arg(interp, args, 0, "fichiers.parcourir")?;
            let mut out = Vec::new();
            let root = PathBuf::from(&dir);
            if !root.is_dir() {
                return interp.err("ErreurFichier", format!("dossier introuvable : « {} »", dir));
            }
            let mut stack = vec![root];
            while let Some(d) = stack.pop() {
                let rd = match std::fs::read_dir(&d) {
                    Ok(r) => r,
                    Err(e) => return interp.err("ErreurFichier", format!("lecture du dossier « {} » impossible : {}", d.display(), e)),
                };
                for ent in rd.flatten() {
                    let p = ent.path();
                    let ft = match ent.file_type() {
                        Ok(t) => t,
                        Err(_) => continue,
                    };
                    if ft.is_dir() && !ft.is_symlink() {
                        stack.push(p);
                    } else if ft.is_file() {
                        out.push(p.to_string_lossy().to_string());
                    }
                }
            }
            out.sort();
            Ok(list_val(out.into_iter().map(Value::str).collect()))
        }
        ("fs", "lister") => {
            let dir = s_arg(interp, args, 0, "fichiers.lister")?;
            let rd = match std::fs::read_dir(&dir) {
                Ok(r) => r,
                Err(e) => return interp.err("ErreurFichier", format!("lecture du dossier « {} » impossible : {}", dir, e)),
            };
            let mut names: Vec<String> = rd
                .flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            names.sort();
            Ok(list_val(names.into_iter().map(Value::str).collect()))
        }
        ("fs", "existe") => {
            let p = s_arg(interp, args, 0, "fichiers.existe")?;
            Ok(Value::Bool(Path::new(&p).exists()))
        }
        ("fs", "taille") => {
            let p = s_arg(interp, args, 0, "fichiers.taille")?;
            match std::fs::metadata(&p) {
                Ok(m) => Ok(Value::Int(m.len() as i64)),
                Err(e) => interp.err("ErreurFichier", format!("fichiers.taille : {} : {}", p, e)),
            }
        }
        ("fs", "nom") => {
            let p = s_arg(interp, args, 0, "fichiers.nom")?;
            Ok(Value::str(Path::new(&p).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()))
        }
        ("fs", "extension") => {
            let p = s_arg(interp, args, 0, "fichiers.extension")?;
            Ok(Value::str(Path::new(&p).extension().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()))
        }
        ("fs", "lire_texte") => {
            let p = s_arg(interp, args, 0, "fichiers.lire_texte")?;
            match std::fs::read_to_string(&p) {
                Ok(s) => Ok(Value::str(s)),
                Err(e) => interp.err("ErreurFichier", format!("fichiers.lire_texte : {} : {}", p, e)),
            }
        }
        ("fs", "ecrire_texte") => {
            let p = s_arg(interp, args, 0, "fichiers.ecrire_texte")?;
            let text = s_arg(interp, args, 1, "fichiers.ecrire_texte")?;
            match std::fs::write(&p, text.as_bytes()) {
                Ok(()) => Ok(Value::None),
                Err(e) => interp.err("ErreurFichier", format!("fichiers.ecrire_texte : {} : {}", p, e)),
            }
        }
        ("fs", "creer_dossier") => {
            let p = s_arg(interp, args, 0, "fichiers.creer_dossier")?;
            match std::fs::create_dir_all(&p) {
                Ok(()) => Ok(Value::None),
                Err(e) => interp.err("ErreurFichier", format!("fichiers.creer_dossier : {} : {}", p, e)),
            }
        }
        ("fs", "supprimer") => {
            let p = s_arg(interp, args, 0, "fichiers.supprimer")?;
            let path = Path::new(&p);
            if !path.exists() {
                return Ok(Value::None);
            }
            let res = if path.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) };
            match res {
                Ok(()) => Ok(Value::None),
                Err(e) => interp.err("ErreurFichier", format!("fichiers.supprimer : {} : {}", p, e)),
            }
        }
        ("fs", "joindre") => {
            let a = s_arg(interp, args, 0, "fichiers.joindre")?;
            let b = s_arg(interp, args, 1, "fichiers.joindre")?;
            Ok(Value::str(Path::new(&a).join(&b).to_string_lossy().to_string()))
        }
        ("fs", "dossier_parent") => {
            let p = s_arg(interp, args, 0, "fichiers.dossier_parent")?;
            Ok(Value::str(Path::new(&p).parent().map(|x| x.to_string_lossy().to_string()).unwrap_or_default()))
        }
        ("fs", "dossier_temporaire") => Ok(Value::str(std::env::temp_dir().to_string_lossy().to_string())),
        ("fs", "dossier_personnel") => {
            let home = std::env::var("USERPROFILE")
                .or_else(|_| std::env::var("HOME"))
                .unwrap_or_else(|_| ".".to_string());
            Ok(Value::str(home))
        }

        // ------------------------- image -------------------------
        ("image", "charger") => {
            let p = s_arg(interp, args, 0, "image.charger")?;
            match image::load_ppm(&p) {
                Ok(img) => Ok(Value::Image(Rc::new(img))),
                Err(e) => interp.err("ErreurValeur", e),
            }
        }
        ("image", "enregistrer") => {
            let img = img_arg(interp, args, 0, "image.enregistrer")?;
            let p = s_arg(interp, args, 1, "image.enregistrer")?;
            match image::save_ppm(img, &p) {
                Ok(()) => Ok(Value::None),
                Err(e) => interp.err("ErreurFichier", e),
            }
        }
        ("image", "largeur") => Ok(Value::Int(img_arg(interp, args, 0, "image.largeur")?.width as i64)),
        ("image", "hauteur") => Ok(Value::Int(img_arg(interp, args, 0, "image.hauteur")?.height as i64)),
        ("image", "gris") => Ok(Value::Image(Rc::new(image::grayscale(img_arg(interp, args, 0, "image.niveaux_gris")?)))),
        ("image", "flou") => Ok(Value::Image(Rc::new(image::blur(img_arg(interp, args, 0, "image.flou")?)))),
        ("image", "contours") => Ok(Value::Image(Rc::new(image::edges(img_arg(interp, args, 0, "image.contours")?)))),
        ("image", "appliquer") => {
            let img = img_arg(interp, args, 0, "image.appliquer")?;
            let filter = s_arg(interp, args, 1, "image.appliquer")?;
            match image::apply_filter(img, &filter) {
                Ok(out) => Ok(Value::Image(Rc::new(out))),
                Err(e) => interp.err("ErreurValeur", e),
            }
        }

        // ------------------------- parallel -------------------------
        ("parallel", "nb_coeurs") => {
            let n = std::thread::available_parallelism().map(|n| n.get() as i64).unwrap_or(1);
            Ok(Value::Int(n))
        }
        ("parallel", "empreintes_fichiers") => {
            let seq = match args.get(0) {
                Some(v) => v.clone(),
                None => return interp.err("ErreurType", "parallelisme.empreintes_fichiers : argument manquant"),
            };
            let paths = string_values(interp, &seq, "parallelisme.empreintes_fichiers")?;
            let path_refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
            let ncpu = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
            let env_threads = std::env::var("FRYTHON_THREADS").ok().and_then(|v| v.parse::<usize>().ok());
            let nthreads = env_threads.unwrap_or((ncpu * 4).clamp(4, 16)).min(path_refs.len()).max(1);
            let d = dict_rc();
            let mut err: Option<String> = None;
            let next_item = std::sync::atomic::AtomicUsize::new(0);
            const LOT: usize = 32;
            std::thread::scope(|scope| {
                let mut handles = Vec::new();
                for _ in 0..nthreads {
                    let refs = &path_refs;
                    let next_item = &next_item;
                    handles.push(scope.spawn(move || -> Result<Vec<(usize, String)>, String> {
                        let mut out: Vec<(usize, String)> = Vec::with_capacity(refs.len() / nthreads + LOT);
                        let mut buf: Vec<u8> = vec![0u8; 64 * 1024];
                        let mut wide: Vec<u16> = Vec::with_capacity(260);
                        loop {
                            let base = next_item.fetch_add(LOT, std::sync::atomic::Ordering::Relaxed);
                            if base >= refs.len() {
                                break;
                            }
                            let end = (base + LOT).min(refs.len());
                            for (offset, p) in refs[base..end].iter().enumerate() {
                                match hash_file_fast(p, &mut buf, &mut wide) {
                                    Ok(h) => out.push((base + offset, h)),
                                    Err(e) => return Err(format!("{} : {}", p, e)),
                                }
                            }
                        }
                        Ok(out)
                    }));
                }
                for h in handles {
                    match h.join() {
                        Ok(Ok(v)) => {
                            let mut b = d.borrow_mut();
                            for (idx, hash) in v {
                                b.insert(Value::Str(paths[idx].clone()), Value::str(hash));
                            }
                        }
                        Ok(Err(e)) => {
                            if err.is_none() {
                                err = Some(e);
                            }
                        }
                        Err(_) => {
                            if err.is_none() {
                                err = Some("échec d'un thread de calcul".to_string());
                            }
                        }
                    }
                }
            });
            if let Some(e) = err {
                return interp.err("ErreurFichier", format!("empreintes_fichiers : {}", e));
            }
            Ok(Value::Dict(d))
        }
        ("parallel", "analyser_journal") => {
            let path = s_arg(interp, args, 0, "parallelisme.analyser_journal")?;
            let motif = match args.get(1) {
                Some(Value::Regex(r)) => r.clone(),
                Some(Value::Str(s)) => interp.get_regex(s)?,
                Some(other) => return interp.err("ErreurType", format!("analyser_journal : motif invalide « {} »", other.type_name())),
                None => return interp.err("ErreurType", "analyser_journal : motif manquant"),
            };
            let ip_g = match kw(kwargs, &["groupe_ip", "ip_group"]) {
                Some(Value::Int(n)) => n,
                Some(_) => return interp.err("ErreurType", "groupe_ip doit être un entier"),
                None => i_arg(interp, args, 2, "analyser_journal.groupe_ip", Some(1))?,
            };
            let st_g = match kw(kwargs, &["groupe_statut", "status_group"]) {
                Some(Value::Int(n)) => n,
                Some(_) => return interp.err("ErreurType", "groupe_statut doit être un entier"),
                None => i_arg(interp, args, 3, "analyser_journal.groupe_statut", Some(4))?,
            };
            let cible = match kw(kwargs, &["statut_cible", "target_status"]) {
                Some(Value::Int(n)) => n,
                Some(_) => return interp.err("ErreurType", "statut_cible doit être un entier"),
                None => i_arg(interp, args, 4, "analyser_journal.statut_cible", Some(404))?,
            };
            if ip_g < 0 || st_g < 0 {
                return interp.err("ErreurValeur", "les numéros de groupe doivent être positifs");
            }
            let file = match std::fs::File::open(&path) {
                Ok(f) => f,
                Err(e) => return interp.err("ErreurFichier", format!("analyser_journal : {} : {}", path, e)),
            };
            let mut reader = BufReader::with_capacity(256 * 1024, file);
            let ncpu = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
            let nthreads = ncpu.max(1);
            let re_ref: &Regex = motif.as_ref();
            let fast_log = is_fast_combined_log_motif(motif.source()) && ip_g == 1 && st_g == 2;
            let mut total_lines: usize = 0;
            let mut total_err: u64 = 0;
            let mut total_ips: HashMap<String, u64> = HashMap::new();
            let mut failed: Option<String> = None;
            let mut read_error: Option<String> = None;
            const BATCH_LINES: usize = 1024;
            const BATCH_BYTES: usize = 128 * 1024;
            std::thread::scope(|scope| {
                let mut senders = Vec::with_capacity(nthreads);
                let mut handles = Vec::with_capacity(nthreads);
                for _ in 0..nthreads {
                    let (tx, rx) = sync_channel::<Vec<u8>>(2);
                    senders.push(tx);
                    let re = re_ref;
                    let ip_g = ip_g as usize;
                    let st_g = st_g as usize;
                    handles.push(scope.spawn(move || -> (u64, u64, HashMap<String, u64>) {
                        let mut lines = 0u64;
                        let mut errors = 0u64;
                        let mut ips: HashMap<String, u64> = HashMap::new();
                        let mut caps: Vec<Option<(usize, usize)>> = Vec::with_capacity(8);
                        while let Ok(batch) = rx.recv() {
                            if fast_log {
                                let mut start = 0usize;
                                let n = batch.len();
                                while start < n {
                                    let end = batch[start..].iter().position(|&b| b == b'\n').map(|p| start + p).unwrap_or(n);
                                    let mut line = &batch[start..end];
                                    if line.last() == Some(&b'\r') {
                                        line = &line[..line.len() - 1];
                                    }
                                    start = if end < n { end + 1 } else { n };
                                    lines += 1;
                                    if let Some((ip, status)) = parse_fast_log_line(line) {
                                        if status == cible {
                                            errors += 1;
                                        }
                                        let ip = unsafe { std::str::from_utf8_unchecked(ip) };
                                        if let Some(c) = ips.get_mut(ip) {
                                            *c += 1;
                                        } else {
                                            ips.insert(ip.to_string(), 1);
                                        }
                                        continue;
                                    }
                                    let text = String::from_utf8_lossy(line);
                                    if !re.capture_ranges_into(&text, &mut caps) {
                                        continue;
                                    }
                                    let ip = caps.get(ip_g).and_then(|x| *x).and_then(|(a, b)| text.get(a..b));
                                    let status = caps
                                        .get(st_g)
                                        .and_then(|x| *x)
                                        .and_then(|(a, b)| text.get(a..b))
                                        .and_then(|s| s.trim().parse::<i64>().ok());
                                    if status == Some(cible) {
                                        errors += 1;
                                    }
                                    if let Some(ip) = ip {
                                        if let Some(c) = ips.get_mut(ip) {
                                            *c += 1;
                                        } else {
                                            ips.insert(ip.to_string(), 1);
                                        }
                                    }
                                }
                                continue;
                            }
                            let text = String::from_utf8_lossy(&batch);
                            for line in text.lines() {
                                lines += 1;
                                if !re.capture_ranges_into(line, &mut caps) {
                                    continue;
                                }
                                let ip = caps.get(ip_g).and_then(|x| *x).and_then(|(a, b)| line.get(a..b));
                                let status = caps
                                    .get(st_g)
                                    .and_then(|x| *x)
                                    .and_then(|(a, b)| line.get(a..b))
                                    .and_then(|s| s.trim().parse::<i64>().ok());
                                if status == Some(cible) {
                                    errors += 1;
                                }
                                if let Some(ip) = ip {
                                    if let Some(c) = ips.get_mut(ip) {
                                        *c += 1;
                                    } else {
                                        ips.insert(ip.to_string(), 1);
                                    }
                                }
                            }
                        }
                        (lines, errors, ips)
                    }));
                }
                let mut batch: Vec<u8> = Vec::with_capacity(BATCH_BYTES + 4096);
                let mut batch_lines = 0usize;
                let mut line_buf: Vec<u8> = Vec::with_capacity(512);
                let mut next_worker = 0usize;
                loop {
                    line_buf.clear();
                    match reader.read_until(b'\n', &mut line_buf) {
                        Ok(0) => break,
                        Ok(_) => {
                            batch.extend_from_slice(&line_buf);
                            batch_lines += 1;
                            if batch_lines >= BATCH_LINES || batch.len() >= BATCH_BYTES {
                                let payload = std::mem::replace(&mut batch, Vec::with_capacity(BATCH_BYTES + 4096));
                                batch_lines = 0;
                                if senders[next_worker].send(payload).is_err() {
                                    if failed.is_none() {
                                        failed = Some("échec d'un thread d'analyse".to_string());
                                    }
                                    break;
                                }
                                next_worker = (next_worker + 1) % nthreads;
                            }
                        }
                        Err(e) => {
                            read_error = Some(format!("{} : {}", path, e));
                            break;
                        }
                    }
                }
                if batch_lines > 0 && read_error.is_none() && failed.is_none() {
                    let _ = senders[next_worker].send(batch);
                }
                drop(senders);
                drop(line_buf);
                for h in handles {
                    match h.join() {
                        Ok((lines, errs, mut ips)) => {
                            total_lines += lines as usize;
                            total_err += errs;
                            for (ip, c) in ips.drain() {
                                *total_ips.entry(ip).or_insert(0) += c;
                            }
                        }
                        Err(_) => {
                            if failed.is_none() {
                                failed = Some("échec d'un thread d'analyse".to_string());
                            }
                        }
                    }
                }
            });
            if let Some(e) = read_error {
                return interp.err("ErreurFichier", format!("analyser_journal : {}", e));
            }
            if let Some(e) = failed {
                return interp.err("ErreurRuntime", e);
            }
            let mut top: Vec<(String, u64)> = total_ips.iter().map(|(k, v)| (k.clone(), *v)).collect();
            top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            top.truncate(10);
            let nthreads = ncpu.min(total_lines).max(1);
            let d = dict_rc();
            {
                let mut b = d.borrow_mut();
                b.insert(Value::str("lignes"), Value::Int(total_lines as i64));
                b.insert(Value::str("erreurs"), Value::Int(total_err as i64));
                b.insert(Value::str("threads"), Value::Int(nthreads as i64));
                let ips_d = dict_rc();
                for (ip, c) in &total_ips {
                    ips_d.borrow_mut().insert(Value::str(ip.clone()), Value::Int(*c as i64));
                }
                b.insert(Value::str("ips"), Value::Dict(ips_d));
                let top_list: Vec<Value> = top
                    .into_iter()
                    .map(|(ip, c)| tuple_val(vec![Value::str(ip), Value::Int(c as i64)]))
                    .collect();
                b.insert(Value::str("top"), list_val(top_list));
            }
            Ok(Value::Dict(d))
        }
        ("parallel", "traiter_images") => {
            let seq = match args.get(0) {
                Some(v) => v.clone(),
                None => return interp.err("ErreurType", "parallelisme.traiter_images : argument manquant"),
            };
            let paths = string_list(interp, &seq, "parallelisme.traiter_images")?;
            let filter = s_arg(interp, args, 1, "parallelisme.traiter_images")?;
            let outdir = s_arg(interp, args, 2, "parallelisme.traiter_images")?;
            if let Err(e) = std::fs::create_dir_all(&outdir) {
                return interp.err("ErreurFichier", format!("impossible de créer « {} » : {}", outdir, e));
            }
            let ncpu = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
            let nthreads = ncpu.min(paths.len()).max(1);
            let chunk = (paths.len() + nthreads - 1) / nthreads;
            let mut done = 0i64;
            let mut err: Option<String> = None;
            std::thread::scope(|scope| {
                let mut handles = Vec::new();
                for part in paths.chunks(chunk.max(1)) {
                    let filter = filter.clone();
                    let outdir = outdir.clone();
                    handles.push(scope.spawn(move || -> Result<usize, String> {
                        let mut n = 0usize;
                        for p in part {
                            let img = image::load_ppm(p)?;
                            let filtered = image::apply_filter(&img, &filter)?;
                            let name = Path::new(p).file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_else(|| "image.ppm".to_string());
                            let dest = Path::new(&outdir).join(name);
                            image::save_ppm(&filtered, &dest.to_string_lossy())?;
                            n += 1;
                        }
                        Ok(n)
                    }));
                }
                for h in handles {
                    match h.join() {
                        Ok(Ok(n)) => done += n as i64,
                        Ok(Err(e)) => {
                            if err.is_none() {
                                err = Some(e);
                            }
                        }
                        Err(_) => {
                            if err.is_none() {
                                err = Some("échec d'un thread de traitement d'images".to_string());
                            }
                        }
                    }
                }
            });
            if let Some(e) = err {
                return interp.err("ErreurFichier", e);
            }
            Ok(Value::Int(done))
        }
        _ => interp.err("ErreurAttribut", format!("fonction « {} » inconnue dans le module « {} »", fname, module)),
    }
}

/// Lecture d'un fichier pour empreinte. Sur Windows, appelle directement
/// CreateFileW/ReadFile avec un tampon UTF-16 réutilisé pour éviter les
/// allocations de conversion de chemin à chaque fichier. Retourne le nombre
/// d'octets lus dans `buf` ; les fichiers de 64 Kio ou plus passent par le
/// chemin standard qui lit tout le contenu.
#[cfg(windows)]
#[cfg(windows)]
fn hash_file_fast(path: &str, buf: &mut Vec<u8>, wide: &mut Vec<u16>) -> Result<String, String> {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateFileW(name: *const u16, access: u32, share: u32, sa: *mut c_void, disp: u32, flags: u32, tmpl: *mut c_void) -> *mut c_void;
        fn GetFileSizeEx(h: *mut c_void, size: *mut i64) -> i32;
        fn CreateFileMappingW(h: *mut c_void, attr: *mut c_void, prot: u32, hi: u32, lo: u32, name: *const u16) -> *mut c_void;
        fn MapViewOfFile(h: *mut c_void, access: u32, hi: u32, lo: u32, n: usize) -> *mut c_void;
        fn UnmapViewOfFile(p: *const c_void) -> i32;
        fn CloseHandle(h: *mut c_void) -> i32;
    }
    wide.clear();
    wide.extend(path.encode_utf16());
    wide.push(0);
    unsafe {
        let handle = CreateFileW(wide.as_ptr(), 0x1, 7, std::ptr::null_mut(), 3, 0x80, std::ptr::null_mut());
        if handle as isize == -1 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let mut size: i64 = 0;
        if GetFileSizeEx(handle, &mut size) == 0 {
            let e = std::io::Error::last_os_error().to_string();
            CloseHandle(handle);
            return Err(e);
        }
        if size == 0 {
            CloseHandle(handle);
            return Ok(sha256_hex(&[]));
        }
        // Projection mémoire pour les fichiers de taille raisonnable : évite
        // une copie kernel et hache directement les octets projetés.
        if size > 0 && size <= 512 * 1024 * 1024 {
            let mapping = CreateFileMappingW(handle, std::ptr::null_mut(), 2, 0, 0, std::ptr::null());
            if !mapping.is_null() && mapping as isize != -1 {
                let ptr = MapViewOfFile(mapping, 4, 0, 0, 0);
                if !ptr.is_null() {
                    let data = std::slice::from_raw_parts(ptr as *const u8, size as usize);
                    let h = sha256_hex(data);
                    UnmapViewOfFile(ptr);
                    CloseHandle(mapping);
                    CloseHandle(handle);
                    return Ok(h);
                }
                CloseHandle(mapping);
            }
        }
        CloseHandle(handle);
    }
    if buf.len() < 64 * 1024 {
        *buf = vec![0u8; 64 * 1024];
    }
    let n = read_for_hash(path, buf, wide)?;
    Ok(sha256_hex(&buf[..n]))
}

#[cfg(not(windows))]
fn hash_file_fast(path: &str, buf: &mut Vec<u8>, wide: &mut Vec<u16>) -> Result<String, String> {
    let n = read_for_hash(path, buf, wide)?;
    Ok(sha256_hex(&buf[..n]))
}

fn read_for_hash(path: &str, buf: &mut Vec<u8>, wide: &mut Vec<u16>) -> Result<usize, String> {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateFileW(name: *const u16, access: u32, share: u32, sa: *mut c_void, disp: u32, flags: u32, tmpl: *mut c_void) -> *mut c_void;
        fn ReadFile(h: *mut c_void, buf: *mut c_void, n: u32, got: *mut u32, ov: *mut c_void) -> i32;
        fn CloseHandle(h: *mut c_void) -> i32;
    }
    wide.clear();
    wide.extend(path.encode_utf16());
    wide.push(0);
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            0x1,
            7,
            std::ptr::null_mut(),
            3,
            0x80,
            std::ptr::null_mut(),
        )
    };
    if handle as isize == -1 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    let mut got: u32 = 0;
    let ok = unsafe {
        ReadFile(
            handle,
            buf.as_mut_ptr() as *mut c_void,
            buf.len() as u32,
            &mut got,
            std::ptr::null_mut(),
        )
    };
    let err = if ok == 0 { Some(std::io::Error::last_os_error()) } else { None };
    unsafe {
        CloseHandle(handle);
    }
    if let Some(e) = err {
        return Err(e.to_string());
    }
    let n = got as usize;
    if n == buf.len() {
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        if data.len() > buf.len() {
            *buf = data;
        } else {
            buf[..data.len()].copy_from_slice(&data);
        }
        return Ok(buf.len());
    }
    Ok(n)
}

#[cfg(not(windows))]
fn read_for_hash(path: &str, buf: &mut Vec<u8>, _wide: &mut Vec<u16>) -> Result<usize, String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut n = f.read(buf).map_err(|e| e.to_string())?;
    if n == buf.len() {
        f.read_to_end(buf).map_err(|e| e.to_string())?;
        n = buf.len();
    }
    Ok(n)
}

fn is_fast_combined_log_motif(src: &str) -> bool {
    src == r#"^(\d+\.\d+\.\d+\.\d+) - - \[[^\]]+\] "(?:GET|POST) [^"]*" (\d{3})"#
}

/// Analyse rapide d'une ligne de journal combiné, sans expression régulière.
#[inline]
fn parse_fast_log_line(line: &[u8]) -> Option<(&[u8], i64)> {
    let sp = line.iter().position(|&b| b == b' ')?;
    let ip = &line[..sp];
    let mut groups = 0u8;
    let mut digits = 0usize;
    for &b in ip {
        if b.is_ascii_digit() {
            digits += 1;
        } else if b == b'.' {
            if digits == 0 {
                return None;
            }
            groups += 1;
            digits = 0;
        } else {
            return None;
        }
    }
    if groups != 3 || digits == 0 {
        return None;
    }
    let rest = &line[sp..];
    if !rest.starts_with(b" - - [") {
        return None;
    }
    let after = &rest[6..];
    let bracket = after.iter().position(|&b| b == b']')?;
    if bracket == 0 || !after[bracket..].starts_with(b"] \"") {
        return None;
    }
    let tail = &after[bracket + 3..];
    let method_len = if tail.starts_with(b"GET ") {
        3
    } else if tail.starts_with(b"POST ") {
        4
    } else {
        return None;
    };
    let path_start = method_len + 1;
    let quote = tail[path_start..].iter().position(|&b| b == b'"')? + path_start;
    let st_start = quote + 1;
    if tail.get(st_start) != Some(&b' ') {
        return None;
    }
    let ds = tail.get(st_start + 1..st_start + 4)?;
    if !ds.iter().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let status = (ds[0] - b'0') as i64 * 100 + (ds[1] - b'0') as i64 * 10 + (ds[2] - b'0') as i64;
    Some((ip, status))
}

fn regex_and_text(interp: &mut Interpreter, args: &[Value], what: &str, pattern_first: bool) -> Result<(Rc<Regex>, String), Value> {
    let (re, t_idx) = if pattern_first {
        match args.get(0) {
            Some(Value::Regex(r)) => (r.clone(), 1),
            Some(Value::Str(s)) => (interp.get_regex(s)?, 1),
            Some(other) => return interp.err("ErreurType", format!("{} : motif invalide « {} »", what, other.type_name())),
            None => return interp.err("ErreurType", format!("{} : motif manquant", what)),
        }
    } else {
        match args.get(0) {
            Some(Value::Regex(r)) => (r.clone(), 1),
            Some(Value::Str(s)) => (interp.get_regex(s)?, 1),
            _ => return interp.err("ErreurType", format!("{} : motif invalide", what)),
        }
    };
    let text = match args.get(t_idx) {
        Some(Value::Str(s)) => s.to_string(),
        Some(other) => return interp.err("ErreurType", format!("{} : texte attendu, pas « {} »", what, other.type_name())),
        None => return interp.err("ErreurType", format!("{} : texte manquant", what)),
    };
    Ok((re, text))
}

impl Interpreter {
    pub fn get_regex(&mut self, pattern: &str) -> Result<Rc<Regex>, Value> {
        if let Some(r) = self.regex_cache.get(pattern) {
            return Ok(r.clone());
        }
        match Regex::compile(pattern) {
            Ok(r) => {
                let rc = Rc::new(r);
                self.regex_cache.insert(pattern.to_string(), rc.clone());
                Ok(rc)
            }
            Err(e) => self.err("ErreurValeur", format!("expression régulière invalide « {} » : {}", pattern, e)),
        }
    }

    pub fn regex_method(&mut self, re: Rc<Regex>, name: &str, args: &[Value]) -> Result<Value, Value> {
        let text = match args.get(0) {
            Some(Value::Str(s)) => s.to_string(),
            Some(other) => return self.err("ErreurType", format!("regex.{} : texte attendu, pas « {} »", name, other.type_name())),
            None => return self.err("ErreurType", format!("regex.{} : texte manquant", name)),
        };
        match name {
            "chercher" | "search" | "trouver" => Ok(match re.find(&text) {
                Some(s) => Value::str(s),
                None => Value::None,
            }),
            "correspond" | "match" => {
                let ok = match re.captures_ranges(&text) {
                    Some(caps) => caps.get(0).and_then(|x| *x).map(|(a, b)| a == 0 && b == text.len()).unwrap_or(false),
                    None => false,
                };
                Ok(Value::Bool(ok))
            }
            "trouver_tous" | "findall" | "find_all" => Ok(list_val(re.find_all(&text).into_iter().map(Value::str).collect())),
            "remplacer" | "sub" | "replace" => {
                let rep = match args.get(1) {
                    Some(Value::Str(s)) => s.to_string(),
                    Some(other) => return self.err("ErreurType", format!("regex.remplacer : remplacement invalide « {} »", other.type_name())),
                    None => return self.err("ErreurType", "regex.remplacer : remplacement manquant"),
                };
                Ok(Value::str(re.replace(&text, &rep)))
            }
            "diviser" | "split" => Ok(list_val(re.split(&text).into_iter().map(Value::str).collect())),
            "groupes" | "groups" => Ok(Value::Int(re.group_count() as i64)),
            "motif" | "pattern" | "source" => Ok(Value::str(re.source().to_string())),
            _ => self.err("ErreurAttribut", format!("l'expression régulière n'a pas de méthode « {} »", name)),
        }
    }

    pub fn image_method(&mut self, img: Rc<ImageV>, name: &str, args: &[Value]) -> Result<Value, Value> {
        match name {
            "largeur" | "width" => Ok(Value::Int(img.width as i64)),
            "hauteur" | "height" => Ok(Value::Int(img.height as i64)),
            "enregistrer" | "save" => {
                let path = s_arg(self, args, 0, "image.enregistrer")?;
                match image::save_ppm(&img, &path) {
                    Ok(()) => Ok(Value::None),
                    Err(e) => self.err("ErreurFichier", e),
                }
            }
            "gris" | "niveaux_gris" | "grayscale" => Ok(Value::Image(Rc::new(image::grayscale(&img)))),
            "flou" | "blur" => Ok(Value::Image(Rc::new(image::blur(&img)))),
            "contours" | "edges" => Ok(Value::Image(Rc::new(image::edges(&img)))),
            _ => self.err("ErreurAttribut", format!("l'image n'a pas de méthode « {} »", name)),
        }
    }
}
