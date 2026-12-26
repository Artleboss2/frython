//! Représentation des valeurs Frython : nombres, chaînes, listes, dictionnaires,
//! fonctions, classes, exceptions, itérateurs, fichiers.

use crate::ast::{Expr, Param, Stmt};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;

/// Hachage FNV-1a rapide (sans dépendance externe).
#[derive(Default)]
pub struct FxHasher {
    hash: u64,
}

impl Hasher for FxHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        if self.hash == 0 {
            self.hash = 0xcbf29ce484222325;
        }
        for b in bytes {
            self.hash ^= *b as u64;
            self.hash = self.hash.wrapping_mul(0x100000001b3);
        }
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.hash
    }
}

pub type FxBuild = BuildHasherDefault<FxHasher>;
pub type FxMap<K, V> = HashMap<K, V, FxBuild>;

pub type EnvRef = Rc<RefCell<Env>>;

pub struct Env {
    pub vars: FxMap<Rc<str>, Value>,
    pub parent: Option<EnvRef>,
    pub globals: Vec<String>,
    pub nonlocals: Vec<String>,
}

pub trait EnvExt {
    fn get(&self, name: &str) -> Option<Value>;
}

impl EnvExt for EnvRef {
    fn get(&self, name: &str) -> Option<Value> {
        let mut cur = Some(self.clone());
        while let Some(e) = cur {
            let b = e.borrow();
            if let Some(v) = b.vars.get(name) {
                return Some(v.clone());
            }
            cur = b.parent.clone();
        }
        None
    }
}

impl Env {
    pub fn new(parent: Option<EnvRef>) -> EnvRef {
        Rc::new(RefCell::new(Env {
            vars: FxMap::default(),
            parent,
            globals: Vec::new(),
            nonlocals: Vec::new(),
        }))
    }

    #[inline]
    pub fn set(&mut self, name: &str, v: Value) {
        if let Some(slot) = self.vars.get_mut(name) {
            *slot = v;
        } else {
            self.vars.insert(Rc::from(name), v);
        }
    }

    /// Affecte une variable en respectant les déclarations global / nonlocal.
    pub fn assign(env: &EnvRef, name: &str, v: Value) {
        let (is_global, is_nonlocal) = {
            let b = env.borrow();
            (
                b.globals.iter().any(|n| n == name),
                b.nonlocals.iter().any(|n| n == name),
            )
        };
        if is_global {
            let mut cur = env.clone();
            loop {
                let parent = cur.borrow().parent.clone();
                match parent {
                    Some(p) => cur = p,
                    None => break,
                }
            }
            cur.borrow_mut().set(name, v);
            return;
        }
        if is_nonlocal {
            let mut cur = env.borrow().parent.clone();
            while let Some(e) = cur {
                let has = e.borrow().vars.contains_key(name);
                if has {
                    e.borrow_mut().set(name, v);
                    return;
                }
                let p = e.borrow().parent.clone();
                cur = p;
            }
        }
        env.borrow_mut().set(name, v);
    }

    pub fn remove(env: &EnvRef, name: &str) -> bool {
        let mut cur = Some(env.clone());
        while let Some(e) = cur {
            let mut b = e.borrow_mut();
            if b.vars.remove(name).is_some() {
                return true;
            }
            let p = b.parent.clone();
            drop(b);
            cur = p;
        }
        false
    }
}

/// Texte partagé compact : un pointeur mince vers des octets immuables.
pub type StrRc = Rc<Box<str>>;

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Key {
    None,
    Int(i64),
    Float(u64),
    Str(StrRc),
    Tuple(Vec<Key>),
    FrozenSet(Vec<Key>),
}

/// Convertit une valeur en clé de dictionnaire / d'ensemble.
pub fn key_of(v: &Value) -> Option<Key> {
    Some(match v {
        Value::None => Key::None,
        Value::Bool(b) => Key::Int(*b as i64),
        Value::Int(n) => Key::Int(*n),
        Value::Float(f) => {
            if f.is_finite() && f.fract() == 0.0 && *f >= -9.2e18 && *f <= 9.2e18 {
                Key::Int(*f as i64)
            } else {
                Key::Float(f.to_bits())
            }
        }
        Value::Str(s) => Key::Str(s.clone()),
        Value::Tuple(items) => {
            let mut ks = Vec::with_capacity(items.len());
            for it in items.iter() {
                ks.push(key_of(it)?);
            }
            Key::Tuple(ks)
        }
        Value::Set(d) if d.borrow().frozen => {
            let mut ks: Vec<Key> = Vec::with_capacity(d.borrow().entries.len());
            for (k, _) in d.borrow().entries.iter() {
                ks.push(key_of(k)?);
            }
            ks.sort();
            Key::FrozenSet(ks)
        }
        _ => return None,
    })
}

