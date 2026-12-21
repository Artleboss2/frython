//! Méthodes complémentaires pour les chaînes, ensembles et dictionnaires.

use crate::builtins::kw;
use crate::interp::Interpreter;
use crate::value::*;
use std::rc::Rc;

impl Interpreter {
    fn str_opt_range(&mut self, len: usize, args: &[Value], from: usize, what: &str) -> Result<(usize, usize), Value> {
        let start = match args.get(from) {
            None | Some(Value::None) => 0i64,
            Some(v) => self.as_int_val(v, what)?,
        };
        let end = match args.get(from + 1) {
            None | Some(Value::None) => len as i64,
            Some(v) => self.as_int_val(v, what)?,
        };
        let n = len as i64;
        let s = if start < 0 { (start + n).max(0) } else { start.min(n) };
        let e = if end < 0 { (end + n).max(0) } else { end.min(n) };
        Ok((s as usize, e.max(s) as usize))
    }

    fn str_maketrans(&mut self, args: &[Value]) -> Result<Value, Value> {
        let d = dict_rc();
        match args.len() {
            1 => {
                let Some(Value::Dict(src)) = args.get(0) else {
                    return self.err("ErreurType", "creer_table attend un dictionnaire");
                };
                for (k, v) in src.borrow().entries.clone() {
                    let from = match k {
                        Value::Int(n) => n,
                        Value::Str(s) => s.chars().next().map(|c| c as i64).unwrap_or(-1),
                        _ => -1,
                    };
                    if from < 0 || from > 0x10ffff {
                        return self.err("ErreurValeur", "clé de table invalide");
                    }
                    d.borrow_mut().insert(Value::Int(from), v);
                }
            }
            2 | 3 => {
                let get_str = |v: Option<&Value>| -> Result<Vec<char>, Value> {
                    match v {
                        Some(Value::Str(s)) => Ok(s.chars().collect()),
                        _ => Err(self.make_exc("ErreurType", "creer_table attend des chaînes")),
                    }
                };
                let x = get_str(args.get(0))?;
                let y = get_str(args.get(1))?;
                if x.len() != y.len() {
                    return self.err("ErreurValeur", "creer_table : les deux chaînes doivent avoir la même longueur");
                }
                for (a, b) in x.iter().zip(y.iter()) {
                    d.borrow_mut().insert(Value::Int(*a as i64), Value::str(b.to_string()));
                }
                if args.len() == 3 {
                    for c in get_str(args.get(2))? {
                        d.borrow_mut().insert(Value::Int(c as i64), Value::None);
                    }
                }
            }
            _ => return self.err("ErreurType", "creer_table attend 1 à 3 arguments"),
        }
        Ok(Value::Dict(d))
    }

    pub(crate) fn str_maketrans_public(&mut self, args: &[Value]) -> Result<Value, Value> {
        self.str_maketrans(args)
    }

