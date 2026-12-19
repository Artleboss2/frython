//! Modules natifs Frython : expressions régulières, empreintes SHA-256,
//! fichiers, images, parallélisme. Écrits en Rust, sans dépendance externe.

use crate::builtins::kw;
use crate::crypto::sha256_hex;
use crate::image::{self, ImageV};
use crate::interp::Interpreter;
use crate::regex::Regex;
use crate::value::*;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::rc::Rc;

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
    let b = |s: &str| Ok::<Value, Value>(Value::Builtin(Rc::from(s)));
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
    let items = interp.collect(v).map_err(|_| interp.make_exc("ErreurType", format!("{} : une liste de chaînes est attendue", what)))?;
    let mut out = Vec::with_capacity(items.len());
    for it in items {
        match it {
            Value::Str(s) => out.push(s.to_string()),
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
            let paths = string_list(interp, &seq, "parallelisme.empreintes_fichiers")?;
            let ncpu = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
            let nthreads = (ncpu * 2).min(paths.len()).max(1);
            let chunk = (paths.len() + nthreads - 1) / nthreads;
            let mut all: Vec<(String, String)> = Vec::with_capacity(paths.len());
            let mut err: Option<String> = None;
            std::thread::scope(|scope| {
                let mut handles = Vec::new();
                for part in paths.chunks(chunk.max(1)) {
                    handles.push(scope.spawn(move || -> Result<Vec<(String, String)>, String> {
                        let mut out = Vec::with_capacity(part.len());
                        let mut buf: Vec<u8> = Vec::with_capacity(64 * 1024);
                        for p in part {
                            let res = std::fs::File::open(p).and_then(|mut f| {
                                buf.clear();
                                f.read_to_end(&mut buf).map(|_| ())
                            });
                            match res {
                                Ok(()) => out.push((p.clone(), sha256_hex(&buf))),
                                Err(e) => return Err(format!("{} : {}", p, e)),
                            }
                        }
                        Ok(out)
                    }));
                }
                for h in handles {
                    match h.join() {
                        Ok(Ok(v)) => all.extend(v),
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
            let d = dict_rc();
            {
                let mut b = d.borrow_mut();
                for (p, h) in all {
                    b.insert(Value::str(p), Value::str(h));
                }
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
            let bytes = match std::fs::read(&path) {
                Ok(b) => b,
                Err(e) => return interp.err("ErreurFichier", format!("analyser_journal : {} : {}", path, e)),
            };
            let text = String::from_utf8_lossy(&bytes);
            let lines: Vec<&str> = text.lines().collect();
            let ncpu = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
            let nthreads = ncpu.min(lines.len()).max(1);
            let chunk = (lines.len() + nthreads - 1) / nthreads;
            let mut total_err: u64 = 0;
            let mut total_ips: HashMap<String, u64> = HashMap::new();
            let mut failed: Option<String> = None;
            let re_ref: &Regex = motif.as_ref();
            std::thread::scope(|scope| {
                let mut handles = Vec::new();
                for part in lines.chunks(chunk.max(1)) {
                    let re = re_ref;
                    handles.push(scope.spawn(move || analyze_chunk(part, re, ip_g as usize, st_g as usize, cible)));
                }
                for h in handles {
                    match h.join() {
                        Ok((errs, mut ips)) => {
                            total_err += errs;
                            for (ip, c) in ips.drain() {
                                *total_ips.entry(ip).or_insert(0) += c;
                            }
                        }
                        Err(_) => failed = Some("échec d'un thread d'analyse".to_string()),
                    }
                }
            });
            if let Some(e) = failed {
                return interp.err("ErreurRuntime", e);
            }
            let mut top: Vec<(String, u64)> = total_ips.iter().map(|(k, v)| (k.clone(), *v)).collect();
            top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            top.truncate(10);
            let d = dict_rc();
            {
                let mut b = d.borrow_mut();
                b.insert(Value::str("lignes"), Value::Int(lines.len() as i64));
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

fn analyze_chunk(chunk: &[&str], re: &Regex, ip_g: usize, st_g: usize, target: i64) -> (u64, HashMap<String, u64>) {
    let mut errors = 0u64;
    let mut ips: HashMap<String, u64> = HashMap::new();
    let mut caps: Vec<Option<(usize, usize)>> = Vec::with_capacity(8);
    for line in chunk {
        if !re.capture_ranges_into(line, &mut caps) {
            continue;
        }
        let ip = caps.get(ip_g).and_then(|x| *x).and_then(|(a, b)| line.get(a..b));
        let status = caps
            .get(st_g)
            .and_then(|x| *x)
            .and_then(|(a, b)| line.get(a..b))
            .and_then(|s| s.trim().parse::<i64>().ok());
        if status == Some(target) {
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
    (errors, ips)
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