pub struct DictData {
    pub entries: Vec<(Value, Value)>,
    pub index: FxMap<Key, usize>,
    pub frozen: bool,
}

impl DictData {
    pub fn new() -> Self {
        DictData { entries: Vec::new(), index: FxMap::default(), frozen: false }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, k: &Key) -> Option<&Value> {
        self.index.get(k).map(|i| &self.entries[*i].1)
    }

    pub fn contains(&self, k: &Key) -> bool {
        self.index.contains_key(k)
    }

    /// Insère ou met à jour. Retourne faux si la clé n'est pas hachable.
    pub fn insert(&mut self, key: Value, value: Value) -> bool {
        let Some(k) = key_of(&key) else { return false };
        if let Some(&i) = self.index.get(&k) {
            self.entries[i].1 = value;
        } else {
            let i = self.entries.len();
            self.index.insert(k, i);
            self.entries.push((key, value));
        }
        true
    }

    pub fn get_or_insert_empty(&mut self, key: Value) -> bool {
        let Some(k) = key_of(&key) else { return false };
        if !self.index.contains_key(&k) {
            let i = self.entries.len();
            self.index.insert(k, i);
            self.entries.push((key, Value::None));
        }
        true
    }

    pub fn remove(&mut self, k: &Key) -> Option<Value> {
        let i = self.index.remove(k)?;
        let (_, v) = self.entries.remove(i);
        // Reconstruit l'index des positions suivantes.
        self.index.clear();
        for (j, (kk, _)) in self.entries.iter().enumerate() {
            if let Some(key) = key_of(kk) {
                self.index.insert(key, j);
            }
        }
        Some(v)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
    }
}

pub struct BoundFn {
    pub recv: Value,
    pub func: Rc<Function>,
}

pub struct MethodFn {
    pub recv: Value,
    pub name: Rc<str>,
}

#[derive(Clone, Copy)]
pub struct RangeV {
    pub start: i64,
    pub stop: i64,
    pub step: i64,
}

#[derive(Clone, Copy)]
pub struct SliceV {
    pub start: Option<i64>,
    pub stop: Option<i64>,
    pub step: Option<i64>,
}

/// Liste compacte de booléens : un octet par élément.
pub struct BoolVec {
    pub bytes: Vec<u8>,
}

impl BoolVec {
    #[inline]
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    #[inline]
    pub fn get(&self, i: usize) -> bool {
        self.bytes[i] != 0
    }

    #[inline]
    pub fn set(&mut self, i: usize, value: bool) {
        self.bytes[i] = value as u8;
    }

    pub fn push(&mut self, value: bool) {
        self.bytes.push(value as u8);
    }

    pub fn to_values(&self) -> Vec<Value> {
        self.bytes.iter().map(|b| Value::Bool(*b != 0)).collect()
    }

    pub fn clear(&mut self) {
        self.bytes.clear();
    }

    pub fn reverse(&mut self) {
        self.bytes.reverse();
    }
}

/// Contenu d'une liste : valeurs générales, booléens compacts ou entiers compacts.
pub enum ListData {
    Values(Vec<Value>),
    Bools(BoolVec),
    Ints(Vec<i64>),
}

/// Seuil unique de compactage des listes d'entiers en `Vec<i64>`.
pub const SEUIL_COMPACTAGE: usize = 64;

impl ListData {
    /// Seul point de décision du stockage d'une liste : booléens seuls → `BoolVec`,
    /// entiers seuls à partir de `SEUIL_COMPACTAGE` → `Vec<i64>`, sinon `Vec<Value>`.
    pub fn compact(items: Vec<Value>) -> ListData {
        if !items.is_empty() {
            if items.iter().all(|v| matches!(v, Value::Bool(_))) {
                let bytes = items.iter().map(|v| matches!(v, Value::Bool(true)) as u8).collect();
                return ListData::Bools(BoolVec { bytes });
            }
            if items.len() >= SEUIL_COMPACTAGE && items.iter().all(|v| matches!(v, Value::Int(_))) {
                let nums = items
                    .iter()
                    .map(|v| match v {
                        Value::Int(n) => *n,
                        _ => 0,
                    })
                    .collect();
                return ListData::Ints(nums);
            }
        }
        ListData::Values(items)
    }