    pub(crate) fn call_str_ext(&mut self, s: &Rc<String>, name: &str, args: &[Value], kwargs: &[(String, Value)]) -> Option<Result<Value, Value>> {
        let text = s.to_string();
        let handled = matches!(
            name,
            "casefold" | "replier_casse" | "swapcase" | "inverser_casse" | "expandtabs" | "expandre_tabs"
            | "format_map" | "formater_map" | "isascii" | "est_ascii" | "isdecimal" | "est_decimal"
            | "isidentifier" | "est_identifiant" | "isprintable" | "est_imprimable" | "istitle" | "est_titre"
            | "maketrans" | "creer_table" | "partition" | "partitionner" | "rpartition" | "rpartitionner"
            | "removeprefix" | "supprimer_prefixe" | "removesuffix" | "supprimer_suffixe"
            | "rfind" | "trouver_dernier" | "rindex" | "indice_dernier" | "rsplit" | "diviser_droite"
            | "splitlines" | "diviser_lignes" | "translate" | "traduire"
        );
        if !handled {
            return None;
        }
        let chars: Vec<char> = text.chars().collect();
        let res = (|| -> Result<Value, Value> {
            match name {
                "casefold" | "replier_casse" => Ok(Value::str(text.to_lowercase().replace('ß', "ss"))),
                "swapcase" | "inverser_casse" => {
                    let mut out = String::new();
                    for c in text.chars() {
                        if c.is_uppercase() {
                            out.extend(c.to_lowercase());
                        } else if c.is_lowercase() {
                            out.extend(c.to_uppercase());
                        } else {
                            out.push(c);
                        }
                    }
                    Ok(Value::str(out))
                }
                "expandtabs" | "expandre_tabs" => {
                    let tabsize = match args.get(0) {
                        Some(v) => self.as_int_val(v, "expandre_tabs")?,
                        None => 8,
                    };
                    let ts = tabsize.max(0) as usize;
                    let mut out = String::new();
                    let mut col = 0usize;
                    for c in text.chars() {
                        if c == '\t' {
                            let n = if ts == 0 { 0 } else { ts - (col % ts) };
                            out.extend(std::iter::repeat(' ').take(n));
                            col += n;
                        } else {
                            out.push(c);
                            if c == '\n' || c == '\r' {
                                col = 0;
                            } else {
                                col += 1;
                            }
                        }
                    }
                    Ok(Value::str(out))
                }
                "format_map" | "formater_map" => {
                    let Some(mapping) = args.get(0) else { return self.err("ErreurType", "formater_map attend un dictionnaire") };
                    let pairs: Vec<(String, Value)> = match mapping {
                        Value::Dict(d) => d.borrow().entries.iter().map(|(k, v)| (self.to_display(k, false).unwrap_or_default(), v.clone())).collect(),
                        Value::Instance(inst) => inst.fields.borrow().iter().map(|(k, v)| (k.to_string(), v.clone())).collect(),
                        other => return self.err("ErreurType", format!("formater_map attend un dictionnaire, pas « {} »", other.type_name())),
                    };
                    let rendered = self.format_template(&text, &[], &pairs)?;
                    Ok(Value::str(rendered))
                }
                "isascii" | "est_ascii" => Ok(Value::Bool(text.is_ascii())),
                "isdecimal" | "est_decimal" => Ok(Value::Bool(!text.is_empty() && text.chars().all(|c| c.is_numeric() && c.to_digit(10).is_some()))),
                "isidentifier" | "est_identifiant" => {
                    let mut it = text.chars();
                    let ok = match it.next() {
                        Some(c) if c == '_' || c.is_alphabetic() => it.all(|c| c == '_' || c.is_alphanumeric()),
                        _ => false,
                    };
                    Ok(Value::Bool(ok))
                }
                "isprintable" | "est_imprimable" => Ok(Value::Bool(text.chars().all(|c| !c.is_control() || c == ' '))),
                "istitle" | "est_titre" => {
                    let mut has_cased = false;
                    let mut prev_cased = false;
                    let mut ok = true;
                    for c in text.chars() {
                        if c.is_uppercase() {
                            if prev_cased {
                                ok = false;
                                break;
                            }
                            has_cased = true;
                            prev_cased = true;
                        } else if c.is_lowercase() {
                            if !prev_cased {
                                ok = false;
                                break;
                            }
                            has_cased = true;
                            prev_cased = true;
                        } else {
                            prev_cased = false;
                        }
                    }
                    Ok(Value::Bool(has_cased && ok))
                }
                "maketrans" | "creer_table" => self.str_maketrans(args),
                "partition" | "partitionner" | "rpartition" | "rpartitionner" => {
                    let Some(Value::Str(sep)) = args.get(0) else {
                        return self.err("ErreurType", "partitionner attend une chaîne");
                    };
                    if sep.is_empty() {
                        return self.err("ErreurValeur", "le séparateur ne peut pas être vide");
                    }
                    let reverse = name.starts_with('r');
                    let found = if reverse { text.rfind(sep.as_ref()) } else { text.find(sep.as_ref()) };
                    let (a, b, c) = match found {
                        Some(pos) => (text[..pos].to_string(), sep.to_string(), text[pos + sep.len()..].to_string()),
                        None => {
                            if reverse {
                                (String::new(), String::new(), text.clone())
                            } else {
                                (text.clone(), String::new(), String::new())
                            }
                        }
                    };
                    Ok(tuple_val(vec![Value::str(a), Value::str(b), Value::str(c)]))
                }
                "removeprefix" | "supprimer_prefixe" | "removesuffix" | "supprimer_suffixe" => {
                    let Some(Value::Str(fix)) = args.get(0) else {
                        return self.err("ErreurType", format!("{} attend une chaîne", name));
                    };
                    let is_prefix = name == "removeprefix" || name == "supprimer_prefixe";
                    let out = if is_prefix {
                        text.strip_prefix(fix.as_ref()).unwrap_or(&text).to_string()
                    } else {
                        text.strip_suffix(fix.as_ref()).unwrap_or(&text).to_string()
                    };
                    Ok(Value::str(out))
                }
                "rfind" | "trouver_dernier" | "rindex" | "indice_dernier" => {
                    let Some(Value::Str(needle)) = args.get(0) else {
                        return self.err("ErreurType", format!("{} attend une chaîne", name));
                    };
                    let (start, end) = match self.str_opt_range(chars.len(), args, 1, name) {
                        Ok(r) => r,
                        Err(e) => return Err(e),
                    };
                    let sub: String = chars[start..end].iter().collect();
                    let found = sub.rfind(needle.as_ref()).map(|p| {
                        let prefix: String = sub[..p].chars().collect();
                        start + prefix.chars().count()
                    });
                    let raises = name == "rindex" || name == "indice_dernier";
                    match found {
                        Some(p) => Ok(Value::Int(p as i64)),
                        None => if raises { self.err("ErreurValeur", "sous-chaîne introuvable") } else { Ok(Value::Int(-1)) },
                    }
                }
                "rsplit" | "diviser_droite" | "splitlines" | "diviser_lignes" => {
                    if name == "splitlines" || name == "diviser_lignes" {
                        let keepends = match args.get(0) {
                            Some(v) => self.truthy(v),
                            None => false,
                        };
                        let mut out = Vec::new();
                        let mut cur = String::new();
                        let cs: Vec<char> = text.chars().collect();
                        let mut i = 0usize;
                        while i < cs.len() {
                            let c = cs[i];
                            if c == '\n' || (c == '\r' && cs.get(i + 1) != Some(&'\n')) {
                                if keepends { cur.push(c); }
                                out.push(Value::str(std::mem::take(&mut cur)));
                                i += 1;
                            } else if c == '\r' && cs.get(i + 1) == Some(&'\n') {
                                if keepends { cur.push('\r'); cur.push('\n'); }
                                out.push(Value::str(std::mem::take(&mut cur)));
                                i += 2;
                            } else {
                                cur.push(c);
                                i += 1;
                            }
                        }
                        if !cur.is_empty() {
                            out.push(Value::str(cur));
                        }
                        return Ok(list_val(out));
                    }
                    let maxsplit = match args.get(1) {
                        Some(v) => self.as_int_val(v, name)?,
                        None => -1,
                    };
                    let sep: Option<String> = match args.get(0) {
                        None | Some(Value::None) => None,
                        Some(Value::Str(x)) => Some(x.to_string()),
                        Some(other) => return self.err("ErreurType", format!("{} attend une chaîne, pas « {} »", name, other.type_name())),
                    };
                    if let Some(sp) = &sep {
                        if sp.is_empty() {
                            return self.err("ErreurValeur", "le séparateur ne peut pas être vide");
                        }
                    }
                    let parts: Vec<String> = match sep {
                        Some(sp) => {
                            let mut out: Vec<String> = Vec::new();
                            if maxsplit == 0 {
                                vec![text.clone()]
                            } else {
                                let mut rest = text.as_str();
                                let mut remaining = maxsplit;
                                while remaining != 0 {
                                    match rest.rfind(&sp) {
                                        Some(pos) => {
                                            out.push(rest[pos + sp.len()..].to_string());
                                            rest = &rest[..pos];
                                            if remaining > 0 { remaining -= 1; }
                                        }
                                        None => break,
                                    }
                                }
                                out.push(rest.to_string());
                                out.reverse();
                                out
                            }
                        }
                        None => {
                            if maxsplit == 0 {
                                let t = text.trim_start();
                                if t.is_empty() {
                                    Vec::new()
                                } else {
                                    vec![t.to_string()]
                                }
                            } else {
                            let mut out: Vec<String> = Vec::new();
                            let mut rest = text.trim_end().to_string();
                            let mut remaining = maxsplit;
                            loop {
                                let trimmed = rest.trim_end();
                                if trimmed.is_empty() { break; }
                                if remaining == 0 {
                                    out.push(trimmed.to_string());
                                    break;
                                }
                                match trimmed.rfind(char::is_whitespace) {
                                    Some(pos) => {
                                        out.push(trimmed[pos..].trim().to_string());
                                        rest = trimmed[..pos].to_string();
                                        if remaining > 0 { remaining -= 1; }
                                    }
                                    None => {
                                        out.push(trimmed.to_string());
                                        break;
                                    }
                                }
                            }
                            out.reverse();
                            out
                            }
                        }
                    };
                    Ok(list_val(parts.into_iter().map(Value::str).collect()))
                }
                "translate" | "traduire" => {
                    let Some(Value::Dict(d)) = args.get(0) else {
                        return self.err("ErreurType", "traduire attend une table de traduction");
                    };
                    let mut map: Vec<(i64, Value)> = Vec::new();
                    for (k, v) in d.borrow().entries.clone() {
                        let from = match k {
                            Value::Int(n) => n,
                            Value::Str(x) => x.chars().next().map(|c| c as i64).unwrap_or(-1),
                            _ => -1,
                        };
                        map.push((from, v));
                    }
                    let mut out = String::new();
                    for c in text.chars() {
                        let code = c as i64;
                        match map.iter().find(|(k, _)| *k == code) {
                            Some((_, Value::None)) => {}
                            Some((_, Value::Int(n))) => {
                                if let Some(ch) = char::from_u32(*n as u32) {
                                    out.push(ch);
                                }
                            }
                            Some((_, Value::Str(r))) => out.push_str(r),
                            _ => out.push(c),
                        }
                    }
                    Ok(Value::str(out))
                }
                _ => unreachable!(),
            }
        })();
        Some(res)
    }

