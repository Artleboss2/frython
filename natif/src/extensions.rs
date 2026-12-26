//! Extensions du langage : fonctions intégrées et méthodes complémentaires.

use crate::builtins::kw;
use crate::interp::Interpreter;
use crate::value::*;
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) fn fmt_complex(re: f64, im: f64) -> String {
    fn num(x: f64) -> String {
        if x == 0.0 {
            return "0".to_string();
        }
        if x.fract() == 0.0 && x.abs() < 1e16 {
            format!("{}", x as i64)
        } else {
            format!("{}", x)
        }
    }
    if re == 0.0 && !re.is_sign_negative() {
        format!("{}j", num(im))
    } else {
        let sign = if im < 0.0 || (im == 0.0 && im.is_sign_negative()) { "-" } else { "+" };
        format!("({}{}{}j)", num(re), sign, num(im.abs()))
    }
}

impl Interpreter {
    fn callable_value(&self, v: &Value) -> bool {
        matches!(
            v,
            Value::Func(_) | Value::Builtin(_) | Value::Bound(_) | Value::Method(_) | Value::Class(_)
                | Value::StaticMethod(_) | Value::ClassMethod(_)
        )
    }

    fn type_name_of_builtin(name: &str) -> Option<&'static str> {
        Some(match name {
            "int" | "entier" => "entier",
            "float" | "decimal" => "décimal",
            "bool" | "booleen" => "booléen",
            "str" | "chaine" => "chaîne",
            "bytes" | "octets" => "octets",
            "bytearray" | "tableau_octets" | "tableau" => "tableau_octets",
            "complex" | "complexe" => "complexe",
            "list" | "liste" => "liste",
            "tuple" => "tuple",
            "dict" | "dictionnaire" => "dictionnaire",
            "set" | "ensemble" => "ensemble",
            "frozenset" | "fige" | "ensemble_fige" => "ensemble_fige",
            "memoryview" | "vue_memoire" => "vue_memoire",
            "range" | "intervalle" => "intervalle",
            "slice" | "tranche" => "tranche",
            "type" => "type",
            "object" | "objet" => "objet",
            "property" | "propriete" => "propriete",
            "None" | "Rien" => "rien",
            "Ellipsis" => "ellipse",
            _ => return None,
        })
    }

    fn isinstance_check(&mut self, obj: &Value, classinfo: &Value) -> Result<bool, Value> {
        match classinfo {
            Value::Tuple(t) => {
                for it in t.iter() {
                    if self.isinstance_check(obj, it)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Value::Class(c) => match obj {
                Value::Instance(i) => {
                    if Rc::ptr_eq(&i.class, c) {
                        return Ok(true);
                    }
                    let mut stack: Vec<Rc<Class>> = i.class.bases.clone();
                    while let Some(b) = stack.pop() {
                        if Rc::ptr_eq(&b, c) {
                            return Ok(true);
                        }
                        stack.extend(b.bases.clone());
                    }
                    Ok(false)
                }
                Value::Exc(e) if c.is_error => Ok(e.kind == c.name.as_ref()
                    || e.bases.iter().any(|b| b == c.name.as_ref())),
                _ => Ok(false),
            },
            Value::Builtin(b) => match Self::type_name_of_builtin(b) {
                Some(tn) => self.isinstance_check(obj, &Value::TypeName(Rc::new(tn.into()))),
                None => Ok(false),
            },
            Value::TypeName(t) => {
                let tn: &str = t;
                let got = obj.type_name();
                if got == tn {
                    return Ok(true);
                }
                let ok = match tn {
                    "entier" => matches!(obj, Value::Int(_) | Value::Bool(_)),
                    "décimal" => matches!(obj, Value::Float(_) | Value::Int(_) | Value::Bool(_)),
                    "complexe" => matches!(obj, Value::Complex(_) | Value::Float(_) | Value::Int(_) | Value::Bool(_)),
                    "booléen" => matches!(obj, Value::Bool(_)),
                    "objet" => true,
                    "type" => matches!(obj, Value::TypeName(_) | Value::Class(_)),
                    _ => false,
                };
                Ok(ok)
            }
            _ => Ok(false),
        }
    }

    fn issubclass_check(&mut self, cls: &Value, info: &Value) -> Result<bool, Value> {
        match info {
            Value::Tuple(t) => {
                for it in t.iter() {
                    if self.issubclass_check(cls, it)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Value::Class(target) => match cls {
                Value::Class(c) => {
                    if Rc::ptr_eq(c, target) {
                        return Ok(true);
                    }
                    let mut stack: Vec<Rc<Class>> = c.bases.clone();
                    while let Some(b) = stack.pop() {
                        if Rc::ptr_eq(&b, target) {
                            return Ok(true);
                        }
                        stack.extend(b.bases.clone());
                    }
                    Ok(false)
                }
                _ => Ok(false),
            },
            Value::Builtin(b) => match Self::type_name_of_builtin(b) {
                Some(tn) => self.issubclass_check(cls, &Value::TypeName(Rc::new(tn.into()))),
                None => Ok(false),
            },
            Value::TypeName(t) => {
                let sub = match cls {
                    Value::TypeName(x) => x.to_string(),
                    Value::Builtin(b) => Self::type_name_of_builtin(b).unwrap_or("").to_string(),
                    Value::Class(c) => c.name.to_string(),
                    _ => return Ok(false),
                };
                let sup: &str = t;
                let ok = sub.as_str() == sup
                    || (sup == "entier" && sub == "booléen")
                    || (sup == "objet")
                    || (sup == "type" && matches!(cls, Value::TypeName(_) | Value::Class(_)));
                Ok(ok)
            }
            _ => Ok(false),
        }
    }

    pub(crate) fn known_methods_for(&self, v: &Value) -> &'static [&'static str] {
        match v {
            Value::Str(_) => &[
                "capitaliser", "capitalize", "centrer", "center", "compter", "count", "encoder", "encode",
                "finir_par", "endswith", "expandre_tabs", "expandtabs", "trouver", "find", "formater", "format",
                "formater_map", "format_map", "indice", "index", "est_alphanum", "isalnum", "est_alpha", "isalpha",
                "est_ascii", "isascii", "est_decimal", "isdecimal", "est_digit", "isdigit", "est_identifiant",
                "isidentifier", "est_minuscule", "islower", "est_numerique", "isnumeric", "est_imprimable",
                "isprintable", "est_espace", "isspace", "est_titre", "istitle", "est_majuscule", "isupper",
                "joindre", "join", "aligner_gauche", "ljust", "minuscule", "lower", "supprimer_espaces_gauche",
                "lstrip", "creer_table", "maketrans", "partitionner", "partition", "supprimer_prefixe",
                "removeprefix", "supprimer_suffixe", "removesuffix", "remplacer", "replace", "trouver_dernier",
                "rfind", "indice_dernier", "rindex", "aligner_droite", "rjust", "rpartitionner", "rpartition",
                "diviser_droite", "rsplit", "supprimer_espaces_droite", "rstrip", "diviser", "split",
                "diviser_lignes", "splitlines", "commencer_par", "startswith", "supprimer_espaces", "strip",
                "inverser_casse", "swapcase", "titrer", "title", "traduire", "translate", "majuscule", "upper",
                "remplir_zeros", "zfill", "replier_casse", "casefold",
            ],
            Value::List(_) => &[
                "ajouter", "append", "vider", "clear", "copier", "copy", "compter", "count", "etendre", "extend",
                "indice", "index", "inserer", "insert", "extraire", "pop", "retirer", "remove", "inverser",
                "reverse", "trier", "sort",
            ],
            Value::Tuple(_) => &["compter", "count", "indice", "index"],
            Value::Dict(_) => &[
                "vider", "clear", "copier", "copy", "depuis_cles", "fromkeys", "obtenir", "get", "elements", "items",
                "cles", "keys", "extraire", "pop", "extraire_dernier", "popitem", "definir_defaut", "setdefault",
                "obtenir_ou_creer", "mettre_a_jour", "update", "valeurs", "values",
            ],
            Value::Set(_) => &[
                "ajouter", "ajouter_ensemble", "add", "vider", "clear", "copier", "copy", "difference", "difference_sur_place",
                "difference_update", "ecarter", "discard", "intersection", "intersection_sur_place",
                "intersection_update", "est_disjoint", "isdisjoint", "est_sous_ensemble", "issubset",
                "est_sur_ensemble", "issuperset", "extraire_aleatoire", "pop", "retirer", "remove",
                "difference_symetrique", "symmetric_difference", "difference_symetrique_sur_place",
                "diff_sym_sur_place", "symmetric_difference_update", "union", "mettre_a_jour", "update",
            ],
            Value::Int(_) | Value::Bool(_) => &[
                "rapport_entier", "as_integer_ratio", "compter_bits", "bit_count", "longueur_bits", "bit_length",
                "conjugue", "conjugate", "depuis_octets", "from_bytes", "est_entier", "is_integer",
                "vers_octets", "to_bytes",
            ],
            Value::Float(_) => &[
                "rapport_entier", "as_integer_ratio", "conjugue", "conjugate", "depuis_nombre", "from_number",
                "depuis_hexadecimal", "fromhex", "hexadecimal", "hex", "est_entier", "is_integer",
            ],
            Value::Bytes(_) | Value::ByteArray(_) => &[
                "capitaliser", "capitalize", "centrer", "center", "compter", "count", "decoder", "decode",
                "finir_par", "endswith", "expandre_tabs", "expandtabs", "trouver", "find", "depuis_hexadecimal",
                "fromhex", "hexadecimal", "hex", "indice", "index", "est_alphanum", "isalnum", "est_alpha",
                "isalpha", "est_ascii", "isascii", "est_digit", "isdigit", "est_minuscule", "islower",
                "est_espace", "isspace", "est_titre", "istitle", "est_majuscule", "isupper", "joindre", "join",
                "aligner_gauche", "ljust", "minuscule", "lower", "supprimer_espaces_gauche", "lstrip",
                "creer_table", "maketrans", "partitionner", "partition", "supprimer_prefixe", "removeprefix",
                "supprimer_suffixe", "removesuffix", "remplacer", "replace", "trouver_dernier", "rfind",
                "indice_dernier", "rindex", "aligner_droite", "rjust", "rpartitionner", "rpartition",
                "diviser_droite", "rsplit", "supprimer_espaces_droite", "rstrip", "diviser", "split",
                "diviser_lignes", "splitlines", "commencer_par", "startswith", "supprimer_espaces", "strip",
                "inverser_casse", "swapcase", "titrer", "title", "traduire", "translate", "majuscule", "upper",
                "remplir_zeros", "zfill", "ajouter", "append", "vider", "clear", "copier", "copy", "etendre",
                "extend", "inserer", "insert", "extraire", "pop", "retirer", "remove", "redimensionner",
                "resize", "inverser", "reverse",
            ],
            Value::MemoryView(_) => &[
                "reinterpreter", "cast", "compter", "count", "hexadecimal", "hex", "indice", "index",
                "liberer", "release", "en_octets", "vers_octets", "tobytes", "vers_liste", "tolist", "en_lecture_seule",
                "toreadonly",
            ],
            Value::Complex(_) => &["conjugue", "conjugate"],
            Value::Range(_) => &["compter", "count", "indice", "index"],
            Value::Slice(_) => &["indices"],
            Value::Property(_) => &["accesseur", "getter", "modificateur", "setter", "suppresseur", "deleter"],
            Value::TypeName(_) | Value::Class(_) => &["ordre_resolution", "mro"],
            _ => &[],
        }
    }

    pub(crate) fn has_attr_impl(&mut self, obj: &Value, name: &str) -> bool {
        match obj {
            Value::Instance(inst) => {
                if inst.fields.borrow().contains_key(name) {
                    return true;
                }
                if inst.class.find_method(name).is_some() || inst.class.find_attr(name).is_some() {
                    return true;
                }
                self.known_methods_for(obj).contains(&name)
            }
            Value::Class(cls) => {
                cls.find_method(name).is_some() || cls.find_attr(name).is_some()
                    || self.known_methods_for(obj).contains(&name)
            }
            Value::Module(_) | Value::UserModule(_) => self.get_attr(obj, name).is_ok(),
            Value::Exc(_) => matches!(name, "message" | "type" | "trace"),
            Value::Func(_) => matches!(name, "__name__" | "__doc__"),
            Value::Regex(_) => matches!(name, "motif" | "pattern" | "source" | "groupes" | "groups"),
            _ => self.known_methods_for(obj).contains(&name),
        }
    }

    fn float_from_hex(&mut self, s: &str) -> Result<f64, Value> {
        let raw = s.trim();
        let (neg, rest) = if let Some(r) = raw.strip_prefix('-') {
            (true, r)
        } else if let Some(r) = raw.strip_prefix('+') {
            (false, r)
        } else {
            (false, raw)
        };
        let lower = rest.to_ascii_lowercase();
        let Some(hexpart) = lower.strip_prefix("0x") else {
            return self.err("ErreurValeur", format!("nombre hexadécimal invalide : « {} »", s));
        };
        if hexpart.is_empty() {
            return self.err("ErreurValeur", format!("nombre hexadécimal invalide : « {} »", s));
        }
        let (mant_str, exp_str) = match hexpart.split_once('p') {
            Some((m, e)) => (m, Some(e)),
            None => (hexpart, None),
        };
        let exp: i32 = match exp_str {
            Some(e) => match e.parse::<i32>() {
                Ok(v) => v,
                Err(_) => return self.err("ErreurValeur", format!("exposant hexadécimal invalide : « {} »", s)),
            },
            None => 0,
        };
        let (int_str, frac_str) = match mant_str.split_once('.') {
            Some((a, b)) => (a, b),
            None => (mant_str, ""),
        };
        let parse_digits = |t: &str| -> Result<Vec<u32>, Value> {
            let mut out = Vec::new();
            for c in t.chars() {
                match c.to_digit(16) {
                    Some(d) => out.push(d),
                    None => return self.err("ErreurValeur", format!("nombre hexadécimal invalide : « {} »", s)),
                }
            }
            Ok(out)
        };
        let int_digits = parse_digits(int_str)?;
        let frac_digits = parse_digits(frac_str)?;
        if int_digits.is_empty() && frac_digits.is_empty() {
            return self.err("ErreurValeur", format!("nombre hexadécimal invalide : « {} »", s));
        }
        let mut val = 0.0f64;
        for d in int_digits {
            val = val * 16.0 + d as f64;
        }
        let mut factor = 1.0 / 16.0;
        for d in frac_digits {
            val += d as f64 * factor;
            factor /= 16.0;
        }
        let result = val * 2f64.powi(exp);
        Ok(if neg { -result } else { result })
    }

    fn float_to_hex(x: f64) -> String {
        if x.is_nan() {
            return "nan".to_string();
        }
        if x.is_infinite() {
            return if x < 0.0 { "-inf".to_string() } else { "inf".to_string() };
        }
        if x == 0.0 {
            return if x.is_sign_negative() { "-0x0.0p+0".to_string() } else { "0x0.0p+0".to_string() };
        }
        let sign = if x < 0.0 { "-" } else { "" };
        let bits = x.abs().to_bits();
        let exp_bits = ((bits >> 52) & 0x7ff) as i32;
        let frac = bits & ((1u64 << 52) - 1);
        let (mant, e) = if exp_bits == 0 {
            let highest = 63 - frac.leading_zeros() as i32;
            let shift = 52 - highest;
            let m = (frac << shift) & ((1u64 << 52) - 1);
            (m, -1022 - shift)
        } else {
            (frac, exp_bits - 1023)
        };
        format!("{}0x1.{:013x}p{}{}", sign, mant, if e >= 0 { "+" } else { "-" }, e.abs())
    }

    fn complex_parse(&mut self, s: &str) -> Result<ComplexV, Value> {
        let cleaned: String = s.chars().filter(|c| !c.is_whitespace()).collect();
        if cleaned.is_empty() {
            return self.err("ErreurValeur", "chaîne complexe vide");
        }
        if !cleaned.ends_with('j') && !cleaned.ends_with('J') {
            return match cleaned.parse::<f64>() {
                Ok(v) => Ok(ComplexV { re: v, im: 0.0 }),
                Err(_) => self.err("ErreurValeur", format!("complexe invalide : « {} »", s)),
            };
        }
        let body = &cleaned[..cleaned.len() - 1];
        let mut split_at: Option<usize> = None;
        for (i, c) in body.char_indices().rev() {
            if i == 0 {
                break;
            }
            let prev = body[..i].chars().last().unwrap_or('x');
            if (c == '+' || c == '-') && !matches!(prev, 'e' | 'E') {
                split_at = Some(i);
                break;
            }
        }
        let (re_str, im_str) = match split_at {
            Some(i) => (&body[..i], &body[i..]),
            None => ("", body),
        };
        let parse_part = |t: &str| -> Option<f64> {
            if t.is_empty() || t == "+" { Some(1.0) }
            else if t == "-" { Some(-1.0) }
            else { t.parse::<f64>().ok() }
        };
        let re = if re_str.is_empty() { 0.0 } else {
            match parse_part(re_str) {
                Some(v) => v,
                None => return self.err("ErreurValeur", format!("complexe invalide : « {} »", s)),
            }
        };
        let im = match parse_part(im_str) {
            Some(v) => v,
            None => return self.err("ErreurValeur", format!("complexe invalide : « {} »", s)),
        };
        Ok(ComplexV { re, im })
    }

    fn number_as_complex(&mut self, v: &Value) -> Result<ComplexV, Value> {
        match v {
            Value::Complex(c) => Ok(**c),
            Value::Int(n) => Ok(ComplexV { re: *n as f64, im: 0.0 }),
            Value::Float(f) => Ok(ComplexV { re: *f, im: 0.0 }),
            Value::Bool(b) => Ok(ComplexV { re: (*b as i64) as f64, im: 0.0 }),
            other => self.err("ErreurType", format!("un nombre est attendu, pas « {} »", other.type_name())),
        }
    }

    fn float_as_integer_ratio(&mut self, f: f64) -> Result<(i64, i64), Value> {
        if f.is_nan() {
            return self.err("ErreurValeur", "impossible de convertir NaN en rapport entier");
        }
        if f.is_infinite() {
            return self.err("ErreurDebordement", "impossible de convertir l'infini en rapport entier");
        }
        if f == 0.0 {
            return Ok((0, 1));
        }
        let neg = f < 0.0;
        let bits = f.abs().to_bits();
        let exp_bits = ((bits >> 52) & 0x7ff) as i32;
        let frac = bits & ((1u64 << 52) - 1);
        let (mant, exp2) = if exp_bits == 0 {
            (frac as u128, -1022 - 52)
        } else {
            ((frac | (1u64 << 52)) as u128, exp_bits - 1023 - 52)
        };
        let mut num = mant;
        let mut den: u128 = 1;
        if exp2 >= 0 {
            if exp2 >= 64 {
                return self.err("ErreurDebordement", "rapport entier trop grand pour un entier 64 bits");
            }
            num <<= exp2;
        } else {
            let shift = (-exp2) as u32;
            if shift >= 128 {
                let tz = num.trailing_zeros();
                if shift - tz >= 128 {
                    return self.err("ErreurDebordement", "rapport entier trop grand pour un entier 64 bits");
                }
                num >>= tz;
                den <<= shift - tz;
            } else {
                den <<= shift;
            }
        }
        let tz = num.trailing_zeros().min(den.trailing_zeros());
        num >>= tz;
        den >>= tz;
        if num > i64::MAX as u128 || den > i64::MAX as u128 {
            return self.err("ErreurDebordement", "rapport entier trop grand pour un entier 64 bits");
        }
        let n = num as i64;
        let d = den as i64;
        Ok(if neg { (-n, d) } else { (n, d) })
    }

    fn int_to_bytes(&mut self, n: i64, args: &[Value], kwargs: &[(String, Value)], what: &str) -> Result<Vec<u8>, Value> {
        let length = match args.get(0) {
            Some(v) => self.as_int_val(v, what)?,
            None => 1,
        };
        if length < 0 {
            return self.err("ErreurValeur", "longueur négative pour vers_octets");
        }
        let order = match args.get(1) {
            Some(Value::Str(s)) => s.to_string(),
            Some(Value::None) | None => match kw(kwargs, &["byteorder", "ordre"]) {
                Some(Value::Str(s)) => s.to_string(),
                _ => "big".to_string(),
            },
            Some(other) => return self.err("ErreurType", format!("{} : ordre d'octets invalide de type « {} »", what, other.type_name())),
        };
        let signed = match kw(kwargs, &["signed", "signe"]) {
            Some(v) => self.truthy(&v),
            None => false,
        };
        let little = match order.to_lowercase().as_str() {
            "little" | "petit" => true,
            "big" | "grand" => false,
            other => return self.err("ErreurValeur", format!("ordre d'octets invalide : « {} »", other)),
        };
        let len = length as usize;
        if len == 0 {
            if n == 0 {
                return Ok(Vec::new());
            }
            return self.err("ErreurDebordement", "entier trop grand pour 0 octet");
        }
        if len > 8 {
            if n < 0 && !signed {
                return self.err("ErreurDebordement", "entier négatif interdit sans signe");
            }
            // Les entiers natifs tiennent sur 64 bits : au-delà de 8 octets, on complète
            // avec le bit de signe (0xFF pour un négatif signé, 0x00 sinon).
            let fill = if signed && n < 0 { 0xffu8 } else { 0x00u8 };
            let mut out = vec![fill; len];
            let low = n as u64;
            if little {
                out[..8].copy_from_slice(&low.to_le_bytes());
            } else {
                out[len - 8..].copy_from_slice(&low.to_be_bytes());
            }
            return Ok(out);
        }
        let bits = (len * 8) as u32;
        let fits = if signed {
            let min = -(1i128 << (bits - 1));
            let max = (1i128 << (bits - 1)) - 1;
            (n as i128) >= min && (n as i128) <= max
        } else {
            n >= 0 && (n as i128) <= ((1i128 << bits) - 1)
        };
        if !fits {
            return self.err("ErreurDebordement", "entier trop grand pour la longueur demandée");
        }
        let val: u128 = if n < 0 {
            ((1u128 << bits) as i128 + n as i128) as u128
        } else {
            n as u128
        };
        let le = (val as u64).to_le_bytes();
        let be = (val as u64).to_be_bytes();
        let mut out = Vec::with_capacity(len);
        if little {
            out.extend_from_slice(&le[..len]);
        } else {
            out.extend_from_slice(&be[8 - len..]);
        }
        Ok(out)
    }

    fn bytes_to_int(&mut self, raw: &[u8], args: &[Value], kwargs: &[(String, Value)], what: &str) -> Result<i64, Value> {
        let order = match args.get(1) {
            Some(Value::Str(s)) => s.to_string(),
            Some(Value::None) | None => match kw(kwargs, &["byteorder", "ordre"]) {
                Some(Value::Str(s)) => s.to_string(),
                _ => "big".to_string(),
            },
            Some(other) => return self.err("ErreurType", format!("{} : ordre d'octets invalide de type « {} »", what, other.type_name())),
        };
        let signed = match kw(kwargs, &["signed", "signe"]) {
            Some(v) => self.truthy(&v),
            None => false,
        };
        let little = match order.to_lowercase().as_str() {
            "little" | "petit" => true,
            "big" | "grand" => false,
            other => return self.err("ErreurValeur", format!("ordre d'octets invalide : « {} »", other)),
        };
        if raw.is_empty() {
            return Ok(0);
        }
        if raw.len() > 8 {
            return self.err("ErreurDebordement", "plus de 8 octets : entier trop grand pour le natif 64 bits");
        }
        let mut tmp = [0u8; 8];
        let (v, neg) = if little {
            tmp[..raw.len()].copy_from_slice(raw);
            let v = u64::from_le_bytes(tmp);
            let neg = signed && (raw[raw.len() - 1] & 0x80 != 0);
            (v, neg)
        } else {
            tmp[8 - raw.len()..].copy_from_slice(raw);
            let v = u64::from_be_bytes(tmp);
            let neg = signed && (raw[0] & 0x80 != 0);
            (v, neg)
        };
        if signed {
            if neg && raw.len() < 8 {
                let sign_ext = !0u64 << (raw.len() * 8);
                Ok((v | sign_ext) as i64)
            } else {
                Ok(v as i64)
            }
        } else {
            if v > i64::MAX as u64 {
                return self.err("ErreurDebordement", "entier non signé trop grand pour le natif 64 bits signé");
            }
            Ok(v as i64)
        }
    }

    // ------------------------------------------------------------------
    // Fonctions intégrées ajoutées
    // ------------------------------------------------------------------

    pub fn call_builtin_ext(&mut self, name: &str, args: Vec<Value>, kwargs: Vec<(String, Value)>) -> Option<Result<Value, Value>> {
        let handled = matches!(
            name,
            "hexadecimal" | "hex" | "binaire" | "bin" | "octal" | "oct" | "appelable" | "callable"
            | "repertoire" | "dir" | "variables_globales" | "globals" | "variables_locales" | "locals"
            | "a_attribut" | "hasattr" | "obtenir_attribut" | "getattr" | "definir_attribut" | "setattr"
            | "supprimer_attribut" | "delattr" | "identifiant" | "id" | "hacher" | "hash"
            | "sous_classe" | "est_sous_classe" | "issubclass" | "est_instance" | "instance_de"
            | "octets" | "bytes" | "tableau_octets" | "bytearray" | "tableau" | "complexe" | "complex"
            | "vue_memoire" | "memoryview" | "objet" | "object" | "propriete" | "property"
            | "methode_statique" | "staticmethod" | "statique" | "methode_classe" | "classmethod" | "classique"
            | "fige" | "ensemble_fige" | "frozenset" | "tranche" | "slice" | "point_arret" | "breakpoint"
            | "en_ascii" | "ascii" | "compiler" | "compile" | "iterer_async" | "aiter" | "prochain_async"
            | "anext" | "suivant_async" | "prochain" | "representation" | "division_modulo"
            | "evaluer" | "executer" | "variables"
        );
        if !handled {
            return None;
        }
        Some((|| -> Result<Value, Value> {
            match name {
                "hexadecimal" | "hex" | "binaire" | "bin" | "octal" | "oct" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", format!("{} attend un entier", name)) };
                    let n = match v {
                        Value::Int(n) => *n,
                        Value::Bool(b) => *b as i64,
                        other => return self.err("ErreurType", format!("{} attend un entier, pas « {} »", name, other.type_name())),
                    };
                    let out = match name {
                        "hexadecimal" | "hex" => if n < 0 { format!("-0x{:x}", n.unsigned_abs()) } else { format!("0x{:x}", n) },
                        "binaire" | "bin" => if n < 0 { format!("-0b{:b}", n.unsigned_abs()) } else { format!("0b{:b}", n) },
                        _ => if n < 0 { format!("-0o{:o}", n.unsigned_abs()) } else { format!("0o{:o}", n) },
                    };
                    Ok(Value::str(out))
                }
                "appelable" | "callable" => Ok(Value::Bool(args.get(0).map(|v| self.callable_value(v)).unwrap_or(false))),
                "repertoire" | "dir" => {
                    let mut names: Vec<String> = Vec::new();
                    match args.get(0) {
                        None => {
                            for k in self.globals.borrow().vars.keys() {
                                names.push(k.to_string());
                            }
                        }
                        Some(obj) => match obj {
                            Value::Instance(inst) => {
                                for k in inst.fields.borrow().keys() {
                                    names.push(k.to_string());
                                }
                                let mut cls = Some(inst.class.clone());
                                while let Some(c) = cls {
                                    for k in c.methods.keys() { names.push(k.to_string()); }
                                    for k in c.attrs.keys() { names.push(k.to_string()); }
                                    cls = c.bases.first().cloned();
                                }
                                for m in self.known_methods_for(obj) { names.push(m.to_string()); }
                            }
                            Value::Class(c) => {
                                for k in c.methods.keys() { names.push(k.to_string()); }
                                for k in c.attrs.keys() { names.push(k.to_string()); }
                                for m in self.known_methods_for(obj) { names.push(m.to_string()); }
                            }
                            Value::UserModule(m) => {
                                for k in m.env.borrow().vars.keys() { names.push(k.to_string()); }
                            }
                            Value::Module(_) => {
                                return Ok(list_val(Vec::new()));
                            }
                            _ => {
                                for m in self.known_methods_for(obj) { names.push(m.to_string()); }
                            }
                        },
                    }
                    names.sort();
                    names.dedup();
                    Ok(list_val(names.into_iter().map(Value::str).collect()))
                }
                "variables_globales" | "globals" | "variables_locales" | "locals" => {
                    let out = dict_rc();
                    let entries: Vec<(Rc<str>, Value)> = self.globals.borrow().vars.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                    for (k, v) in entries {
                        out.borrow_mut().insert(Value::str(k.to_string()), v);
                    }
                    Ok(Value::Dict(out))
                }
                "a_attribut" | "hasattr" => {
                    if args.len() < 2 {
                        return self.err("ErreurType", "a_attribut attend deux arguments");
                    }
                    let obj = args[0].clone();
                    let attr = self.to_display(&args[1], false)?;
                    Ok(Value::Bool(self.has_attr_impl(&obj, &attr)))
                }
                "obtenir_attribut" | "getattr" => {
                    if args.len() < 2 {
                        return self.err("ErreurType", "obtenir_attribut attend au moins deux arguments");
                    }
                    let attr = self.to_display(&args[1], false)?;
                    let exists = self.has_attr_impl(&args[0], &attr) || matches!(&args[0], Value::Module(_) | Value::UserModule(_));
                    let outcome = if exists {
                        self.get_attr(&args[0], &attr)
                    } else {
                        Err(self.make_exc("ErreurAttribut", format!("l'objet de type « {} » n'a pas d'attribut « {} »", args[0].type_name(), attr)))
                    };
                    match outcome {
                        Ok(v) => Ok(v),
                        Err(e) => {
                            if let Some(d) = args.get(2) {
                                Ok(d.clone())
                            } else {
                                Err(e)
                            }
                        }
                    }
                }
                "definir_attribut" | "setattr" => {
                    if args.len() < 3 {
                        return self.err("ErreurType", "definir_attribut attend trois arguments");
                    }
                    let attr = self.to_display(&args[1], false)?;
                    self.set_attr(&args[0], &attr, args[2].clone())?;
                    Ok(Value::None)
                }
                "supprimer_attribut" | "delattr" => {
                    if args.len() < 2 {
                        return self.err("ErreurType", "supprimer_attribut attend deux arguments");
                    }
                    let attr = self.to_display(&args[1], false)?;
                    match &args[0] {
                        Value::Instance(inst) => {
                            let removed = inst.fields.borrow_mut().remove(attr.as_str());
                            if removed.is_some() {
                                Ok(Value::None)
                            } else {
                                self.err("ErreurAttribut", format!("l'attribut « {} » n'existe pas", attr))
                            }
                        }
                        _ => self.err("ErreurAttribut", format!("impossible de supprimer un attribut sur « {} »", args[0].type_name())),
                    }
                }
                "identifiant" | "id" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "identifiant attend un argument") };
                    let id = match v {
                        Value::None => 0i64,
                        Value::Bool(b) => *b as i64,
                        Value::Int(n) => *n,
                        Value::Float(f) => f.to_bits() as i64,
                        Value::Str(s) => Rc::as_ptr(s) as *const u8 as i64,
                        Value::List(x) => Rc::as_ptr(x) as *const u8 as i64,
                        Value::Tuple(x) => Rc::as_ptr(x) as *const u8 as i64,
                        Value::Dict(x) | Value::Set(x) => Rc::as_ptr(x) as *const u8 as i64,
                        Value::Instance(x) => Rc::as_ptr(x) as *const u8 as i64,
                        Value::Class(x) => Rc::as_ptr(x) as *const u8 as i64,
                        Value::Func(x) => Rc::as_ptr(x) as *const u8 as i64,
                        Value::Bytes(x) => Rc::as_ptr(x) as *const u8 as i64,
                        Value::ByteArray(x) => Rc::as_ptr(x) as *const u8 as i64,
                        Value::MemoryView(x) => Rc::as_ptr(x) as *const u8 as i64,
                        Value::TypeName(x) => Rc::as_ptr(x) as *const u8 as i64,
                        _ => 0,
                    };
                    Ok(Value::Int(id))
                }
                "hacher" | "hash" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "hacher attend un argument") };
                    fn fnv(bytes: &[u8]) -> i64 {
                        let mut h: u64 = 0xcbf29ce484222325;
                        for b in bytes {
                            h ^= *b as u64;
                            h = h.wrapping_mul(0x100000001b3);
                        }
                        if h > i64::MAX as u64 { (h >> 1) as i64 } else { h as i64 }
                    }
                    fn hash_val(v: &Value) -> Option<i64> {
                        Some(match v {
                            Value::None => 0,
                            Value::Bool(b) => *b as i64,
                            Value::Int(n) => if *n == -1 { -2 } else { *n },
                            Value::Float(f) => {
                                if f.fract() == 0.0 { hash_val(&Value::Int(*f as i64)).unwrap_or(0) } else { fnv(&f.to_bits().to_ne_bytes()) }
                            }
                            Value::Str(s) => fnv(s.as_bytes()),
                            Value::Bytes(b) => fnv(b),
                            Value::Set(d) if d.borrow().frozen => {
                                let mut h: u64 = 0x9e3779b97f4a7c15 ^ (d.borrow().entries.len() as u64);
                                for (k, _) in d.borrow().entries.iter() {
                                    let x = hash_val(k)? as u64;
                                    h = h.wrapping_add(x.rotate_left(13) ^ x.rotate_right(7));
                                }
                                h as i64
                            }
                            Value::Tuple(t) => {
                                let mut h: u64 = 0x345678;
                                for it in t.iter() {
                                    let x = hash_val(it)? as u64;
                                    h = (h ^ x).wrapping_mul(0x100000001b3);
                                }
                                h as i64
                            }
                            _ => return None,
                        })
                    }
                    match hash_val(v) {
                        Some(h) => Ok(Value::Int(h)),
                        None => self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", v.type_name())),
                    }
                }
                "sous_classe" | "est_sous_classe" | "issubclass" => {
                    if args.len() < 2 {
                        return self.err("ErreurType", "sous_classe attend deux arguments");
                    }
                    Ok(Value::Bool(self.issubclass_check(&args[0], &args[1])?))
                }
                "est_instance" | "instance_de" => {
                    if args.len() < 2 {
                        return self.err("ErreurType", "est_instance attend deux arguments");
                    }
                    Ok(Value::Bool(self.isinstance_check(&args[0], &args[1])?))
                }
                "octets" | "bytes" | "tableau_octets" | "bytearray" | "tableau" => {
                    let is_mut = matches!(name, "tableau_octets" | "bytearray" | "tableau");
                    let out: Vec<u8> = match args.get(0) {
                        None => Vec::new(),
                        Some(Value::Bytes(b)) => b.as_ref().clone(),
                        Some(Value::ByteArray(b)) => b.borrow().clone(),
                        Some(Value::MemoryView(mv)) => self.memoryview_raw(mv)?,
                        Some(Value::Str(s)) => {
                            let enc = match args.get(1) {
                                Some(Value::Str(e)) => e.to_lowercase().replace('_', "-"),
                                _ => "utf-8".to_string(),
                            };
                            if enc == "utf-8" || enc == "utf8" {
                                s.as_bytes().to_vec()
                            } else if enc == "ascii" {
                                if !s.is_ascii() {
                                    return self.err("ErreurValeur", "la chaîne contient des caractères non ASCII");
                                }
                                s.as_bytes().to_vec()
                            } else if enc == "latin-1" || enc == "latin1" || enc == "iso-8859-1" {
                                let mut v = Vec::new();
                                for c in s.chars() {
                                    if (c as u32) > 255 {
                                        return self.err("ErreurValeur", "caractère hors de latin-1");
                                    }
                                    v.push(c as u8);
                                }
                                v
                            } else {
                                return self.err("ErreurValeur", format!("encodage « {} » non pris en charge", enc));
                            }
                        }
                        Some(Value::Int(n)) => {
                            if *n < 0 {
                                return self.err("ErreurValeur", "longueur négative");
                            }
                            vec![0u8; *n as usize]
                        }
                        Some(Value::Bool(b)) => vec![0u8; *b as usize],
                        Some(other) => {
                            let items = self.collect(other)?;
                            let mut v = Vec::with_capacity(items.len());
                            for it in items {
                                let n = match it {
                                    Value::Int(x) => x,
                                    Value::Bool(x) => x as i64,
                                    o => return self.err("ErreurType", format!("un entier 0..255 est attendu, pas « {} »", o.type_name())),
                                };
                                if !(0..=255).contains(&n) {
                                    return self.err("ErreurValeur", "un octet doit être compris entre 0 et 255");
                                }
                                v.push(n as u8);
                            }
                            v
                        }
                    };
                    Ok(if is_mut {
                        Value::ByteArray(Rc::new(RefCell::new(out)))
                    } else {
                        Value::Bytes(Rc::new(out))
                    })
                }
                "complexe" | "complex" => {
                    match args.len() {
                        0 => Ok(Value::Complex(Box::new(ComplexV { re: 0.0, im: 0.0 }))),
                        1 => match &args[0] {
                            Value::Str(s) => Ok(Value::Complex(Box::new(self.complex_parse(s)?))),
                            other => {
                                let c = self.number_as_complex(other)?;
                                Ok(Value::Complex(Box::new(c)))
                            }
                        },
                        2 => {
                            if matches!(args[0], Value::Complex(_)) || matches!(args[1], Value::Complex(_)) {
                                return self.err("ErreurType", "complexe : le second argument doit être un nombre réel");
                            }
                            let a = self.number_as_complex(&args[0])?;
                            let b = self.number_as_complex(&args[1])?;
                            Ok(Value::Complex(Box::new(ComplexV { re: a.re, im: b.re })))
                        }
                        _ => self.err("ErreurType", "complexe accepte au plus deux arguments"),
                    }
                }
                "vue_memoire" | "memoryview" => {
                    let Some(arg) = args.get(0) else { return self.err("ErreurType", "vue_memoire attend un objet") };
                    match arg {
                        Value::Bytes(b) => Ok(Value::MemoryView(Rc::new(RefCell::new(MemoryViewData {
                            source: MemorySource::Bytes(b.clone()),
                            start: 0,
                            len: b.len(),
                            readonly: true,
                            format: 'B',
                            released: false,
                        })))),
                        Value::ByteArray(b) => Ok(Value::MemoryView(Rc::new(RefCell::new(MemoryViewData {
                            source: MemorySource::ByteArray(b.clone()),
                            start: 0,
                            len: b.borrow().len(),
                            readonly: false,
                            format: 'B',
                            released: false,
                        })))),
                        Value::MemoryView(mv) => Ok(Value::MemoryView(mv.clone())),
                        other => self.err("ErreurType", format!("vue_memoire attend des octets ou un tableau d'octets, pas « {} »", other.type_name())),
                    }
                }
                "objet" | "object" => {
                    if !args.is_empty() {
                        return self.err("ErreurType", "objet n'accepte aucun argument");
                    }
                    let cls = Rc::new(Class {
                        name: Rc::from("objet"),
                        bases: Vec::new(),
                        methods: Default::default(),
                        attrs: Default::default(),
                        is_error: false,
                    });
                    Ok(Value::Instance(Rc::new(Instance { class: cls, fields: RefCell::new(Default::default()) })))
                }
                "propriete" | "property" => {
                    let fget = args.get(0).cloned().or_else(|| kw(&kwargs, &["fget"]));
                    let fset = args.get(1).cloned().or_else(|| kw(&kwargs, &["fset"]));
                    let fdel = args.get(2).cloned().or_else(|| kw(&kwargs, &["fdel"]));
                    Ok(Value::Property(Rc::new(PropertyV {
                        fget: fget.filter(|v| !matches!(v, Value::None)),
                        fset: fset.filter(|v| !matches!(v, Value::None)),
                        fdel: fdel.filter(|v| !matches!(v, Value::None)),
                    })))
                }
                "methode_statique" | "staticmethod" | "statique" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "methode_statique attend un argument") };
                    Ok(Value::StaticMethod(Rc::new(v.clone())))
                }
                "methode_classe" | "classmethod" | "classique" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "methode_classe attend un argument") };
                    Ok(Value::ClassMethod(Rc::new(v.clone())))
                }
                "fige" | "ensemble_fige" | "frozenset" => {
                    let out = dict_rc_frozen();
                    if let Some(arg) = args.get(0) {
                        let items = match arg {
                            Value::Set(o) | Value::Dict(o) => o.borrow().entries.iter().map(|(k, _)| k.clone()).collect(),
                            other => self.collect(other)?,
                        };
                        for it in items {
                            if !out.borrow_mut().get_or_insert_empty(it.clone()) {
                                return self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", it.type_name()));
                            }
                        }
                    }
                    Ok(Value::Set(out))
                }
                "tranche" | "slice" => {
                    let to_opt = |v: Option<&Value>| -> Result<Option<i64>, Value> {
                        match v {
                            None | Some(Value::None) => Ok(None),
                            Some(Value::Int(n)) => Ok(Some(*n)),
                            Some(Value::Bool(b)) => Ok(Some(*b as i64)),
                            Some(other) => Err(self.make_exc("ErreurType", format!("tranche attend des entiers, pas « {} »", other.type_name()))),
                        }
                    };
                    let (start, stop, step) = match args.len() {
                        0 => return self.err("ErreurType", "tranche attend au moins un argument"),
                        1 => (None, to_opt(args.get(0))?, None),
                        2 => (to_opt(args.get(0))?, to_opt(args.get(1))?, None),
                        _ => (to_opt(args.get(0))?, to_opt(args.get(1))?, to_opt(args.get(2))?),
                    };
                    if step == Some(0) {
                        return self.err("ErreurValeur", "le pas d'une tranche ne peut pas être nul");
                    }
                    Ok(Value::Slice(Rc::new(SliceV { start, stop, step })))
                }
                "point_arret" | "breakpoint" => Ok(Value::None),
                "en_ascii" | "ascii" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "en_ascii attend un argument") };
                    let s = self.to_display(v, true)?;
                    let mut out = String::new();
                    for c in s.chars() {
                        if c.is_ascii() {
                            out.push(c);
                        } else {
                            let code = c as u32;
                            if code <= 0xff {
                                out.push_str(&format!("\\x{:02x}", code));
                            } else if code <= 0xffff {
                                out.push_str(&format!("\\u{:04x}", code));
                            } else {
                                out.push_str(&format!("\\U{:08x}", code));
                            }
                        }
                    }
                    Ok(Value::str(out))
                }
                "compiler" | "compile" => {
                    let Some(src_v) = args.get(0) else { return self.err("ErreurType", "compiler attend une chaîne") };
                    let src = self.to_display(src_v, false)?;
                    let mode = match args.get(2) {
                        Some(Value::Str(s)) => s.to_string(),
                        _ => "exec".to_string(),
                    };
                    match mode.as_str() {
                        "eval" | "expression" => {
                            crate::parser::parse_expression_source(&src).map_err(|e| {
                                self.make_exc("ErreurSyntaxe", crate::diagnostic::formater_source(&src, "<compilation>", &e))
                            })?;
                        }
                        _ => {
                            crate::parser::parse_source(&src).map_err(|e| {
                                self.make_exc("ErreurSyntaxe", crate::diagnostic::formater_source(&src, "<compilation>", &e))
                            })?;
                        }
                    }
                    Ok(Value::str(src))
                }
                "iterer_async" | "aiter" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "iterer_async attend un argument") };
                    let it = self.as_iterator(v)?;
                    Ok(Value::Iter(it))
                }
                "prochain_async" | "anext" | "suivant_async" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "prochain_async attend un itérateur") };
                    let it = self.as_iterator(v)?;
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
                "prochain" => self.call_builtin("suivant", args, kwargs),
                "evaluer" => self.call_builtin("eval", args, kwargs),
                "executer" => self.call_builtin("exec", args, kwargs),
                "variables" => {
                    if let Some(Value::Instance(inst)) = args.get(0) {
                        let out = dict_rc();
                        for (k, v) in inst.fields.borrow().iter() {
                            out.borrow_mut().insert(Value::str(k.to_string()), v.clone());
                        }
                        Ok(Value::Dict(out))
                    } else {
                        let out = dict_rc();
                        let entries: Vec<(Rc<str>, Value)> = self.globals.borrow().vars.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                        for (k, v) in entries {
                            out.borrow_mut().insert(Value::str(k.to_string()), v);
                        }
                        Ok(Value::Dict(out))
                    }
                }
                "representation" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "representation attend un argument") };
                    Ok(Value::str(self.to_display(v, true)?))
                }
                "division_modulo" => {
                    if args.len() < 2 {
                        return self.err("ErreurType", "division_modulo attend deux nombres");
                    }
                    let both_int = matches!((&args[0], &args[1]), (Value::Int(_) | Value::Bool(_), Value::Int(_) | Value::Bool(_)));
                    if both_int {
                        let a = self.as_int_val(&args[0], "division_modulo")?;
                        let b = self.as_int_val(&args[1], "division_modulo")?;
                        if b == 0 {
                            return self.err("ErreurDivisionZero", "division par zéro");
                        }
                        let mut q = a / b;
                        let mut r = a % b;
                        if r != 0 && (r < 0) != (b < 0) {
                            q -= 1;
                            r += b;
                        }
                        Ok(tuple_val(vec![Value::Int(q), Value::Int(r)]))
                    } else {
                        let a = self.num_f64(&args[0], "division_modulo")?;
                        let b = self.num_f64(&args[1], "division_modulo")?;
                        if b == 0.0 {
                            return self.err("ErreurDivisionZero", "division par zéro");
                        }
                        let q = (a / b).floor();
                        let r = a - q * b;
                        Ok(tuple_val(vec![Value::Float(q), Value::Float(r)]))
                    }
                }
                _ => unreachable!(),
            }
        })())
    }

    // ------------------------------------------------------------------
    // Méthodes ajoutées
    // ------------------------------------------------------------------

    pub(crate) fn call_method_ext(&mut self, recv: &Value, name: &str, args: &[Value], kwargs: &[(String, Value)]) -> Option<Result<Value, Value>> {
        if let Some(r) = self.call_bytes_method(recv, name, args, kwargs) {
            return Some(r);
        }
        if let Value::Str(s) = recv {
            if let Some(r) = self.call_str_ext(s, name, args, kwargs) {
                return Some(r);
            }
        }
        if matches!(recv, Value::Set(_) | Value::Dict(_)) {
            if let Some(r) = self.call_collection_ext(recv, name, args, kwargs) {
                return Some(r);
            }
        }
        if let Value::Tuple(t) = recv {
            let handled = matches!(name, "count" | "compter" | "index" | "indice");
            if handled {
                return Some((|| -> Result<Value, Value> {
                    let Some(target) = args.get(0) else { return self.err("ErreurType", format!("{} attend une valeur", name)) };
                    let is_count = name == "count" || name == "compter";
                    let items = t.as_ref().clone();
                    let (start, end) = match args.len() {
                        0 | 1 => (0usize, items.len()),
                        _ => {
                            let s = self.as_int_val(&args[1], name)?;
                            let e = match args.get(2) {
                                Some(v) => self.as_int_val(v, name)?,
                                None => items.len() as i64,
                            };
                            let n = items.len() as i64;
                            let s = if s < 0 { (s + n).max(0) } else { s.min(n) };
                            let e = if e < 0 { (e + n).max(0) } else { e.min(n) };
                            (s as usize, e.max(s) as usize)
                        }
                    };
                    if is_count {
                        let mut c = 0i64;
                        for it in &items[start..end] {
                            if self.values_equal(it, target)? { c += 1; }
                        }
                        Ok(Value::Int(c))
                    } else {
                        for (i, it) in items[start..end].iter().enumerate() {
                            if self.values_equal(it, target)? {
                                return Ok(Value::Int((start + i) as i64));
                            }
                        }
                        self.err("ErreurValeur", "valeur introuvable dans le tuple")
                    }
                })());
            }
        }
        match recv {
            Value::Range(r) => {
                let handled = matches!(name, "count" | "compter" | "index" | "indice");
                if handled {
                    return Some((|| -> Result<Value, Value> {
                        let Some(target) = args.get(0) else { return self.err("ErreurType", format!("{} attend un entier", name)) };
                        let Some(n) = Interpreter::int_of(target) else {
                            if name == "count" || name == "compter" { return Ok(Value::Int(0)); }
                            return self.err("ErreurValeur", "entier introuvable dans l'intervalle");
                        };
                        let len = crate::interp::range_len(r.start, r.stop, r.step);
                        let in_range = if r.step > 0 {
                            n >= r.start && n < r.stop && (n - r.start) % r.step == 0
                        } else {
                            n <= r.start && n > r.stop && (r.start - n) % (-r.step) == 0
                        };
                        if name == "count" || name == "compter" {
                            return Ok(Value::Int(if in_range { 1 } else { 0 }));
                        }
                        if !in_range || len == 0 {
                            return self.err("ErreurValeur", format!("{} n'est pas dans l'intervalle", n));
                        }
                        let idx = if r.step > 0 { (n - r.start) / r.step } else { (r.start - n) / (-r.step) };
                        Ok(Value::Int(idx))
                    })());
                }
            }
            Value::Slice(sl) => {
                if name == "indices" {
                    return Some((|| -> Result<Value, Value> {
                        let Some(v) = args.get(0) else { return self.err("ErreurType", "indices attend une longueur") };
                        let len = self.as_int_val(v, "indices")?;
                        if len < 0 {
                            return self.err("ErreurValeur", "la longueur ne peut pas être négative");
                        }
                        let step = sl.step.unwrap_or(1);
                        if step == 0 {
                            return self.err("ErreurValeur", "le pas d'une tranche ne peut pas être nul");
                        }
                        let (start, stop) = if step > 0 {
                            let s = match sl.start {
                                Some(x) => { let x = if x < 0 { x + len } else { x }; x.clamp(0, len) }
                                None => 0,
                            };
                            let e = match sl.stop {
                                Some(x) => { let x = if x < 0 { x + len } else { x }; x.clamp(0, len) }
                                None => len,
                            };
                            (s, e)
                        } else {
                            let s = match sl.start {
                                Some(x) => { let x = if x < 0 { x + len } else { x }; x.clamp(-1, len - 1) }
                                None => len - 1,
                            };
                            let e = match sl.stop {
                                Some(x) => { let x = if x < 0 { x + len } else { x }; x.clamp(-1, len - 1) }
                                None => -1,
                            };
                            (s, e)
                        };
                        Ok(tuple_val(vec![Value::Int(start), Value::Int(stop), Value::Int(step)]))
                    })());
                }
            }
            Value::Int(_) | Value::Float(_) | Value::Bool(_) => {
                let handled = matches!(
                    name,
                    "rapport_entier" | "as_integer_ratio" | "compter_bits" | "bit_count" | "longueur_bits"
                    | "bit_length" | "conjugue" | "conjugate" | "est_entier" | "is_integer"
                    | "vers_octets" | "to_bytes" | "depuis_octets" | "from_bytes" | "depuis_nombre"
                    | "from_number" | "depuis_hexadecimal" | "fromhex" | "hexadecimal" | "hex"
                );
                if recv.is_float_like() && name == "depuis_octets" {
                    return Some(self.err("ErreurType", "from_bytes n'existe pas pour les décimaux"));
                }
                if handled {
                    return Some(self.numeric_method(recv, name, args, kwargs));
                }
            }
            Value::Complex(c) => {
                if name == "conjugue" || name == "conjugate" {
                    return Some(Ok(Value::Complex(Box::new(ComplexV { re: c.re, im: -c.im }))));
                }
                if name == "depuis_nombre" || name == "from_number" {
                    return Some((|| {
                        let Some(v) = args.get(0) else { return self.err("ErreurType", "depuis_nombre attend un nombre") };
                        Ok(Value::Complex(Box::new(self.number_as_complex(v)?)))
                    })());
                }
            }
            Value::Property(p) => {
                let handled = matches!(name, "getter" | "accesseur" | "setter" | "modificateur" | "deleter" | "suppresseur");
                if handled {
                    return Some((|| -> Result<Value, Value> {
                        let Some(f) = args.get(0) else { return self.err("ErreurType", format!("{} attend une fonction", name)) };
                        let fv = if matches!(f, Value::None) { None } else { Some(f.clone()) };
                        let mut np = p.as_ref().clone();
                        match name {
                            "getter" | "accesseur" => np.fget = fv,
                            "setter" | "modificateur" => np.fset = fv,
                            _ => np.fdel = fv,
                        }
                        Ok(Value::Property(Rc::new(np)))
                    })());
                }
            }
            Value::TypeName(_) | Value::Class(_) => {
                if name == "mro" || name == "ordre_resolution" {
                    return Some(self.type_mro(recv, args));
                }
            }
            Value::Builtin(b) => {
                return self.builtin_classmethod(b, name, args, kwargs);
            }
            _ => {}
        }
        None
    }

    pub(crate) fn builtin_classmethod(&mut self, b: &str, name: &str, args: &[Value], kwargs: &[(String, Value)]) -> Option<Result<Value, Value>> {
        let bname = b;
        let handled = match bname {
            "str" | "chaine" => matches!(name, "maketrans" | "creer_table"),
            "bytes" | "octets" => matches!(name, "fromhex" | "depuis_hexadecimal" | "maketrans" | "creer_table"),
            "bytearray" | "tableau_octets" | "tableau" => matches!(name, "fromhex" | "depuis_hexadecimal" | "maketrans" | "creer_table"),
            "dict" | "dictionnaire" => matches!(name, "fromkeys" | "depuis_cles"),
            "int" | "entier" | "bool" | "booleen" => matches!(name, "from_bytes" | "depuis_octets"),
            "float" | "decimal" => matches!(name, "fromhex" | "depuis_hexadecimal" | "from_number" | "depuis_nombre"),
            "complex" | "complexe" => matches!(name, "from_number" | "depuis_nombre"),
            "type" => matches!(name, "mro" | "ordre_resolution"),
            _ => false,
        };
        if !handled {
            return None;
        }
        Some((|| -> Result<Value, Value> {
            match bname {
                "str" | "chaine" => self.str_maketrans_public(args),
                "bytes" | "octets" | "bytearray" | "tableau_octets" | "tableau" => {
                    let mut raw = Vec::new();
                    let is_mut = matches!(bname, "bytearray" | "tableau_octets" | "tableau");
                    let method = if name == "fromhex" || name == "depuis_hexadecimal" { "fromhex" } else { "maketrans" };
                    let res = self.bytes_method(&mut raw, is_mut, method, args, kwargs)?;
                    Ok(res)
                }
                "dict" | "dictionnaire" => {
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
                "int" | "entier" | "bool" | "booleen" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "depuis_octets attend un objet d'octets") };
                    let raw = match v {
                        Value::Bytes(x) => x.as_ref().clone(),
                        Value::ByteArray(x) => x.borrow().clone(),
                        Value::MemoryView(mv) => self.memoryview_raw(mv)?,
                        other => return self.err("ErreurType", format!("depuis_octets attend des octets, pas « {} »", other.type_name())),
                    };
                    let n = self.bytes_to_int(&raw, args, kwargs, "depuis_octets")?;
                    if bname == "bool" || bname == "booleen" {
                        Ok(Value::Bool(n != 0))
                    } else {
                        Ok(Value::Int(n))
                    }
                }
                "float" | "decimal" => match name {
                    "fromhex" | "depuis_hexadecimal" => {
                        let Some(Value::Str(s)) = args.get(0) else { return self.err("ErreurType", "depuis_hexadecimal attend une chaîne") };
                        Ok(Value::Float(self.float_from_hex(s)?))
                    }
                    _ => {
                        let Some(v) = args.get(0) else { return self.err("ErreurType", "depuis_nombre attend un nombre") };
                        match v {
                            Value::Int(n) => Ok(Value::Float(*n as f64)),
                            Value::Float(f) => Ok(Value::Float(*f)),
                            Value::Bool(b) => Ok(Value::Float((*b as i64) as f64)),
                            other => self.err("ErreurType", format!("depuis_nombre attend un nombre, pas « {} »", other.type_name())),
                        }
                    }
                },
                "complex" | "complexe" => {
                    let Some(v) = args.get(0) else { return self.err("ErreurType", "depuis_nombre attend un nombre") };
                    let c = self.number_as_complex(v)?;
                    Ok(Value::Complex(Box::new(c)))
                }
                "type" => {
                    let target = args.get(0).cloned().unwrap_or_else(|| Value::TypeName(Rc::new("type".into())));
                    self.type_mro(&target, &[])
                }
                _ => unreachable!(),
            }
        })())
    }

    fn type_mro(&mut self, target: &Value, args: &[Value]) -> Result<Value, Value> {
        let t = match args.get(0) {
            Some(v) => v.clone(),
            None => target.clone(),
        };
        let mut out: Vec<Value> = Vec::new();
        fn push_class(c: &Rc<Class>, out: &mut Vec<Value>) {
            out.push(Value::Class(c.clone()));
            for b in &c.bases {
                push_class(b, out);
            }
        }
        match t {
            Value::Class(c) => push_class(&c, &mut out),
            Value::Instance(i) => push_class(&i.class, &mut out),
            Value::TypeName(tn) => out.push(Value::TypeName(tn)),
            Value::Builtin(b) => {
                let chain: Vec<&str> = match &**b {
                    "bool" | "booleen" => vec!["booléen", "entier", "objet"],
                    "int" | "entier" => vec!["entier", "objet"],
                    "float" | "decimal" => vec!["décimal", "objet"],
                    "complex" | "complexe" => vec!["complexe", "objet"],
                    "str" | "chaine" => vec!["chaîne", "objet"],
                    "bytes" | "octets" => vec!["octets", "objet"],
                    "bytearray" | "tableau_octets" | "tableau" => vec!["tableau_octets", "objet"],
                    "list" | "liste" => vec!["liste", "objet"],
                    "tuple" => vec!["tuple", "objet"],
                    "dict" | "dictionnaire" => vec!["dictionnaire", "objet"],
                    "set" | "ensemble" => vec!["ensemble", "objet"],
                    "frozenset" | "fige" | "ensemble_fige" => vec!["ensemble", "objet"],
                    other => vec![other, "objet"],
                };
                for n in chain {
                    out.push(Value::TypeName(Rc::new(n.into())));
                }
            }
            other => return self.err("ErreurType", format!("ordre_resolution attend un type, pas « {} »", other.type_name())),
        }
        Ok(list_val(out))
    }

    fn numeric_method(&mut self, recv: &Value, name: &str, args: &[Value], kwargs: &[(String, Value)]) -> Result<Value, Value> {
        let is_float = matches!(recv, Value::Float(_));
        let as_f = |v: &Value| -> f64 {
            match v {
                Value::Int(n) => *n as f64,
                Value::Float(f) => *f,
                Value::Bool(b) => (*b as i64) as f64,
                _ => 0.0,
            }
        };
        let as_i = |v: &Value| -> i64 {
            match v {
                Value::Int(n) => *n,
                Value::Bool(b) => *b as i64,
                Value::Float(f) => *f as i64,
                _ => 0,
            }
        };
        match name {
            "rapport_entier" | "as_integer_ratio" => {
                let (n, d) = if is_float {
                    self.float_as_integer_ratio(as_f(recv))?
                } else {
                    (as_i(recv), 1)
                };
                Ok(tuple_val(vec![Value::Int(n), Value::Int(d)]))
            }
            "compter_bits" | "bit_count" => {
                if is_float {
                    return self.err("ErreurType", "bit_count n'existe pas pour les décimaux");
                }
                let n = as_i(recv);
                Ok(Value::Int(n.unsigned_abs().count_ones() as i64))
            }
            "longueur_bits" | "bit_length" => {
                if is_float {
                    return self.err("ErreurType", "bit_length n'existe pas pour les décimaux");
                }
                let n = as_i(recv);
                let bits = 64 - n.unsigned_abs().leading_zeros() as i64;
                Ok(Value::Int(bits))
            }
            "conjugue" | "conjugate" => {
                if is_float {
                    Ok(recv.clone())
                } else {
                    Ok(Value::Int(as_i(recv)))
                }
            }
            "est_entier" | "is_integer" => {
                if is_float {
                    let f = as_f(recv);
                    Ok(Value::Bool(f.is_finite() && f.fract() == 0.0))
                } else {
                    Ok(Value::Bool(true))
                }
            }
            "vers_octets" | "to_bytes" => {
                if is_float {
                    return self.err("ErreurType", "to_bytes n'existe pas pour les décimaux");
                }
                let raw = self.int_to_bytes(as_i(recv), args, kwargs, "vers_octets")?;
                Ok(Value::Bytes(Rc::new(raw)))
            }
            "depuis_octets" | "from_bytes" => {
                if is_float {
                    return self.err("ErreurType", "from_bytes n'existe pas pour les décimaux");
                }
                let Some(v) = args.get(0) else { return self.err("ErreurType", "depuis_octets attend un objet d'octets") };
                let raw = match v {
                    Value::Bytes(x) => x.as_ref().clone(),
                    Value::ByteArray(x) => x.borrow().clone(),
                    Value::MemoryView(mv) => self.memoryview_raw(mv)?,
                    other => return self.err("ErreurType", format!("depuis_octets attend des octets, pas « {} »", other.type_name())),
                };
                let n = self.bytes_to_int(&raw, args, kwargs, "depuis_octets")?;
                if matches!(recv, Value::Bool(_)) {
                    Ok(Value::Bool(n != 0))
                } else {
                    Ok(Value::Int(n))
                }
            }
            "depuis_nombre" | "from_number" => {
                let Some(v) = args.get(0) else { return self.err("ErreurType", "depuis_nombre attend un nombre") };
                match v {
                    Value::Int(n) => Ok(Value::Float(*n as f64)),
                    Value::Float(f) => Ok(Value::Float(*f)),
                    Value::Bool(b) => Ok(Value::Float((*b as i64) as f64)),
                    other => self.err("ErreurType", format!("depuis_nombre attend un nombre, pas « {} »", other.type_name())),
                }
            }
            "depuis_hexadecimal" | "fromhex" => {
                let Some(Value::Str(s)) = args.get(0) else { return self.err("ErreurType", "depuis_hexadecimal attend une chaîne") };
                Ok(Value::Float(self.float_from_hex(s)?))
            }
            "hexadecimal" | "hex" => {
                let f = self.num_f64(recv, "hexadecimal")?;
                Ok(Value::str(Self::float_to_hex(f)))
            }
            other => self.err("ErreurAttribut", format!("pas de méthode « {} »", other)),
        }
    }
}

trait FloatLike {
    fn is_float_like(&self) -> bool;
}
impl FloatLike for Value {
    fn is_float_like(&self) -> bool {
        matches!(self, Value::Float(_))
    }
}