    pub fn clone_data(&self) -> ListData {
        match self {
            ListData::Values(v) => ListData::Values(v.clone()),
            ListData::Bools(b) => ListData::Bools(BoolVec { bytes: b.bytes.clone() }),
            ListData::Ints(v) => ListData::Ints(v.clone()),
        }
    }

    pub fn len(&self) -> usize {
        match self {
            ListData::Values(v) => v.len(),
            ListData::Bools(b) => b.len(),
            ListData::Ints(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn values_from_ints(v: &[i64]) -> Vec<Value> {
        v.iter().map(|n| Value::Int(*n)).collect()
    }

    /// Consomme la liste pour obtenir ses valeurs sous forme générale.
    fn into_values(self) -> Vec<Value> {
        match self {
            ListData::Values(v) => v,
            ListData::Bools(b) => b.to_values(),
            ListData::Ints(v) => Self::values_from_ints(&v),
        }
    }

    /// Convertit la liste en `Values` si besoin et renvoie l'accès modifiable.
    fn to_values_mut(&mut self) -> &mut Vec<Value> {
        if !matches!(self, ListData::Values(_)) {
            let old = std::mem::replace(self, ListData::Values(Vec::new()));
            *self = ListData::Values(old.into_values());
        }
        match self {
            ListData::Values(v) => v,
            _ => unreachable!(),
        }
    }

    /// Confie à `compact()` le choix du stockage après une mutation de `Values`.
    fn try_compact(&mut self) {
        if matches!(self, ListData::Values(_)) {
            let old = std::mem::replace(self, ListData::Values(Vec::new()));
            if let ListData::Values(items) = old {
                *self = ListData::compact(items);
            }
        }
    }

    #[inline]
    pub fn get(&self, i: usize) -> Value {
        match self {
            ListData::Values(v) => v[i].clone(),
            ListData::Bools(b) => Value::Bool(b.get(i)),
            ListData::Ints(v) => Value::Int(v[i]),
        }
    }

    pub fn set(&mut self, i: usize, value: Value) {
        match self {
            ListData::Bools(b) => {
                if let Value::Bool(x) = &value {
                    b.set(i, *x);
                    return;
                }
            }
            ListData::Ints(v) => {
                if let Value::Int(n) = &value {
                    v[i] = *n;
                    return;
                }
            }
            ListData::Values(_) => {}
        }
        self.to_values_mut()[i] = value;
        self.try_compact();
    }

    pub fn to_vec(&self) -> Vec<Value> {
        match self {
            ListData::Values(v) => v.clone(),
            ListData::Bools(b) => b.to_values(),
            ListData::Ints(v) => Self::values_from_ints(v),
        }
    }

    pub fn push(&mut self, value: Value) {
        match self {
            ListData::Bools(b) => {
                if let Value::Bool(x) = &value {
                    b.push(*x);
                    return;
                }
            }
            ListData::Ints(v) => {
                if let Value::Int(n) = &value {
                    v.push(*n);
                    return;
                }
            }
            ListData::Values(_) => {}
        }
        self.to_values_mut().push(value);
        self.try_compact();
    }

    pub fn insert(&mut self, i: usize, value: Value) {
        match self {
            ListData::Bools(b) => {
                if let Value::Bool(x) = &value {
                    b.bytes.insert(i, *x as u8);
                    return;
                }
            }
            ListData::Ints(v) => {
                if let Value::Int(n) = &value {
                    v.insert(i, *n);
                    return;
                }
            }
            ListData::Values(_) => {}
        }
        self.to_values_mut().insert(i, value);
        self.try_compact();
    }

    pub fn remove(&mut self, i: usize) -> Value {
        match self {
            ListData::Bools(b) => return Value::Bool(b.bytes.remove(i) != 0),
            ListData::Ints(v) => return Value::Int(v.remove(i)),
            ListData::Values(_) => {}
        }
        let removed = match self {
            ListData::Values(v) => v.remove(i),
            _ => unreachable!(),
        };
        self.try_compact();
        removed
    }

    pub fn clear(&mut self) {
        match self {
            ListData::Values(v) => v.clear(),
            ListData::Bools(b) => b.clear(),
            ListData::Ints(v) => v.clear(),
        }
    }

    pub fn reverse(&mut self) {
        match self {
            ListData::Values(v) => v.reverse(),
            ListData::Bools(b) => b.reverse(),
            ListData::Ints(v) => v.reverse(),
        }
    }

    pub fn extend(&mut self, items: Vec<Value>) {
        if items.is_empty() {
            return;
        }
        match self {
            ListData::Bools(b) => {
                if items.iter().all(|v| matches!(v, Value::Bool(_))) {
                    for it in items {
                        if let Value::Bool(x) = it {
                            b.push(x);
                        }
                    }
                    return;
                }
            }
            ListData::Ints(v) => {
                if items.iter().all(|x| matches!(x, Value::Int(_))) {
                    v.reserve(items.len());
                    for it in items {
                        if let Value::Int(n) = it {
                            v.push(n);
                        }
                    }
                    return;
                }
            }
            ListData::Values(_) => {}
        }
        self.to_values_mut().extend(items);
        self.try_compact();
    }

    pub fn replace(&mut self, items: Vec<Value>) {
        *self = ListData::compact(items);
    }

    pub fn concat(&self, other: &ListData) -> ListData {
        if let (ListData::Ints(a), ListData::Ints(b)) = (self, other) {
            let mut v = Vec::with_capacity(a.len() + b.len());
            v.extend_from_slice(a);
            v.extend_from_slice(b);
            return ListData::Ints(v);
        }
        let mut v = self.to_vec();
        v.extend(other.to_vec());
        ListData::compact(v)
    }

    /// Trie en place les listes d'entiers, de chaînes ou de booléens. Retourne false
    /// si un autre type nécessite le tri générique avec comparaison interprétée.
    pub fn sort_in_place(&mut self, reverse: bool) -> bool {
        match self {
            ListData::Ints(v) => {
                v.sort_unstable();
                if reverse {
                    v.reverse();
                }
                true
            }
            ListData::Bools(b) => {
                b.bytes.sort_unstable();
                if reverse {
                    b.bytes.reverse();
                }
                true
            }
            ListData::Values(v) => {
                if v.iter().all(|x| matches!(x, Value::Int(_))) {
                    v.sort_unstable_by(|a, b| match (a, b) {
                        (Value::Int(x), Value::Int(y)) => x.cmp(y),
                        _ => std::cmp::Ordering::Equal,
                    });
                    if reverse {
                        v.reverse();
                    }
                    true
                } else if v.iter().all(|x| matches!(x, Value::Str(_))) {
                    v.sort_unstable_by(|a, b| match (a, b) {
                        (Value::Str(x), Value::Str(y)) => x.cmp(y),
                        _ => std::cmp::Ordering::Equal,
                    });
                    if reverse {
                        v.reverse();
                    }
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Répète la liste `count` fois, en gardant un stockage compact.
    pub fn repeat(&self, count: usize) -> ListData {
        match self {
            ListData::Bools(b) => ListData::Bools(BoolVec { bytes: b.bytes.repeat(count) }),
            ListData::Ints(items) => ListData::Ints(items.repeat(count)),
            ListData::Values(items) => {
                let mut out = Vec::with_capacity(items.len() * count);
                for _ in 0..count {
                    out.extend(items.iter().cloned());
                }
                ListData::compact(out)
            }
        }
    }
}

pub enum IterState {
    Generator { generator: Rc<RefCell<GeneratorState>> },
    List { items: Vec<Value>, idx: usize },
    ListRef { list: Rc<RefCell<ListData>>, idx: usize },
    Range { cur: i64, stop: i64, step: i64 },
    Str { chars: Vec<char>, idx: usize },
    Dict { keys: Vec<Value>, idx: usize },
    Enumerate { inner: Rc<RefCell<IterState>>, idx: i64 },
    Zip { inners: Vec<Rc<RefCell<IterState>>> },
    Map { func: Value, inner: Rc<RefCell<IterState>> },
    Filter { func: Value, inner: Rc<RefCell<IterState>> },
    FileLines { file: Rc<RefCell<FileObj>> },
    Bytes { bytes: Vec<u8>, idx: usize },
}

pub struct Function {
    pub name: Rc<str>,
    pub params: Rc<Vec<Param>>,
    pub body: Option<Rc<Vec<Stmt>>>,
    pub lambda_expr: Option<Rc<Expr>>,
    pub closure: EnvRef,
    pub n_locals: usize,
    pub is_fast: bool,
    pub simple_params: bool,
    pub is_generator: bool,
    pub is_async: bool,
    pub code: Option<Rc<crate::vm::Code>>,
    pub int_fn: Option<Rc<crate::intvm::IntCode>>,
}

/// État suspendu d'un générateur ou d'une coroutine.
pub struct GeneratorState {
    pub code: Rc<crate::vm::Code>,
    pub env: EnvRef,
    pub name: Rc<str>,
    pub ip: usize,
    pub locals: Vec<Value>,
    pub operands: Vec<Value>,
    pub stack_base: usize,
    pub started: bool,
    pub done: bool,
    pub is_async: bool,
}

pub struct Class {
    pub name: Rc<str>,
    pub bases: Vec<Rc<Class>>,
    pub methods: FxMap<Rc<str>, Value>,
    pub attrs: FxMap<Rc<str>, Value>,
    /// Vrai pour les classes d'erreur prédéfinies et leurs sous-classes.
    pub is_error: bool,
}

impl Class {
    pub fn find_method(&self, name: &str) -> Option<Value> {
        if let Some(m) = self.methods.get(name) {
            return Some(m.clone());
        }
        for b in &self.bases {
            if let Some(m) = b.find_method(name) {
                return Some(m);
            }
        }
        None
    }

    pub fn find_attr(&self, name: &str) -> Option<Value> {
        if let Some(a) = self.attrs.get(name) {
            return Some(a.clone());
        }
        for b in &self.bases {
            if let Some(a) = b.find_attr(name) {
                return Some(a);
            }
        }
        None
    }

    pub fn find_method_in_bases(&self, name: &str) -> Option<Value> {
        for b in &self.bases {
            if let Some(m) = b.find_method(name) {
                return Some(m);
            }
        }
        None
    }
}

pub struct Instance {
    pub class: Rc<Class>,
    pub fields: RefCell<FxMap<Rc<str>, Value>>,
}

pub struct SuperProxy {
    pub instance: Value,
    pub class: Rc<Class>,
}

pub struct Exception {
    pub kind: String,
    pub message: String,
    pub trace: Vec<String>,
    /// Noms des classes d'erreur parentes (ex. « ErreurValeur », « Erreur »).
    pub bases: Vec<String>,
}

pub struct FileObj {
    pub path: String,
    pub content: String,
    /// Position de lecture en octets.
    pub pos: usize,
    pub writer: Option<std::fs::File>,
    pub closed: bool,
}

pub struct UserModule {
    pub name: String,
    pub env: EnvRef,
    pub package_dir: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct ComplexV {
    pub re: f64,
    pub im: f64,
}

pub struct MemoryViewData {
    /// Tampon de départ (octets ou tableau d'octets).
    pub source: MemorySource,
    pub start: usize,
    pub len: usize,
    pub readonly: bool,
    pub format: char,
    pub released: bool,
}

#[derive(Clone)]
pub enum MemorySource {
    Bytes(Rc<Vec<u8>>),
    ByteArray(Rc<RefCell<Vec<u8>>>),
}

#[derive(Clone)]
pub struct PropertyV {
    pub fget: Option<Value>,
    pub fset: Option<Value>,
    pub fdel: Option<Value>,
}

#[derive(Clone)]
pub enum Value {
    None,
    Ellipsis,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(StrRc),
    List(Rc<RefCell<ListData>>),
    Tuple(Rc<Vec<Value>>),
    Dict(Rc<RefCell<DictData>>),
    Set(Rc<RefCell<DictData>>),
    Range(Rc<RangeV>),
    Generator(Rc<RefCell<GeneratorState>>),
    Iter(Rc<RefCell<IterState>>),
    Func(Rc<Function>),
    Builtin(StrRc),
    Bound(Rc<BoundFn>),
    Method(Rc<MethodFn>),
    Class(Rc<Class>),
    Instance(Rc<Instance>),
    Super(Rc<SuperProxy>),
    Module(StrRc),
    Exc(Rc<Exception>),
    Slice(Rc<SliceV>),
    File(Rc<RefCell<FileObj>>),
    UserModule(Rc<UserModule>),
    Image(Rc<crate::image::ImageV>),
    Regex(Rc<crate::regex::Regex>),
    TypeName(StrRc),
    Bytes(Rc<Vec<u8>>),
    ByteArray(Rc<RefCell<Vec<u8>>>),
    Complex(Box<ComplexV>),
    MemoryView(Rc<RefCell<MemoryViewData>>),
    Property(Rc<PropertyV>),
    StaticMethod(Rc<Value>),
    ClassMethod(Rc<Value>),
}

impl Value {
    pub fn str(s: impl Into<String>) -> Value {
        Value::Str(Rc::new(s.into().into_boxed_str()))
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Value::None => "rien",
            Value::Ellipsis => "ellipse",
            Value::Bool(_) => "booléen",
            Value::Int(_) => "entier",
            Value::Float(_) => "décimal",
            Value::Str(_) => "chaîne",
            Value::List(_) => "liste",
            Value::Tuple(_) => "tuple",
            Value::Dict(_) => "dictionnaire",
            Value::Set(d) if d.borrow().frozen => "ensemble_fige",
            Value::Set(_) => "ensemble",
            Value::Range(..) => "intervalle",
            Value::Generator(g) => if g.borrow().is_async { "coroutine" } else { "générateur" },
            Value::Iter(_) => "itérateur",
            Value::Func(_) | Value::Builtin(_) | Value::Bound(_) | Value::Method(_) => "fonction",
            Value::Class(_) => "classe",
            Value::Instance(_) => "objet",
            Value::Super(_) => "super",
            Value::Module(_) => "module",
            Value::Exc(_) => "erreur",
            Value::Slice(..) => "tranche",
            Value::File(_) => "fichier",
            Value::UserModule(_) => "module",
            Value::Image(_) => "image",
            Value::Regex(_) => "expression",
            Value::TypeName(_) => "type",
            Value::Bytes(_) => "octets",
            Value::ByteArray(_) => "tableau_octets",
            Value::Complex(_) => "complexe",
            Value::MemoryView(_) => "vue_memoire",
            Value::Property(_) => "propriete",
            Value::StaticMethod(_) => "methode_statique",
            Value::ClassMethod(_) => "methode_classe",
        }
    }
}

const _: () = assert!(std::mem::size_of::<Value>() == 16);

pub fn list_val(items: Vec<Value>) -> Value {
    Value::List(Rc::new(RefCell::new(ListData::compact(items))))
}

pub fn int_list_val(items: Vec<i64>) -> Value {
    Value::List(Rc::new(RefCell::new(ListData::Ints(items))))
}

pub fn list_from_data(data: ListData) -> Value {
    Value::List(Rc::new(RefCell::new(data)))
}

pub fn tuple_val(items: Vec<Value>) -> Value {
    Value::Tuple(Rc::new(items))
}

pub fn dict_rc() -> Rc<RefCell<DictData>> {
    Rc::new(RefCell::new(DictData::new()))
}

pub fn dict_rc_frozen() -> Rc<RefCell<DictData>> {
    let d = Rc::new(RefCell::new(DictData::new()));
    d.borrow_mut().frozen = true;
    d
}

/// Types d'erreur canoniques, du plus général au plus précis.
pub const ERROR_KINDS: &[&str] = &[
    "ErreurValeur", "ErreurType", "ErreurNom", "ErreurIndex", "ErreurCle",
    "ErreurDivisionZero", "ErreurFichier", "ErreurPermission", "ErreurAttribut",
    "ErreurRecursion", "ErreurSyntaxe", "ErreurAssertion", "ErreurImport",
    "ErreurDebordement", "ErreurArret", "ErreurFinFichier", "InterruptionClavier",
    "ErreurOS", "ErreurRuntime", "ErreurTimeout", "ErreurUnicode",
];

/// Noms canoniques des erreurs (français) et alias anglais pour compatibilité.
pub fn canonical_error(name: &str) -> Option<&'static str> {
    Some(match name {
        "Erreur" | "Exception" => "Erreur",
        "ErreurValeur" | "ValueError" => "ErreurValeur",
        "ErreurType" | "TypeError" => "ErreurType",
        "ErreurNom" | "NameError" => "ErreurNom",
        "ErreurIndex" | "IndexError" => "ErreurIndex",
        "ErreurCle" | "KeyError" => "ErreurCle",
        "ErreurDivisionZero" | "ZeroDivisionError" => "ErreurDivisionZero",
        "ErreurFichier" | "FileNotFoundError" => "ErreurFichier",
        "ErreurPermission" | "PermissionError" => "ErreurPermission",
        "ErreurAttribut" | "AttributeError" => "ErreurAttribut",
        "ErreurRecursion" | "RecursionError" => "ErreurRecursion",
        "ErreurSyntaxe" | "SyntaxError" => "ErreurSyntaxe",
        "ErreurAssertion" | "AssertionError" => "ErreurAssertion",
        "ErreurImport" | "ImportError" | "ModuleNotFoundError" => "ErreurImport",
        "ErreurDebordement" | "OverflowError" => "ErreurDebordement",
        "ErreurArret" | "StopIteration" => "ErreurArret",
        "ErreurFinFichier" | "EOFError" => "ErreurFinFichier",
        "InterruptionClavier" | "KeyboardInterrupt" => "InterruptionClavier",
        "ErreurOS" | "OSError" | "IOError" => "ErreurOS",
        "ErreurRuntime" | "RuntimeError" => "ErreurRuntime",
        "ErreurTimeout" | "TimeoutError" => "ErreurTimeout",
        "ErreurUnicode" | "UnicodeError" => "ErreurUnicode",
        "ErreurZeroDivision" => "ErreurDivisionZero",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texte(v: &Value) -> Option<String> {
        match v {
            Value::Str(s) => Some(s.to_string()),
            _ => None,
        }
    }

    #[test]
    fn compact_respecte_le_seuil_unique() {
        let petits: Vec<Value> = (0..SEUIL_COMPACTAGE as i64 - 1).map(Value::Int).collect();
        assert!(matches!(ListData::compact(petits), ListData::Values(_)));
        let seuil: Vec<Value> = (0..SEUIL_COMPACTAGE as i64).map(Value::Int).collect();
        assert!(matches!(ListData::compact(seuil), ListData::Ints(v) if v.len() == SEUIL_COMPACTAGE));
        let bools = vec![Value::Bool(true), Value::Bool(false)];
        assert!(matches!(ListData::compact(bools), ListData::Bools(_)));
        assert!(matches!(ListData::compact(Vec::new()), ListData::Values(_)));
    }

    #[test]
    fn liste_d_entiers_devient_mixte() {
        let mut l = ListData::Ints(vec![1, 2, 3]);
        l.set(1, Value::str("deux"));
        assert!(matches!(l, ListData::Values(_)));
        assert!(matches!(l.get(0), Value::Int(1)));
        assert_eq!(texte(&l.get(1)).as_deref(), Some("deux"));
        l.push(Value::Int(4));
        l.insert(0, Value::Bool(true));
        match &l {
            ListData::Values(v) => {
                assert_eq!(v.len(), 5);
                assert!(matches!(v[0], Value::Bool(true)));
                assert!(matches!(v[4], Value::Int(4)));
            }
            _ => panic!("la liste mixte doit rester en Values"),
        }
    }

    #[test]
    fn promotion_au_64e_element() {
        let seuil = SEUIL_COMPACTAGE as i64;
        let mut l = ListData::Values((0..seuil - 1).map(Value::Int).collect());
        l.push(Value::Int(seuil - 1));
        match &l {
            ListData::Ints(v) => {
                assert_eq!(v.len(), SEUIL_COMPACTAGE);
                assert_eq!(v[SEUIL_COMPACTAGE - 1], seuil - 1);
            }
            _ => panic!("la liste d'entiers doit être promue au seuil"),
        }
        let mut l2 = ListData::Values((0..seuil - 4).map(Value::Int).collect());
        l2.extend((seuil - 4..seuil).map(Value::Int).collect());
        assert!(matches!(l2, ListData::Ints(v) if v.len() == SEUIL_COMPACTAGE));
        let mut l3 = ListData::Values((0..seuil + 6).map(Value::Int).collect());
        l3.set(0, Value::str("x"));
        assert!(matches!(l3, ListData::Values(_)));
        l3.set(0, Value::Int(7));
        assert!(matches!(l3, ListData::Ints(_)));
        let mut l4 = ListData::Values((0..seuil - 1).map(Value::Int).collect());
        l4.insert(0, Value::Int(0));
        assert!(matches!(l4, ListData::Ints(v) if v.len() == SEUIL_COMPACTAGE));
        let mut l5 = ListData::Values((0..seuil - 1).map(Value::Int).collect());
        l5.push(Value::str("fin"));
        assert!(matches!(l5, ListData::Values(v) if v.len() == SEUIL_COMPACTAGE));
    }

    #[test]
    fn bools_toujours_compacts_et_retour_en_values() {
        let mut l = ListData::Values(Vec::new());
        l.push(Value::Bool(true));
        assert!(matches!(l, ListData::Bools(_)));
        l.push(Value::Bool(false));
        assert!(matches!(l, ListData::Bools(ref b) if b.bytes == [1, 0]));
        l.set(0, Value::Int(1));
        assert!(matches!(l, ListData::Values(_)));
        l.set(0, Value::Bool(true));
        assert!(matches!(l, ListData::Bools(ref b) if b.bytes == [1, 0]));
        l.extend(vec![Value::Bool(true)]);
        assert!(matches!(l, ListData::Bools(ref b) if b.bytes == [1, 0, 1]));
        l.set(1, Value::Int(7));
        assert!(matches!(l, ListData::Values(v) if v.len() == 3));
        let mut mixte = ListData::Values(vec![Value::Int(1), Value::Bool(true)]);
        mixte.remove(0);
        assert!(matches!(mixte, ListData::Bools(ref b) if b.bytes == [1]));
        let mut petits = ListData::Values(Vec::new());
        petits.extend(vec![Value::Bool(true), Value::Bool(false)]);
        assert!(matches!(petits, ListData::Bools(ref b) if b.bytes == [1, 0]));
    }

    #[test]
    fn remove_repeat_et_concat_passent_par_compact() {
        let seuil = SEUIL_COMPACTAGE as i64;
        let mut l = ListData::Ints((0..seuil).collect());
        assert!(matches!(l.remove(0), Value::Int(0)));
        assert!(matches!(l, ListData::Ints(ref v) if v.len() == SEUIL_COMPACTAGE - 1));
        let mut mixte = ListData::Values((0..seuil + 2).map(Value::Int).collect());
        mixte.push(Value::str("fin"));
        assert!(matches!(mixte, ListData::Values(_)));
        assert_eq!(texte(&mixte.remove(SEUIL_COMPACTAGE + 2)).as_deref(), Some("fin"));
        assert!(matches!(mixte, ListData::Ints(ref v) if v.len() == SEUIL_COMPACTAGE + 2));
        let petits = ListData::compact((0..seuil - 1).map(Value::Int).collect());
        assert!(matches!(petits, ListData::Values(_)));
        assert!(matches!(petits.repeat(2), ListData::Ints(ref v) if v.len() == (SEUIL_COMPACTAGE - 1) * 2));
        let bools = ListData::compact(vec![Value::Bool(true), Value::Bool(false)]);
        assert!(matches!(bools.repeat(2), ListData::Bools(ref b) if b.bytes == [1, 0, 1, 0]));
        let a = ListData::compact((0..seuil - 10).map(Value::Int).collect());
        let b = ListData::compact((0..20).map(Value::Int).collect());
        assert!(matches!(a.concat(&b), ListData::Ints(ref v) if v.len() == SEUIL_COMPACTAGE + 10));
        let c = ListData::compact(vec![Value::str("a")]);
        let d = ListData::compact(vec![Value::Bool(true)]);
        assert!(matches!(c.concat(&d), ListData::Values(v) if v.len() == 2));
        let e = ListData::Bools(BoolVec { bytes: vec![1] });
        let f = ListData::Bools(BoolVec { bytes: vec![0] });
        assert!(matches!(e.concat(&f), ListData::Bools(ref b) if b.bytes == [1, 0]));
    }

    #[test]
    fn copie_independante() {
        let mut src = ListData::Ints(vec![3, 1, 2]);
        let copie = src.clone_data();
        src.set(0, Value::Int(99));
        assert!(matches!(src.get(0), Value::Int(99)));
        assert!(matches!(copie.get(0), Value::Int(3)));
        let mut src_bools = ListData::compact(vec![Value::Bool(true), Value::Bool(false)]);
        let copie_bools = src_bools.clone_data();
        src_bools.set(0, Value::Bool(false));
        assert!(matches!(src_bools.get(0), Value::Bool(false)));
        assert!(matches!(copie_bools.get(0), Value::Bool(true)));
        let mut src_vals = ListData::Values(vec![Value::str("a"), Value::str("b")]);
        let copie_vals = src_vals.clone_data();
        src_vals.set(0, Value::str("z"));
        assert_eq!(texte(&src_vals.get(0)).as_deref(), Some("z"));
        assert_eq!(texte(&copie_vals.get(0)).as_deref(), Some("a"));
    }

    #[test]
    fn tri_en_place() {
        let mut ints = ListData::Ints(vec![3, 1, 2]);
        assert!(ints.sort_in_place(false));
        assert!(matches!(ints, ListData::Ints(ref v) if v.as_slice() == [1, 2, 3]));
        assert!(ints.sort_in_place(true));
        assert!(matches!(ints, ListData::Ints(ref v) if v.as_slice() == [3, 2, 1]));
        let mut bools = ListData::compact(vec![Value::Bool(true), Value::Bool(false), Value::Bool(true)]);
        assert!(bools.sort_in_place(false));
        assert!(matches!(bools, ListData::Bools(ref b) if b.bytes == [0, 1, 1]));
        let mut strs = ListData::Values(vec![Value::str("bravo"), Value::str("alpha"), Value::str("charlie")]);
        assert!(strs.sort_in_place(false));
        assert_eq!(texte(&strs.get(0)).as_deref(), Some("alpha"));
        assert_eq!(texte(&strs.get(2)).as_deref(), Some("charlie"));
        let mut mixte = ListData::Values(vec![Value::Int(1), Value::str("a")]);
        assert!(!mixte.sort_in_place(false));
    }

    #[test]
    fn value_fait_seize_octets_et_texte_un_pointeur_mince() {
        assert_eq!(std::mem::size_of::<Value>(), 16);
        assert_eq!(std::mem::size_of::<StrRc>(), 8);
    }
}