    // ------------------------------------------------------------------
    // Ensembles et dictionnaires : méthodes manquantes
    // ------------------------------------------------------------------

    fn keys_of_collection(&mut self, v: &Value, what: &str) -> Result<Vec<Key>, Value> {
        match v {
            Value::Set(o) | Value::Dict(o) => Ok(o.borrow().index.keys().cloned().collect()),
            other => {
                let items = self.collect(other)?;
                let mut ks = Vec::new();
                for it in items {
                    let Some(k) = key_of(&it) else {
                        return self.err("ErreurType", format!("{} : clé non hachable", what));
                    };
                    ks.push(k);
                }
                Ok(ks)
            }
        }
    }

    fn set_items_of(&mut self, v: &Value, what: &str) -> Result<Vec<(Value, Key)>, Value> {
        match v {
            Value::Set(o) | Value::Dict(o) => {
                let mut out = Vec::new();
                for (k, _) in o.borrow().entries.clone() {
                    if let Some(key) = key_of(&k) {
                        out.push((k, key));
                    }
                }
                Ok(out)
            }
            other => {
                let items = self.collect(other)?;
                let mut out = Vec::new();
                for it in items {
                    let Some(k) = key_of(&it) else {
                        return self.err("ErreurType", format!("{} : clé non hachable", what));
                    };
                    out.push((it, k));
                }
                Ok(out)
            }
        }
    }

