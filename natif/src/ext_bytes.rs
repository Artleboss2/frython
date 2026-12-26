//! Octets, tableaux d'octets et vues mémoire.

use crate::builtins::kw;
use crate::interp::Interpreter;
use crate::value::*;
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) fn format_bytes_repr(bytes: &[u8]) -> String {
    let mut out = String::from("b'");
    for &b in bytes {
        match b {
            b'\\' => out.push_str("\\\\"),
            b'\'' => out.push_str("\\'"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            0x20..=0x7e => out.push(b as char),
            _ => out.push_str(&format!("\\x{:02x}", b)),
        }
    }
    out.push('\'');
    out
}

pub(crate) fn mv_itemsize(fmt: char) -> Option<usize> {
    Some(match fmt {
        'B' | 'b' | 'c' => 1,
        'h' | 'H' => 2,
        'i' | 'I' | 'l' | 'L' | 'f' => 4,
        'q' | 'Q' | 'd' => 8,
        _ => return None,
    })
}

impl Interpreter {
    // ------------------------------------------------------------------
    // Aides pour les vues mémoire
    // ------------------------------------------------------------------

    pub(crate) fn memoryview_raw(&mut self, mv: &Rc<RefCell<MemoryViewData>>) -> Result<Vec<u8>, Value> {
        let m = mv.borrow();
        if m.released {
            return self.err("ErreurValeur", "la vue mémoire a été libérée");
        }
        let raw = match &m.source {
            MemorySource::Bytes(b) => b.as_ref().clone(),
            MemorySource::ByteArray(b) => b.borrow().clone(),
        };
        let end = (m.start + m.len).min(raw.len());
        if m.start >= raw.len() {
            Ok(Vec::new())
        } else {
            Ok(raw[m.start..end].to_vec())
        }
    }

    pub(crate) fn memoryview_to_ints(&mut self, mv: &Rc<RefCell<MemoryViewData>>) -> Result<Vec<u8>, Value> {
        self.memoryview_raw(mv)
    }

    fn memoryview_len_items(&mut self, mv: &Rc<RefCell<MemoryViewData>>) -> Result<(usize, usize), Value> {
        let m = mv.borrow();
        if m.released {
            return Err(self.make_exc("ErreurValeur", "la vue mémoire a été libérée"));
        }
        let size = mv_itemsize(m.format).unwrap_or(1);
        let n = m.len / size;
        Ok((n, size))
    }

    fn memoryview_values(&mut self, mv: &Rc<RefCell<MemoryViewData>>) -> Result<Vec<Value>, Value> {
        let fmt = mv.borrow().format;
        let size = mv_itemsize(fmt).unwrap_or(1);
        let raw = self.memoryview_raw(mv)?;
        let mut out = Vec::new();
        for chunk in raw.chunks_exact(size) {
            let v = match fmt {
                'B' => Value::Int(chunk[0] as i64),
                'b' => Value::Int(chunk[0] as i8 as i64),
                'c' => Value::Bytes(Rc::new(chunk.to_vec())),
                'h' | 'H' => {
                    let Ok(arr) = <[u8; 2]>::try_from(chunk) else {
                        return self.err("ErreurValeur", "format 'h' : bloc de 2 octets attendu");
                    };
                    let x = u16::from_ne_bytes(arr);
                    if fmt == 'h' { Value::Int(x as i16 as i64) } else { Value::Int(x as i64) }
                }
                'i' | 'I' | 'l' | 'L' => {
                    let Ok(arr) = <[u8; 4]>::try_from(chunk) else {
                        return self.err("ErreurValeur", "format 'i' : bloc de 4 octets attendu");
                    };
                    let x = u32::from_ne_bytes(arr);
                    if fmt == 'i' || fmt == 'l' { Value::Int(x as i32 as i64) } else { Value::Int(x as i64) }
                }
                'q' | 'Q' => {
                    let Ok(arr) = <[u8; 8]>::try_from(chunk) else {
                        return self.err("ErreurValeur", "format 'q' : bloc de 8 octets attendu");
                    };
                    let x = u64::from_ne_bytes(arr);
                    if fmt == 'q' { Value::Int(x as i64) } else { Value::Int(x as i64) }
                }
                'f' => {
                    let Ok(arr) = <[u8; 4]>::try_from(chunk) else {
                        return self.err("ErreurValeur", "format 'f' : bloc de 4 octets attendu");
                    };
                    Value::Float(f32::from_ne_bytes(arr) as f64)
                }
                'd' => {
                    let Ok(arr) = <[u8; 8]>::try_from(chunk) else {
                        return self.err("ErreurValeur", "format 'd' : bloc de 8 octets attendu");
                    };
                    Value::Float(f64::from_ne_bytes(arr))
                }
                _ => return self.err("ErreurValeur", "format de vue mémoire non pris en charge"),
            };
            out.push(v);
        }
        Ok(out)
    }

    pub(crate) fn memoryview_get_index(&mut self, mv: &Rc<RefCell<MemoryViewData>>, idx: &Value) -> Result<Value, Value> {
        let (n, _) = self.memoryview_len_items(mv)?;
        let raw_idx = match idx {
            Value::Int(i) => *i,
            Value::Bool(b) => *b as i64,
            other => return self.err("ErreurType", format!("indice de type « {} » invalide", other.type_name())),
        };
        let i = if raw_idx < 0 { raw_idx + n as i64 } else { raw_idx };
        if i < 0 || i >= n as i64 {
            return self.err("ErreurIndex", format!("indice {} hors limites (longueur {})", raw_idx, n));
        }
        let mut vals = self.memoryview_values(mv)?;
        Ok(vals.swap_remove(i as usize))
    }

    pub(crate) fn memoryview_assign(&mut self, mv: &Rc<RefCell<MemoryViewData>>, i: usize, val: &Value) -> Result<(), Value> {
        let (n, size) = self.memoryview_len_items(mv)?;
        if i >= n {
            return self.err("ErreurIndex", "indice hors limites de la vue mémoire");
        }
        let (readonly, fmt, start) = {
            let m = mv.borrow();
            (m.readonly, m.format, m.start)
        };
        if readonly {
            return self.err("ErreurType", "la vue mémoire est en lecture seule");
        }
        let bytes_to_write: Vec<u8> = match fmt {
            'B' => {
                let v = self.as_int_val(val, "vue_memoire")?;
                if !(0..=255).contains(&v) {
                    return self.err("ErreurValeur", "un octet doit être compris entre 0 et 255");
                }
                vec![v as u8]
            }
            'b' => {
                let v = self.as_int_val(val, "vue_memoire")?;
                if !(-128..=127).contains(&v) {
                    return self.err("ErreurValeur", "valeur hors limites pour un entier signé sur 1 octet");
                }
                vec![v as i8 as u8]
            }
            'h' | 'H' => {
                let v = self.as_int_val(val, "vue_memoire")?;
                let min = if fmt == 'h' { i16::MIN as i64 } else { 0 };
                let max = if fmt == 'h' { i16::MAX as i64 } else { u16::MAX as i64 };
                if v < min || v > max {
                    return self.err("ErreurValeur", "valeur hors limites pour ce format");
                }
                (v as i16).to_ne_bytes().to_vec()
            }
            'i' | 'I' | 'l' | 'L' => {
                let v = self.as_int_val(val, "vue_memoire")?;
                let signed = fmt == 'i' || fmt == 'l';
                if signed {
                    if v < i32::MIN as i64 || v > i32::MAX as i64 {
                        return self.err("ErreurValeur", "valeur hors limites pour ce format");
                    }
                    (v as i32).to_ne_bytes().to_vec()
                } else {
                    if v < 0 || v > u32::MAX as i64 {
                        return self.err("ErreurValeur", "valeur hors limites pour ce format");
                    }
                    (v as u32).to_ne_bytes().to_vec()
                }
            }
            'q' | 'Q' => {
                let v = self.as_int_val(val, "vue_memoire")?;
                if fmt == 'q' { v.to_ne_bytes().to_vec() } else if v < 0 { return self.err("ErreurValeur", "valeur négative interdite"); } else { v.to_ne_bytes().to_vec() }
            }
            'f' => {
                let f = self.num_f64(val, "vue_memoire")? as f32;
                f.to_ne_bytes().to_vec()
            }
            'd' => {
                let f = self.num_f64(val, "vue_memoire")?;
                f.to_ne_bytes().to_vec()
            }
            _ => return self.err("ErreurValeur", "format de vue mémoire non pris en charge"),
        };
        let len = bytes_to_write.len().min(size);
        match &mv.borrow().source {
            MemorySource::Bytes(_) => return self.err("ErreurType", "la vue mémoire est en lecture seule"),
            MemorySource::ByteArray(b) => {
                let mut b = b.borrow_mut();
                let off = start + i * size;
                if off + len > b.len() {
                    return self.err("ErreurIndex", "écriture hors limites de la vue mémoire");
                }
                b[off..off + len].copy_from_slice(&bytes_to_write[..len]);
            }
        }
        Ok(())
    }

    pub(crate) fn memoryview_set_int(&mut self, mv: &Rc<RefCell<MemoryViewData>>, i: usize, v: i64) -> Result<(), Value> {
        self.memoryview_assign(mv, i, &Value::Int(v))
    }

    pub(crate) fn memoryview_slice(&mut self, mv: &Rc<RefCell<MemoryViewData>>, start: Option<i64>, stop: Option<i64>, step: i64) -> Result<Value, Value> {
        let (len, _) = {
            let m = mv.borrow();
            if m.released {
                return self.err("ErreurValeur", "la vue mémoire a été libérée");
            }
            (m.len, m.format)
        };
        let ids = self.mv_slice_indices(len, start, stop, step)?;
        if step != 1 {
            let vals = self.memoryview_values(mv)?;
            return Ok(list_val(ids.into_iter().map(|i| vals[i].clone()).collect()));
        }
        let first = ids.first().copied().unwrap_or(0);
        let new_len = ids.len();
        let m = mv.borrow();
        let source = m.source.clone();
        let format = m.format;
        let readonly = m.readonly;
        let base = m.start;
        drop(m);
        Ok(Value::MemoryView(Rc::new(RefCell::new(MemoryViewData {
            source,
            start: base + first,
            len: new_len,
            readonly,
            format,
            released: false,
        }))))
    }

    fn mv_slice_indices(&self, len: usize, a: Option<i64>, b: Option<i64>, step: i64) -> Result<Vec<usize>, Value> {
        if step == 0 {
            return Err(self.make_exc("ErreurValeur", "le pas d'une tranche ne peut pas être nul"));
        }
        let n = len as i64;
        let mut out = Vec::new();
        if step > 0 {
            let start = match a {
                Some(x) => { let x = if x < 0 { x + n } else { x }; x.clamp(0, n) }
                None => 0,
            };
            let stop = match b {
                Some(x) => { let x = if x < 0 { x + n } else { x }; x.clamp(0, n) }
                None => n,
            };
            let mut i = start;
            while i < stop {
                out.push(i as usize);
                i += step;
            }
        } else {
            let start = match a {
                Some(x) => { let x = if x < 0 { x + n } else { x }; x.clamp(-1, n - 1) }
                None => n - 1,
            };
            let stop = match b {
                Some(x) => { let x = if x < 0 { x + n } else { x }; x.clamp(-1, n - 1) }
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

    pub(crate) fn num_f64(&self, v: &Value, what: &str) -> Result<f64, Value> {
        match v {
            Value::Int(n) => Ok(*n as f64),
            Value::Float(f) => Ok(*f),
            Value::Bool(b) => Ok((*b as i64) as f64),
            other => Err(self.make_exc("ErreurType", format!("{} : un nombre est attendu, pas « {} »", what, other.type_name()))),
        }
    }

    // ------------------------------------------------------------------
    // Méthodes de octets / tableau_octets / vue_memoire
    // ------------------------------------------------------------------

    pub(crate) fn call_bytes_method(&mut self, recv: &Value, name: &str, args: &[Value], kwargs: &[(String, Value)]) -> Option<Result<Value, Value>> {
        match recv {
            Value::Bytes(b) => {
                let mut raw = b.as_ref().clone();
                Some(self.bytes_method(&mut raw, false, name, args, kwargs))
            }
            Value::ByteArray(b) => {
                let mut raw = b.borrow().clone();
                let res = self.bytes_method(&mut raw, true, name, args, kwargs);
                if res.is_ok() && matches!(name, "append" | "ajouter" | "clear" | "vider" | "extend" | "etendre" | "insert" | "inserer" | "pop" | "extraire" | "remove" | "retirer" | "resize" | "redimensionner" | "reverse" | "inverser") {
                    *b.borrow_mut() = raw;
                }
                Some(res)
            }
            Value::MemoryView(mv) => Some(self.memoryview_method(mv, name, args, kwargs)),
            _ => None,
        }
    }

    fn bytes_like(&mut self, v: &Value, what: &str) -> Result<Vec<u8>, Value> {
        match v {
            Value::Bytes(b) => Ok(b.as_ref().clone()),
            Value::ByteArray(b) => Ok(b.borrow().clone()),
            Value::MemoryView(mv) => self.memoryview_raw(mv),
            other => self.err("ErreurType", format!("{} : un objet d'octets est attendu, pas « {} »", what, other.type_name())),
        }
    }

    fn bytes_item_byte(&mut self, v: &Value, what: &str) -> Result<u8, Value> {
        match v {
            Value::Int(n) => {
                if !(0..=255).contains(n) {
                    return self.err("ErreurValeur", format!("{} : un octet doit être compris entre 0 et 255", what));
                }
                Ok(*n as u8)
            }
            Value::Bool(b) => Ok(*b as u8),
            Value::Bytes(_) | Value::ByteArray(_) | Value::MemoryView(_) => {
                let raw = self.bytes_like(v, what)?;
                if raw.len() != 1 {
                    return self.err("ErreurValeur", format!("{} attend un seul octet", what));
                }
                Ok(raw[0])
            }
            other => self.err("ErreurType", format!("{} : entier ou octet attendu, pas « {} »", what, other.type_name())),
        }
    }

    fn opt_range(&mut self, len: usize, args: &[Value], from: usize, what: &str) -> Result<(usize, usize), Value> {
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

    fn bytes_find_range(&self, hay: &[u8], needle: &[u8], start: usize, end: usize) -> Option<usize> {
        if end < start || end > hay.len() {
            return None;
        }
        if needle.is_empty() {
            return Some(start.min(end));
        }
        if needle.len() > end - start {
            return None;
        }
        hay[start..end].windows(needle.len()).position(|w| w == needle).map(|p| p + start)
    }

    fn bytes_rfind_range(&self, hay: &[u8], needle: &[u8], start: usize, end: usize) -> Option<usize> {
        if end < start || end > hay.len() {
            return None;
        }
        if needle.is_empty() {
            return Some(end);
        }
        if needle.len() > end - start {
            return None;
        }
        hay[start..end].windows(needle.len()).rposition(|w| w == needle).map(|p| p + start)
    }

    fn bytes_make(&self, raw: Vec<u8>, is_mut: bool) -> Value {
        if is_mut {
            Value::ByteArray(Rc::new(RefCell::new(raw)))
        } else {
            Value::Bytes(Rc::new(raw))
        }
    }

    fn bytes_maketrans(&mut self, args: &[Value]) -> Result<Value, Value> {
        let mut table: Vec<u8> = (0..=255u8).collect();
        match args.len() {
            1 => {
                let Some(Value::Dict(d)) = args.get(0) else {
                    return self.err("ErreurType", "creer_table attend un dictionnaire ou deux chaînes");
                };
                let entries = d.borrow().entries.clone();
                for (k, v) in entries {
                    let from = match k {
                        Value::Int(n) => n,
                        Value::Str(s) => s.chars().next().map(|c| c as i64).unwrap_or(-1),
                        _ => -1,
                    };
                    if !(0..=255).contains(&from) {
                        return self.err("ErreurValeur", "clé de table invalide");
                    }
                    let to = match v {
                        Value::Int(n) => n,
                        Value::None => from,
                        Value::Str(s) => s.chars().next().map(|c| c as i64).unwrap_or(-1),
                        _ => -1,
                    };
                    if !(0..=255).contains(&to) {
                        return self.err("ErreurValeur", "valeur de table invalide");
                    }
                    table[from as usize] = to as u8;
                }
            }
            2 | 3 => {
                let x = match args.get(0) {
                    Some(Value::Str(s)) => s.as_bytes().to_vec(),
                    Some(Value::Bytes(b)) => b.as_ref().clone(),
                    Some(Value::ByteArray(b)) => b.borrow().clone(),
                    _ => return self.err("ErreurType", "creer_table attend des octets"),
                };
                let y = match args.get(1) {
                    Some(Value::Str(s)) => s.as_bytes().to_vec(),
                    Some(Value::Bytes(b)) => b.as_ref().clone(),
                    Some(Value::ByteArray(b)) => b.borrow().clone(),
                    _ => return self.err("ErreurType", "creer_table attend des octets"),
                };
                if x.len() != y.len() {
                    return self.err("ErreurValeur", "creer_table : les deux suites doivent avoir la même longueur");
                }
                for (a, b) in x.iter().zip(y.iter()) {
                    table[*a as usize] = *b;
                }
                if args.len() == 3 {
                    let z = match args.get(2) {
                        Some(Value::Str(s)) => s.as_bytes().to_vec(),
                        Some(Value::Bytes(b)) => b.as_ref().clone(),
                        Some(Value::ByteArray(b)) => b.borrow().clone(),
                        _ => return self.err("ErreurType", "creer_table attend des octets à supprimer"),
                    };
                    for b in z {
                        table[b as usize] = b;
                    }
                }
            }
            _ => return self.err("ErreurType", "creer_table attend 1 à 3 arguments"),
        }
        Ok(Value::Bytes(Rc::new(table)))
    }

    pub(crate) fn bytes_method(&mut self, raw: &mut Vec<u8>, is_mut: bool, name: &str, args: &[Value], kwargs: &[(String, Value)]) -> Result<Value, Value> {
        match name {
            "decode" | "decoder" => {
                let encoding = match args.get(0) {
                    Some(Value::Str(s)) => s.to_string(),
                    _ => match kw(kwargs, &["encoding", "encodage"]) {
                        Some(Value::Str(s)) => s.to_string(),
                        _ => "utf-8".to_string(),
                    },
                };
                let errors = match args.get(1) {
                    Some(Value::Str(s)) => s.to_string(),
                    _ => match kw(kwargs, &["errors", "erreurs"]) {
                        Some(Value::Str(s)) => s.to_string(),
                        _ => "strict".to_string(),
                    },
                };
                let enc = encoding.to_lowercase().replace('_', "-");
                if enc == "utf-8" || enc == "utf8" {
                    match String::from_utf8(raw.clone()) {
                        Ok(s) => Ok(Value::str(s)),
                        Err(e) => {
                            if errors == "ignore" || errors == "replace" {
                                let lossy = String::from_utf8_lossy(raw);
                                if errors == "ignore" {
                                    let filtered: String = lossy.chars().filter(|c| *c != '\u{FFFD}').collect();
                                    Ok(Value::str(filtered))
                                } else {
                                    Ok(Value::str(lossy.to_string()))
                                }
                            } else {
                                self.err("ErreurValeur", format!("décodage UTF-8 impossible : {}", e))
                            }
                        }
                    }
                } else if enc == "ascii" {
                    if let Some(pos) = raw.iter().position(|b| *b >= 128) {
                        match errors.as_str() {
                            "ignore" => {
                                let s: String = raw.iter().filter(|b| **b < 128).map(|b| *b as char).collect();
                                Ok(Value::str(s))
                            }
                            "replace" => {
                                let s: String = raw.iter().map(|b| if *b < 128 { *b as char } else { '\u{FFFD}' }).collect();
                                Ok(Value::str(s))
                            }
                            _ => self.err("ErreurValeur", format!("octet non ASCII à la position {}", pos)),
                        }
                    } else {
                        Ok(Value::str(raw.iter().map(|b| *b as char).collect::<String>()))
                    }
                } else if enc == "latin-1" || enc == "latin1" || enc == "iso-8859-1" || enc == "latin" {
                    Ok(Value::str(raw.iter().map(|b| *b as char).collect::<String>()))
                } else {
                    self.err("ErreurValeur", format!("encodage « {} » non pris en charge", encoding))
                }
            }
            "hex" | "hexadecimal" => Ok(Value::str(raw.iter().map(|b| format!("{:02x}", b)).collect::<String>())),
            "fromhex" | "depuis_hexadecimal" | "maketrans" | "creer_table" => {
                if name == "maketrans" || name == "creer_table" {
                    return self.bytes_maketrans(args);
                }
                let Some(Value::Str(s)) = args.get(0) else { return self.err("ErreurType", "fromhex attend une chaîne") };
                let cleaned: String = s.chars().filter(|c| !c.is_whitespace()).collect();
                if cleaned.len() % 2 != 0 {
                    return self.err("ErreurValeur", "chaîne hexadécimale de longueur impaire");
                }
                let mut out = Vec::with_capacity(cleaned.len() / 2);
                let bytes = cleaned.as_bytes();
                let mut i = 0;
                while i < bytes.len() {
                    let pair = std::str::from_utf8(&bytes[i..i + 2]).unwrap_or("");
                    match u8::from_str_radix(pair, 16) {
                        Ok(v) => out.push(v),
                        Err(_) => return self.err("ErreurValeur", format!("caractère hexadécimal invalide dans « {} »", cleaned)),
                    }
                    i += 2;
                }
                Ok(self.bytes_make(out, is_mut))
            }
            "capitalize" | "capitaliser" => {
                let mut out = raw.clone();
                for (i, b) in out.iter_mut().enumerate() {
                    if i == 0 {
                        *b = b.to_ascii_uppercase();
                    } else {
                        *b = b.to_ascii_lowercase();
                    }
                }
                Ok(self.bytes_make(out, is_mut))
            }
            "center" | "centrer" => {
                let width = self.as_int_val(args.get(0).ok_or_else(|| self.make_exc("ErreurType", "centrer attend une largeur"))?, "centrer")?;
                let fill = match args.get(1) {
                    Some(v) => self.bytes_item_byte(v, "centrer")?,
                    None => b' ',
                };
                let w = width.max(0) as usize;
                if raw.len() >= w {
                    return Ok(self.bytes_make(raw.clone(), is_mut));
                }
                let total = w - raw.len();
                let left = total / 2;
                let right = total - left;
                let mut out = vec![fill; left];
                out.extend_from_slice(raw);
                out.extend(std::iter::repeat(fill).take(right));
                Ok(self.bytes_make(out, is_mut))
            }
            "count" | "compter" => {
                let Some(arg) = args.get(0) else { return self.err("ErreurType", "compter attend un argument") };
                let needle: Vec<u8> = match arg {
                    Value::Int(_) | Value::Bool(_) => vec![self.bytes_item_byte(arg, "compter")?],
                    _ => self.bytes_like(arg, "compter")?,
                };
                let (start, end) = self.opt_range(raw.len(), args, 1, "compter")?;
                if needle.is_empty() {
                    return Ok(Value::Int((end - start + 1) as i64));
                }
                let mut count = 0i64;
                let mut i = start;
                while i + needle.len() <= end {
                    if raw[i..i + needle.len()] == needle[..] {
                        count += 1;
                        i += needle.len();
                    } else {
                        i += 1;
                    }
                }
                Ok(Value::Int(count))
            }
            "startswith" | "commencer_par" | "commence_par" | "endswith" | "finir_par" | "finit_par" => {
                let is_start = name.starts_with("start") || name.starts_with("commenc");
                let Some(arg) = args.get(0) else { return self.err("ErreurType", "commencer_par / finir_par attend un argument") };
                let (start, end) = self.opt_range(raw.len(), args, 1, "comparaison")?;
                let slice = &raw[start..end];
                let mut affixes: Vec<Vec<u8>> = Vec::new();
                match arg {
                    Value::Tuple(t) => {
                        for it in t.iter() {
                            affixes.push(self.bytes_like(it, "comparaison")?);
                        }
                    }
                    _ => affixes.push(self.bytes_like(arg, "comparaison")?),
                }
                let ok = affixes.iter().any(|a| if is_start { slice.starts_with(a) } else { slice.ends_with(a) });
                Ok(Value::Bool(ok))
            }
            "expandtabs" | "expandre_tabs" => {
                let tabsize = match args.get(0) {
                    Some(v) => self.as_int_val(v, "expandre_tabs")?,
                    None => 8,
                };
                let ts = tabsize.max(0) as usize;
                let mut out = Vec::new();
                let mut col = 0usize;
                for &b in raw.iter() {
                    if b == b'\t' {
                        let n = if ts == 0 { 0 } else { ts - (col % ts) };
                        out.extend(std::iter::repeat(b' ').take(n));
                        col += n;
                    } else {
                        out.push(b);
                        if b == b'\n' || b == b'\r' {
                            col = 0;
                        } else {
                            col += 1;
                        }
                    }
                }
                Ok(self.bytes_make(out, is_mut))
            }
            "find" | "trouver" | "index" | "indice" | "rfind" | "trouver_dernier" | "rindex" | "indice_dernier" => {
                let Some(arg) = args.get(0) else { return self.err("ErreurType", format!("{} attend un argument", name)) };
                let needle = match arg {
                    Value::Int(_) | Value::Bool(_) => vec![self.bytes_item_byte(arg, name)?],
                    _ => self.bytes_like(arg, name)?,
                };
                let (start, end) = self.opt_range(raw.len(), args, 1, name)?;
                let reverse = name.starts_with('r') || name.starts_with("trouver_dernier") || name.starts_with("indice_dernier");
                let found = if reverse {
                    self.bytes_rfind_range(raw, &needle, start, end)
                } else {
                    self.bytes_find_range(raw, &needle, start, end)
                };
                let raises = name == "index" || name == "indice" || name == "rindex" || name == "indice_dernier";
                match found {
                    Some(p) => Ok(Value::Int(p as i64)),
                    None => {
                        if raises {
                            self.err("ErreurValeur", "sous-chaîne introuvable")
                        } else {
                            Ok(Value::Int(-1))
                        }
                    }
                }
            }
            "isalnum" | "est_alphanum" | "isalpha" | "est_alpha" | "isascii" | "est_ascii" | "isdigit" | "est_digit"
            | "islower" | "est_minuscule" | "isspace" | "est_espace" | "istitle" | "est_titre" | "isupper" | "est_majuscule" => {
                let ok = match name {
                    "isalnum" | "est_alphanum" => !raw.is_empty() && raw.iter().all(|b| b.is_ascii_alphanumeric()),
                    "isalpha" | "est_alpha" => !raw.is_empty() && raw.iter().all(|b| b.is_ascii_alphabetic()),
                    "isascii" | "est_ascii" => raw.iter().all(|b| b.is_ascii()),
                    "isdigit" | "est_digit" => !raw.is_empty() && raw.iter().all(|b| b.is_ascii_digit()),
                    "isspace" | "est_espace" => !raw.is_empty() && raw.iter().all(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)),
                    "islower" | "est_minuscule" => {
                        let mut has_cased = false;
                        let mut ok = true;
                        for &b in raw.iter() {
                            if b.is_ascii_uppercase() {
                                ok = false;
                                break;
                            }
                            if b.is_ascii_lowercase() {
                                has_cased = true;
                            }
                        }
                        has_cased && ok
                    }
                    "isupper" | "est_majuscule" => {
                        let mut has_cased = false;
                        let mut ok = true;
                        for &b in raw.iter() {
                            if b.is_ascii_lowercase() {
                                ok = false;
                                break;
                            }
                            if b.is_ascii_uppercase() {
                                has_cased = true;
                            }
                        }
                        has_cased && ok
                    }
                    "istitle" | "est_titre" => {
                        let mut has_cased = false;
                        let mut prev_cased = false;
                        let mut ok = true;
                        for &b in raw.iter() {
                            if b.is_ascii_uppercase() {
                                if prev_cased {
                                    ok = false;
                                    break;
                                }
                                has_cased = true;
                                prev_cased = true;
                            } else if b.is_ascii_lowercase() {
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
                        has_cased && ok
                    }
                    _ => false,
                };
                Ok(Value::Bool(ok))
            }
            "join" | "joindre" => {
                let Some(seq) = args.get(0) else { return self.err("ErreurType", "joindre attend un itérable") };
                let items = self.collect(seq)?;
                let mut out = Vec::new();
                for (i, it) in items.iter().enumerate() {
                    if i > 0 {
                        out.extend_from_slice(raw);
                    }
                    out.extend_from_slice(&self.bytes_like(it, "joindre")?);
                }
                Ok(self.bytes_make(out, is_mut))
            }
            "ljust" | "aligner_gauche" | "justifier_a_gauche" | "rjust" | "aligner_droite" | "justifier_a_droite" | "zfill" | "remplir_zeros" => {
                let width = match args.get(0) {
                    Some(v) => self.as_int_val(v, name)?,
                    None => return self.err("ErreurType", format!("{} attend une largeur", name)),
                };
                let w = width.max(0) as usize;
                if raw.len() >= w {
                    return Ok(self.bytes_make(raw.clone(), is_mut));
                }
                let fill = match args.get(1) {
                    Some(v) if name != "zfill" && name != "remplir_zeros" => self.bytes_item_byte(v, name)?,
                    _ => b' ',
                };
                let pad = w - raw.len();
                let mut out = Vec::with_capacity(w);
                if name == "zfill" || name == "remplir_zeros" {
                    let mut body = raw.clone();
                    let sign = if !body.is_empty() && (body[0] == b'+' || body[0] == b'-') {
                        Some(body.remove(0))
                    } else {
                        None
                    };
                    if let Some(s) = sign {
                        out.push(s);
                    }
                    out.extend(std::iter::repeat(b'0').take(pad));
                    out.extend_from_slice(&body);
                } else if name == "ljust" || name == "aligner_gauche" || name == "justifier_a_gauche" {
                    out.extend_from_slice(raw);
                    out.extend(std::iter::repeat(fill).take(pad));
                } else {
                    out.extend(std::iter::repeat(fill).take(pad));
                    out.extend_from_slice(raw);
                }
                Ok(self.bytes_make(out, is_mut))
            }
            "lower" | "minuscule" | "upper" | "majuscule" | "swapcase" | "inverser_casse" | "title" | "titrer" => {
                let mut out = raw.clone();
                match name {
                    "lower" | "minuscule" => {
                        for b in out.iter_mut() {
                            *b = b.to_ascii_lowercase();
                        }
                    }
                    "upper" | "majuscule" => {
                        for b in out.iter_mut() {
                            *b = b.to_ascii_uppercase();
                        }
                    }
                    "swapcase" | "inverser_casse" => {
                        for b in out.iter_mut() {
                            if b.is_ascii_lowercase() {
                                *b = b.to_ascii_uppercase();
                            } else if b.is_ascii_uppercase() {
                                *b = b.to_ascii_lowercase();
                            }
                        }
                    }
                    _ => {
                        let mut prev_cased = false;
                        for b in out.iter_mut() {
                            if b.is_ascii_alphabetic() {
                                if prev_cased {
                                    *b = b.to_ascii_lowercase();
                                } else {
                                    *b = b.to_ascii_uppercase();
                                }
                                prev_cased = true;
                            } else {
                                prev_cased = false;
                            }
                        }
                    }
                }
                Ok(self.bytes_make(out, is_mut))
            }
            "lstrip" | "supprimer_espaces_gauche" | "rstrip" | "supprimer_espaces_droite" | "strip" | "supprimer_espaces" => {
                let chars: Option<Vec<u8>> = match args.get(0) {
                    Some(v) => Some(self.bytes_like(v, name)?),
                    None => None,
                };
                let should_strip = |b: u8| match &chars {
                    Some(cs) => cs.contains(&b),
                    None => matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c),
                };
                let mut start = 0usize;
                let mut end = raw.len();
                if name == "lstrip" || name == "supprimer_espaces_gauche" || name == "strip" || name == "supprimer_espaces" {
                    while start < end && should_strip(raw[start]) {
                        start += 1;
                    }
                }
                if name == "rstrip" || name == "supprimer_espaces_droite" || name == "strip" || name == "supprimer_espaces" {
                    while end > start && should_strip(raw[end - 1]) {
                        end -= 1;
                    }
                }
                Ok(self.bytes_make(raw[start..end].to_vec(), is_mut))
            }
            "partition" | "partitionner" | "rpartition" | "rpartitionner" => {
                let Some(arg) = args.get(0) else { return self.err("ErreurType", format!("{} attend un séparateur", name)) };
                let sep = self.bytes_like(arg, name)?;
                if sep.is_empty() {
                    return self.err("ErreurValeur", "le séparateur ne peut pas être vide");
                }
                let reverse = name.starts_with('r');
                let pos = if reverse {
                    self.bytes_rfind_range(raw, &sep, 0, raw.len())
                } else {
                    self.bytes_find_range(raw, &sep, 0, raw.len())
                };
                let (before, mid, after) = match pos {
                    Some(p) => (raw[..p].to_vec(), sep.clone(), raw[p + sep.len()..].to_vec()),
                    None => {
                        if reverse {
                            (Vec::new(), Vec::new(), raw.clone())
                        } else {
                            (raw.clone(), Vec::new(), Vec::new())
                        }
                    }
                };
                Ok(tuple_val(vec![self.bytes_make(before, is_mut), self.bytes_make(mid, is_mut), self.bytes_make(after, is_mut)]))
            }
            "removeprefix" | "supprimer_prefixe" | "removesuffix" | "supprimer_suffixe" => {
                let Some(arg) = args.get(0) else { return self.err("ErreurType", format!("{} attend un argument", name)) };
                let fix = self.bytes_like(arg, name)?;
                let is_prefix = name == "removeprefix" || name == "supprimer_prefixe";
                let out = if is_prefix && raw.starts_with(&fix) {
                    raw[fix.len()..].to_vec()
                } else if !is_prefix && raw.ends_with(&fix) {
                    raw[..raw.len() - fix.len()].to_vec()
                } else {
                    raw.clone()
                };
                Ok(self.bytes_make(out, is_mut))
            }
            "replace" | "remplacer" => {
                let Some(old_v) = args.get(0) else { return self.err("ErreurType", "remplacer attend deux octets") };
                let Some(new_v) = args.get(1) else { return self.err("ErreurType", "remplacer attend deux octets") };
                let old = self.bytes_like(old_v, "remplacer")?;
                let new = self.bytes_like(new_v, "remplacer")?;
                let count = match args.get(2) {
                    Some(v) => self.as_int_val(v, "remplacer")?,
                    None => -1,
                };
                let mut out = Vec::new();
                let mut i = 0usize;
                let mut done = 0i64;
                while i < raw.len() {
                    if (count < 0 || done < count) && !old.is_empty() && i + old.len() <= raw.len() && raw[i..i + old.len()] == old[..] {
                        out.extend_from_slice(&new);
                        i += old.len();
                        done += 1;
                    } else {
                        out.push(raw[i]);
                        i += 1;
                    }
                }
                Ok(self.bytes_make(out, is_mut))
            }
            "split" | "diviser" | "rsplit" | "diviser_droite" | "splitlines" | "diviser_lignes" => {
                let reverse = name == "rsplit" || name == "diviser_droite";
                if name == "splitlines" || name == "diviser_lignes" {
                    let keepends = match args.get(0) {
                        Some(v) => self.truthy(v),
                        None => false,
                    };
                    let mut out = Vec::new();
                    let mut start = 0usize;
                    let mut i = 0usize;
                    while i < raw.len() {
                        if raw[i] == b'\n' || (raw[i] == b'\r' && raw.get(i + 1) != Some(&b'\n')) {
                            let end = if keepends { i + 1 } else { i };
                            out.push(self.bytes_make(raw[start..end].to_vec(), is_mut));
                            i += 1;
                            start = i;
                        } else if raw[i] == b'\r' && raw.get(i + 1) == Some(&b'\n') {
                            let end = if keepends { i + 2 } else { i };
                            out.push(self.bytes_make(raw[start..end].to_vec(), is_mut));
                            i += 2;
                            start = i;
                        } else {
                            i += 1;
                        }
                    }
                    if start < raw.len() {
                        out.push(self.bytes_make(raw[start..].to_vec(), is_mut));
                    }
                    return Ok(list_val(out));
                }
                let maxsplit = match args.get(1) {
                    Some(v) => self.as_int_val(v, name)?,
                    None => -1,
                };
                let sep: Option<Vec<u8>> = match args.get(0) {
                    None | Some(Value::None) => None,
                    Some(v) => Some(self.bytes_like(v, name)?),
                };
                if let Some(sep) = &sep {
                    if sep.is_empty() {
                        return self.err("ErreurValeur", "le séparateur ne peut pas être vide");
                    }
                }
                let mut parts: Vec<Vec<u8>> = Vec::new();
                if reverse {
                    let mut end = raw.len();
                    let mut remaining = maxsplit;
                    while remaining != 0 {
                        if let Some(sep) = &sep {
                            match self.bytes_rfind_range(raw, sep, 0, end) {
                                Some(pos) => {
                                    parts.push(raw[pos + sep.len()..end].to_vec());
                                    end = pos;
                                    if remaining > 0 {
                                        remaining -= 1;
                                    }
                                }
                                None => break,
                            }
                        } else {
                            let mut e = end;
                            while e > 0 && matches!(raw[e - 1], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
                                e -= 1;
                            }
                            if e == 0 {
                                end = 0;
                                break;
                            }
                            let mut p = e;
                            while p > 0 && !matches!(raw[p - 1], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
                                p -= 1;
                            }
                            parts.push(raw[p..e].to_vec());
                            end = p;
                            if remaining > 0 {
                                remaining -= 1;
                            }
                        }
                    }
                    if end > 0 {
                        let start = raw[..end].iter().position(|b| !matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)).unwrap_or(end);
                        if sep.is_some() || start < end {
                            parts.push(raw[start..end].to_vec());
                        }
                    }
                    parts.reverse();
                } else if sep.is_none() {
                    let mut i = 0usize;
                    let mut remaining = maxsplit;
                    while i < raw.len() {
                        while i < raw.len() && matches!(raw[i], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
                            i += 1;
                        }
                        if i >= raw.len() {
                            break;
                        }
                        if remaining == 0 {
                            parts.push(raw[i..].to_vec());
                            break;
                        }
                        let start = i;
                        while i < raw.len() && !matches!(raw[i], b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
                            i += 1;
                        }
                        parts.push(raw[start..i].to_vec());
                        if remaining > 0 {
                            remaining -= 1;
                        }
                    }
                } else {
                    let sep = sep.as_ref().unwrap();
                    let mut start = 0usize;
                    let mut remaining = maxsplit;
                    let mut i = 0usize;
                    while i + sep.len() <= raw.len() {
                        if (remaining < 0 || remaining > 0) && raw[i..i + sep.len()] == sep[..] {
                            parts.push(raw[start..i].to_vec());
                            i += sep.len();
                            start = i;
                            if remaining > 0 {
                                remaining -= 1;
                            }
                        } else {
                            i += 1;
                        }
                    }
                    parts.push(raw[start..].to_vec());
                }
                Ok(list_val(parts.into_iter().map(|p| self.bytes_make(p, is_mut)).collect()))
            }
            "translate" | "traduire" => {
                let mut table: Vec<u8> = (0..=255u8).collect();
                match args.get(0) {
                    Some(Value::Dict(d)) => {
                        for (k, v) in d.borrow().entries.clone() {
                            let from = match k {
                                Value::Int(n) if (0..=255).contains(&n) => n as usize,
                                _ => return self.err("ErreurValeur", "clé de table invalide"),
                            };
                            table[from] = match v {
                                Value::Int(n) if (0..=255).contains(&n) => n as u8,
                                Value::None => from as u8,
                                _ => return self.err("ErreurValeur", "valeur de table invalide"),
                            };
                        }
                    }
                    Some(Value::Bytes(b)) => {
                        if b.len() != 256 {
                            return self.err("ErreurValeur", "la table de traduction doit contenir 256 octets");
                        }
                        table = b.as_ref().clone();
                    }
                    Some(Value::ByteArray(b)) => {
                        let t = b.borrow();
                        if t.len() != 256 {
                            return self.err("ErreurValeur", "la table de traduction doit contenir 256 octets");
                        }
                        table = t.clone();
                    }
                    _ => return self.err("ErreurType", "traduire attend une table de traduction"),
                }
                let mut deleted = [false; 256];
                if let Some(delete) = args.get(1) {
                    for b in self.bytes_like(delete, "traduire")? {
                        deleted[b as usize] = true;
                    }
                }
                let out: Vec<u8> = raw.iter()
                    .filter(|b| !deleted[**b as usize])
                    .map(|b| table[*b as usize])
                    .collect();
                Ok(self.bytes_make(out, is_mut))
            }
            "append" | "ajouter" | "clear" | "vider" | "copy" | "copier" | "extend" | "etendre" | "insert" | "inserer"
            | "pop" | "extraire" | "remove" | "retirer" | "resize" | "redimensionner" | "reverse" | "inverser" => {
                if !is_mut {
                    return self.err("ErreurType", "les octets sont immuables ; utilisez tableau_octets");
                }
                match name {
                    "append" | "ajouter" => {
                        let Some(arg) = args.get(0) else { return self.err("ErreurType", "ajouter attend un entier") };
                        let b = self.bytes_item_byte(arg, "ajouter")?;
                        raw.push(b);
                        Ok(Value::None)
                    }
                    "clear" | "vider" => {
                        raw.clear();
                        Ok(Value::None)
                    }
                    "copy" | "copier" => Ok(Value::ByteArray(Rc::new(RefCell::new(raw.clone())))),
                    "extend" | "etendre" => {
                        let Some(arg) = args.get(0) else { return self.err("ErreurType", "etendre attend un itérable") };
                        match arg {
                            Value::Bytes(_) | Value::ByteArray(_) | Value::MemoryView(_) => {
                                raw.extend_from_slice(&self.bytes_like(arg, "etendre")?);
                            }
                            other => {
                                for it in self.collect(other)? {
                                    raw.push(self.bytes_item_byte(&it, "etendre")?);
                                }
                            }
                        }
                        Ok(Value::None)
                    }
                    "insert" | "inserer" => {
                        if args.len() < 2 {
                            return self.err("ErreurType", "inserer attend un indice et un entier");
                        }
                        let idx = self.as_int_val(&args[0], "inserer")?;
                        let b = self.bytes_item_byte(&args[1], "inserer")?;
                        let n = raw.len() as i64;
                        let i = if idx < 0 { (idx + n).max(0) } else { idx.min(n) } as usize;
                        raw.insert(i, b);
                        Ok(Value::None)
                    }
                    "pop" | "extraire" => {
                        if raw.is_empty() {
                            return self.err("ErreurIndex", "extraire d'un tableau vide");
                        }
                        let idx = match args.get(0) {
                            Some(v) => self.as_int_val(v, "extraire")?,
                            None => -1,
                        };
                        let n = raw.len() as i64;
                        let i = if idx < 0 { idx + n } else { idx };
                        if i < 0 || i >= n {
                            return self.err("ErreurIndex", "indice hors limites");
                        }
                        let v = raw.remove(i as usize);
                        Ok(Value::Int(v as i64))
                    }
                    "remove" | "retirer" => {
                        let Some(arg) = args.get(0) else { return self.err("ErreurType", "retirer attend un entier") };
                        let b = self.bytes_item_byte(arg, "retirer")?;
                        if let Some(pos) = raw.iter().position(|x| *x == b) {
                            raw.remove(pos);
                            Ok(Value::None)
                        } else {
                            self.err("ErreurValeur", "octet absent du tableau")
                        }
                    }
                    "resize" | "redimensionner" => {
                        let Some(v) = args.get(0) else { return self.err("ErreurType", "redimensionner attend une longueur") };
                        let n = self.as_int_val(v, "redimensionner")?;
                        if n < 0 {
                            return self.err("ErreurValeur", "longueur négative");
                        }
                        raw.resize(n as usize, 0);
                        Ok(Value::None)
                    }
                    "reverse" | "inverser" => {
                        raw.reverse();
                        Ok(Value::None)
                    }
                    _ => unreachable!(),
                }
            }
            other => self.err("ErreurAttribut", format!("les octets n'ont pas de méthode « {} »", other)),
        }
    }

    fn memoryview_method(&mut self, mv: &Rc<RefCell<MemoryViewData>>, name: &str, args: &[Value], _kwargs: &[(String, Value)]) -> Result<Value, Value> {
        match name {
            "cast" | "reinterpreter" => {
                let Some(Value::Str(fmt_s)) = args.get(0) else { return self.err("ErreurType", "reinterpreter attend un format") };
                let fmt_str = fmt_s.trim();
                if fmt_str.chars().count() != 1 {
                    return self.err("ErreurValeur", "format de vue mémoire invalide (un seul caractère attendu)");
                }
                let fmt = fmt_str.chars().next().unwrap();
                let Some(size) = mv_itemsize(fmt) else {
                    return self.err("ErreurValeur", format!("format de vue mémoire non pris en charge : « {} »", fmt));
                };
                let (released, source, start, len, readonly) = {
                    let m = mv.borrow();
                    (m.released, m.source.clone(), m.start, m.len, m.readonly)
                };
                if released {
                    return self.err("ErreurValeur", "la vue mémoire a été libérée");
                }
                if len % size != 0 {
                    return self.err("ErreurValeur", "la longueur de la vue n'est pas un multiple de la taille du format");
                }
                Ok(Value::MemoryView(Rc::new(RefCell::new(MemoryViewData {
                    source, start, len, readonly, format: fmt, released: false,
                }))))
            }
            "count" | "compter" => {
                let Some(target) = args.get(0) else { return self.err("ErreurType", "compter attend une valeur") };
                let vals = self.memoryview_values(mv)?;
                let mut n = 0i64;
                for v in vals {
                    if self.values_equal(&v, target)? {
                        n += 1;
                    }
                }
                Ok(Value::Int(n))
            }
            "index" | "indice" => {
                let Some(target) = args.get(0) else { return self.err("ErreurType", "indice attend une valeur") };
                let vals = self.memoryview_values(mv)?;
                for (i, v) in vals.iter().enumerate() {
                    if self.values_equal(v, target)? {
                        return Ok(Value::Int(i as i64));
                    }
                }
                self.err("ErreurValeur", "valeur introuvable dans la vue mémoire")
            }
            "hex" | "hexadecimal" => {
                let raw = self.memoryview_raw(mv)?;
                Ok(Value::str(raw.iter().map(|b| format!("{:02x}", b)).collect::<String>()))
            }
            "release" | "liberer" => {
                let mut m = mv.borrow_mut();
                m.released = true;
                m.len = 0;
                Ok(Value::None)
            }
            "tobytes" | "en_octets" | "vers_octets" => {
                let raw = self.memoryview_raw(mv)?;
                Ok(Value::Bytes(Rc::new(raw)))
            }
            "tolist" | "vers_liste" => {
                let vals = self.memoryview_values(mv)?;
                Ok(list_val(vals))
            }
            "toreadonly" | "en_lecture_seule" => {
                let (released, source, start, len, format) = {
                    let m = mv.borrow();
                    (m.released, m.source.clone(), m.start, m.len, m.format)
                };
                if released {
                    return self.err("ErreurValeur", "la vue mémoire a été libérée");
                }
                Ok(Value::MemoryView(Rc::new(RefCell::new(MemoryViewData {
                    source, start, len, readonly: true, format, released: false,
                }))))
            }
            other => self.err("ErreurAttribut", format!("la vue mémoire n'a pas de méthode « {} »", other)),
        }
    }
}