    fn set_rebuild(d: &Rc<std::cell::RefCell<DictData>>, items: Vec<Value>) {
        let mut b = d.borrow_mut();
        b.clear();
        for k in items {
            b.get_or_insert_empty(k);
        }
    }

    pub(crate) fn call_collection_ext(&mut self, recv: &Value, name: &str, args: &[Value], kwargs: &[(String, Value)]) -> Option<Result<Value, Value>> {
        match recv {
            Value::Set(d) => {
                let handled = matches!(
                    name,
                    "difference_update" | "difference_sur_place" | "intersection_update" | "intersection_sur_place"
                    | "symmetric_difference" | "difference_symetrique" | "symmetric_difference_update"
                    | "diff_sym_sur_place" | "difference_symetrique_sur_place" | "isdisjoint" | "est_disjoint"
                    | "pop" | "extraire_aleatoire" | "update" | "mettre_a_jour" | "union_sur_place"
                );
                if !handled {
                    return None;
                }
                Some((|| -> Result<Value, Value> {
                    let frozen = d.borrow().frozen;
                    if frozen && matches!(
                        name,
                        "update" | "mettre_a_jour" | "union_sur_place" | "pop" | "extraire_aleatoire"
                            | "symmetric_difference_update" | "diff_sym_sur_place" | "difference_symetrique_sur_place"
                            | "difference_update" | "difference_sur_place" | "intersection_update" | "intersection_sur_place"
                    ) {
                        return self.err("ErreurType", "un ensemble figé est immuable");
                    }
                    match name {
                        "update" | "mettre_a_jour" | "union_sur_place" => {
                            let mut items: Vec<Value> = d.borrow().entries.iter().map(|(k, _)| k.clone()).collect();
                            for arg in args {
                                for (k, _) in self.set_items_of(arg, name)? {
                                    items.push(k);
                                }
                            }
                            Self::set_rebuild(d, items);
                            Ok(Value::None)
                        }
                        "isdisjoint" | "est_disjoint" => {
                            let Some(other) = args.get(0) else { return self.err("ErreurType", "est_disjoint attend un ensemble") };
                            let other_keys = self.keys_of_collection(other, "est_disjoint")?;
                            let mine = d.borrow().index.clone();
                            Ok(Value::Bool(mine.keys().all(|k| !other_keys.contains(k))))
                        }
                        "pop" | "extraire_aleatoire" => {
                            let first = d.borrow().entries.first().map(|(k, _)| k.clone());
                            match first {
                                Some(k) => {
                                    if let Some(key) = key_of(&k) {
                                        d.borrow_mut().remove(&key);
                                    }
                                    Ok(k)
                                }
                                None => self.err("ErreurCle", "extraire_aleatoire sur un ensemble vide"),
                            }
                        }
                        "symmetric_difference" | "difference_symetrique" => {
                            let Some(other) = args.get(0) else { return self.err("ErreurType", "difference_symetrique attend un ensemble") };
                            let other_items = self.set_items_of(other, "difference_symetrique")?;
                            let mine = d.borrow().entries.clone();
                            let mine_keys: Vec<Key> = mine.iter().filter_map(|(k, _)| key_of(k)).collect();
                            let other_keys: Vec<Key> = other_items.iter().map(|(_, k)| k.clone()).collect();
                            let mut out = Vec::new();
                            for (k, _) in &mine {
                                if let Some(key) = key_of(k) {
                                    if !other_keys.contains(&key) {
                                        out.push(k.clone());
                                    }
                                }
                            }
                            for (k, key) in &other_items {
                                if !mine_keys.contains(key) {
                                    out.push(k.clone());
                                }
                            }
                            let res = if frozen { dict_rc_frozen() } else { dict_rc() };
                            for k in out {
                                res.borrow_mut().get_or_insert_empty(k);
                            }
                            Ok(Value::Set(res))
                        }
                        "symmetric_difference_update" | "diff_sym_sur_place" | "difference_symetrique_sur_place" => {
                            let Some(other) = args.get(0) else { return self.err("ErreurType", "difference_symetrique_sur_place attend un ensemble") };
                            let other_items = self.set_items_of(other, "difference_symetrique_sur_place")?;
                            let mine = d.borrow().entries.clone();
                            let mine_keys: Vec<Key> = mine.iter().filter_map(|(k, _)| key_of(k)).collect();
                            let other_keys: Vec<Key> = other_items.iter().map(|(_, k)| k.clone()).collect();
                            let mut out = Vec::new();
                            for (k, _) in &mine {
                                if let Some(key) = key_of(k) {
                                    if !other_keys.contains(&key) {
                                        out.push(k.clone());
                                    }
                                }
                            }
                            for (k, key) in &other_items {
                                if !mine_keys.contains(key) {
                                    out.push(k.clone());
                                }
                            }
                            Self::set_rebuild(d, out);
                            Ok(Value::None)
                        }
                        "difference_update" | "difference_sur_place" => {
                            let Some(other) = args.get(0) else { return self.err("ErreurType", "difference_sur_place attend un ensemble") };
                            let other_keys = self.keys_of_collection(other, "difference_sur_place")?;
                            let keep: Vec<Value> = d.borrow().entries.iter().filter_map(|(k, _)| {
                                let key = key_of(k)?;
                                if other_keys.contains(&key) { None } else { Some(k.clone()) }
                            }).collect();
                            Self::set_rebuild(d, keep);
                            Ok(Value::None)
                        }
                        "intersection_update" | "intersection_sur_place" => {
                            let Some(other) = args.get(0) else { return self.err("ErreurType", "intersection_sur_place attend un ensemble") };
                            let other_keys = self.keys_of_collection(other, "intersection_sur_place")?;
                            let keep: Vec<Value> = d.borrow().entries.iter().filter_map(|(k, _)| {
                                let key = key_of(k)?;
                                if other_keys.contains(&key) { Some(k.clone()) } else { None }
                            }).collect();
                            Self::set_rebuild(d, keep);
                            Ok(Value::None)
                        }
                        _ => unreachable!(),
                    }
                })())
            }
            Value::Dict(d) => {
                let handled = matches!(name, "popitem" | "extraire_dernier" | "fromkeys" | "depuis_cles");
                if !handled {
                    return None;
                }
                Some((|| -> Result<Value, Value> {
                    let _ = kwargs;
                    match name {
                        "popitem" | "extraire_dernier" => {
                            let last = d.borrow().entries.last().cloned();
                            match last {
                                Some((k, v)) => {
                                    if let Some(key) = key_of(&k) {
                                        d.borrow_mut().remove(&key);
                                    }
                                    Ok(tuple_val(vec![k, v]))
                                }
                                None => self.err("ErreurCle", "extraire_dernier sur un dictionnaire vide"),
                            }
                        }
                        "fromkeys" | "depuis_cles" => {
                            let Some(iterable) = args.get(0) else { return self.err("ErreurType", "depuis_cles attend un itérable") };
                            let value = args.get(1).cloned().unwrap_or(Value::None);
                            let items = self.collect(iterable)?;
                            let out = dict_rc();
                            for it in items {
                                if !out.borrow_mut().insert(it.clone(), value.clone()) {
                                    return self.err("ErreurType", "depuis_cles : clé non hachable");
                                }
                            }
                            Ok(Value::Dict(out))
                        }
                        _ => unreachable!(),
                    }
                })())
            }
            _ => None,
        }
    }
}
