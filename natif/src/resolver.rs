//! Résolution des noms pour le mode rapide : variables locales et globales
//! deviennent des indices de tableaux (slots) au lieu d'entrées de dictionnaire.

use crate::ast::*;
use crate::interp::{BUILTINS, BUILTINS_EXT, ERROR_NAMES};
use crate::value::Value;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
enum Slot {
    Local(usize),
    Global(usize),
}

#[derive(Clone)]
struct Scope {
    vars: HashMap<String, Slot>,
    is_global: bool,
}

pub struct ResolvedModule {
    pub stmts: Vec<Stmt>,
    pub globals: Vec<Value>,
    pub global_map: HashMap<String, usize>,
}

/// Le mode rapide est utilisé pour les modules sans classes, closures,
/// générateurs, lambdas ni déclarations global/nonlocal.
pub fn can_use_fast(stmts: &[Stmt]) -> bool {
    stmts.iter().all(stmt_ok)
}

fn reconstruct<T>(f: impl FnOnce() -> T) -> T {
    f()
}

fn stmt_ok(s: &Stmt) -> bool {
    match s {
        Stmt::ClassDef { .. } => false,
        Stmt::Global(_) | Stmt::Nonlocal(_) => false,
        Stmt::Delete(_) => false,
        Stmt::Def(d) => {
            d.decorators.iter().all(expr_ok)
                && d.params.iter().all(|p| p.default.as_ref().map(expr_ok).unwrap_or(true))
                && d.body.iter().all(stmt_in_func_ok)
        }
        Stmt::Expr(e) => expr_ok(e),
        Stmt::Assign(ts, e) => ts.iter().all(target_ok) && expr_ok(e),
        Stmt::AugAssign(t, _, e) => target_ok(t) && expr_ok(e),
        Stmt::If(c, a, b) => expr_ok(c) && a.iter().all(stmt_ok) && b.iter().all(stmt_ok),
        Stmt::While(c, b) => expr_ok(c) && b.iter().all(stmt_ok),
        Stmt::For(t, it, b) => target_ok(t) && expr_ok(it) && b.iter().all(stmt_ok),
        Stmt::Return(e) => e.as_ref().map(expr_ok).unwrap_or(true),
        Stmt::Break | Stmt::Continue | Stmt::Pass => true,
        Stmt::Import(_) | Stmt::FromImport { .. } => true,
        Stmt::Try { body, handlers, finally } => {
            body.iter().all(stmt_ok)
                && handlers.iter().all(|h| {
                    h.name.is_none()
                        && h.types.as_ref().map(|ts| ts.iter().all(expr_ok)).unwrap_or(true)
                        && h.body.iter().all(stmt_ok)
                })
                && finally.as_ref().map(|b| b.iter().all(stmt_ok)).unwrap_or(true)
        }
        Stmt::Raise(e) => e.as_ref().map(expr_ok).unwrap_or(true),
        Stmt::Assert(c, m, _) => expr_ok(c) && m.as_ref().map(expr_ok).unwrap_or(true),
        Stmt::With(items, body) => {
            items.iter().all(|it| expr_ok(&it.context) && it.target.as_ref().map(target_ok).unwrap_or(true))
                && body.iter().all(stmt_ok)
        }
    }
}

fn stmt_in_func_ok(s: &Stmt) -> bool {
    match s {
        Stmt::Def(_) | Stmt::ClassDef { .. } => false,
        Stmt::Import(_) | Stmt::FromImport { .. } => false,
        Stmt::Global(_) | Stmt::Nonlocal(_) | Stmt::Delete(_) => false,
        Stmt::Expr(e) => expr_ok(e),
        Stmt::Assign(ts, e) => ts.iter().all(target_ok) && expr_ok(e),
        Stmt::AugAssign(t, _, e) => target_ok(t) && expr_ok(e),
        Stmt::If(c, a, b) => expr_ok(c) && a.iter().all(stmt_in_func_ok) && b.iter().all(stmt_in_func_ok),
        Stmt::While(c, b) => expr_ok(c) && b.iter().all(stmt_in_func_ok),
        Stmt::For(t, it, b) => target_ok(t) && expr_ok(it) && b.iter().all(stmt_in_func_ok),
        Stmt::Return(e) => e.as_ref().map(expr_ok).unwrap_or(true),
        Stmt::Break | Stmt::Continue | Stmt::Pass => true,
        Stmt::Try { body, handlers, finally } => {
            body.iter().all(stmt_in_func_ok)
                && handlers.iter().all(|h| {
                    h.name.is_none()
                        && h.types.as_ref().map(|ts| ts.iter().all(expr_ok)).unwrap_or(true)
                        && h.body.iter().all(stmt_in_func_ok)
                })
                && finally.as_ref().map(|b| b.iter().all(stmt_in_func_ok)).unwrap_or(true)
        }
        Stmt::Raise(e) => e.as_ref().map(expr_ok).unwrap_or(true),
        Stmt::Assert(c, m, _) => expr_ok(c) && m.as_ref().map(expr_ok).unwrap_or(true),
        Stmt::With(items, body) => {
            items.iter().all(|it| expr_ok(&it.context) && it.target.as_ref().map(target_ok).unwrap_or(true))
                && body.iter().all(stmt_in_func_ok)
        }
    }
}

fn target_ok(t: &Target) -> bool {
    match t {
        Target::Name(_) => true,
        Target::Index(o, i) => expr_ok(o) && expr_ok(i),
        Target::Attr(o, _) => expr_ok(o),
        Target::Tuple(items) => items.iter().all(target_ok),
        Target::Local(_) | Target::Global(_) => true,
    }
}

fn expr_ok(e: &Expr) -> bool {
    match e {
        Expr::Int(_) | Expr::Float(_) | Expr::Str(_) | Expr::Bool(_) | Expr::None | Expr::Name(_) => true,
        Expr::Ellipsis | Expr::Walrus(..) => false,
        Expr::Local(_) | Expr::Global(_) => true,
        Expr::List(items) | Expr::Tuple(items) | Expr::Set(items) => items.iter().all(expr_ok),
        Expr::Dict(pairs) => pairs.iter().all(|(k, v)| expr_ok(k) && expr_ok(v)),
        Expr::Unary(_, e) | Expr::Attr(e, _) => expr_ok(e),
        Expr::Binary(_, a, b) => expr_ok(a) && expr_ok(b),
        Expr::BoolOp(_, a, b) => expr_ok(a) && expr_ok(b),
        Expr::Compare(a, ops) => expr_ok(a) && ops.iter().all(|(_, r)| expr_ok(r)),
        Expr::IfExp { cond, then, otherwise } => expr_ok(cond) && expr_ok(then) && expr_ok(otherwise),
        Expr::Call { func, args } => {
            expr_ok(func)
                && args.iter().all(|a| match a {
                    Arg::Pos(e) | Arg::Star(e) | Arg::KwStar(e) => expr_ok(e),
                    Arg::Kw(_, e) => expr_ok(e),
                })
        }
        Expr::Index(o, i) => expr_ok(o) && expr_ok(i),
        Expr::Slice(a, b, c) => {
            a.as_ref().map(|x| expr_ok(x)).unwrap_or(true)
                && b.as_ref().map(|x| expr_ok(x)).unwrap_or(true)
                && c.as_ref().map(|x| expr_ok(x)).unwrap_or(true)
        }
        Expr::Lambda(..) => false,
        Expr::ListComp(b, cl) => expr_ok(b) && clauses_ok(cl),
        Expr::DictComp(k, v, cl) => expr_ok(k) && expr_ok(v) && clauses_ok(cl),
        Expr::SetComp(b, cl) => expr_ok(b) && clauses_ok(cl),
        Expr::FString(parts) => parts.iter().all(|p| match p {
            FPart::Lit(_) => true,
            FPart::Val { expr, .. } => expr_ok(expr),
        }),
        Expr::Yield(e) => e.as_ref().map(|x| expr_ok(x)).unwrap_or(true),
        Expr::Await(e) => expr_ok(e),
    }
}

fn clauses_ok(clauses: &[Clause]) -> bool {
    clauses.iter().all(|c| match c {
        Clause::For(t, it) => target_ok(t) && expr_ok(it),
        Clause::If(c) => expr_ok(c),
    })
}

fn collect_names(stmts: &[Stmt], out: &mut HashSet<String>) {
    for s in stmts {
        match s {
            Stmt::Assign(ts, _) => {
                for t in ts {
                    collect_target_names(t, out);
                }
            }
            Stmt::AugAssign(t, _, _) => collect_target_names(t, out),
            Stmt::If(_, a, b) => {
                collect_names(a, out);
                collect_names(b, out);
            }
            Stmt::While(_, b) => collect_names(b, out),
            Stmt::For(t, _, b) => {
                collect_target_names(t, out);
                collect_names(b, out);
            }
            Stmt::Def(d) => {
                out.insert(d.name.clone());
            }
            Stmt::Try { body, handlers, finally } => {
                collect_names(body, out);
                for h in handlers {
                    if let Some(n) = &h.name {
                        out.insert(n.clone());
                    }
                    collect_names(&h.body, out);
                }
                if let Some(f) = finally {
                    collect_names(f, out);
                }
            }
            Stmt::With(items, body) => {
                for it in items {
                    if let Some(t) = &it.target {
                        collect_target_names(t, out);
                    }
                }
                collect_names(body, out);
            }
            Stmt::Import(items) => {
                for (m, alias) in items {
                    let bind = alias.clone().unwrap_or_else(|| m.split('.').next().unwrap_or(m).to_string());
                    out.insert(bind);
                }
            }
            Stmt::FromImport { names, .. } => {
                for (n, alias) in names {
                    if n != "*" {
                        out.insert(alias.clone().unwrap_or_else(|| n.clone()));
                    }
                }
            }
            _ => {}
        }
    }
}

fn collect_target_names(t: &Target, out: &mut HashSet<String>) {
    match t {
        Target::Name(n) => {
            out.insert(n.clone());
        }
        Target::Tuple(items) => {
            for it in items {
                collect_target_names(it, out);
            }
        }
        _ => {}
    }
}

impl Target {
    fn is_assignable(&self) -> bool {
        true
    }
}

struct Resolver {
    global_map: HashMap<String, usize>,
    global_init: Vec<Value>,
    locals_count: usize,
}

impl Resolver {
    fn new() -> Self {
        let mut global_map = HashMap::new();
        let mut global_init = Vec::new();
        for name in BUILTINS.iter().chain(BUILTINS_EXT.iter()).chain(ERROR_NAMES.iter()) {
            if !global_map.contains_key(*name) {
                let idx = global_init.len();
                global_map.insert((*name).to_string(), idx);
                global_init.push(Value::Builtin(Rc::new((*name).to_string())));
            }
        }
        Resolver { global_map, global_init, locals_count: 0 }
    }

    fn ensure_global(&mut self, name: &str) -> usize {
        if let Some(&i) = self.global_map.get(name) {
            return i;
        }
        let i = self.global_init.len();
        self.global_init.push(Value::None);
        self.global_map.insert(name.to_string(), i);
        i
    }

    fn fresh_slot(&mut self, is_global: bool) -> Slot {
        if is_global {
            let i = self.global_init.len();
            self.global_init.push(Value::None);
            Slot::Global(i)
        } else {
            let i = self.locals_count;
            self.locals_count += 1;
            Slot::Local(i)
        }
    }

    fn declare(&mut self, sc: &mut Scope, name: &str) -> Slot {
        if let Some(s) = sc.vars.get(name) {
            return *s;
        }
        if sc.is_global {
            let i = self.ensure_global(name);
            let s = Slot::Global(i);
            sc.vars.insert(name.to_string(), s);
            s
        } else {
            let i = self.locals_count;
            self.locals_count += 1;
            let s = Slot::Local(i);
            sc.vars.insert(name.to_string(), s);
            s
        }
    }

    fn lookup(&self, sc: &Scope, name: &str) -> Option<Slot> {
        if let Some(s) = sc.vars.get(name) {
            return Some(*s);
        }
        self.global_map.get(name).map(|&i| Slot::Global(i))
    }

    fn to_slot_expr(&self, sc: &Scope, name: &str) -> Expr {
        match self.lookup(sc, name) {
            Some(Slot::Local(i)) => Expr::Local(i),
            Some(Slot::Global(i)) => Expr::Global(i),
            None => Expr::Name(name.to_string()),
        }
    }

    fn resolve_target(&mut self, t: &mut Target, sc: &mut Scope) {
        match t {
            Target::Name(n) => {
                let slot = self.declare(sc, n);
                match slot {
                    Slot::Local(i) => *t = Target::Local(i),
                    Slot::Global(i) => *t = Target::Global(i),
                }
            }
            Target::Tuple(items) => {
                for it in items {
                    self.resolve_target(it, sc);
                }
            }
            Target::Index(o, i) => {
                self.resolve_expr(o, sc);
                self.resolve_expr(i, sc);
            }
            Target::Attr(o, _) => {
                self.resolve_expr(o, sc);
            }
            Target::Local(_) | Target::Global(_) => {}
        }
    }

    fn resolve_expr(&mut self, e: &mut Expr, sc: &mut Scope) {
        match e {
            Expr::Name(n) => {
                let new = self.to_slot_expr(sc, n);
                *e = new;
            }
            Expr::Ellipsis => {}
            Expr::Walrus(_, x) => self.resolve_expr(x, sc),
            Expr::List(items) | Expr::Tuple(items) | Expr::Set(items) => {
                for it in items {
                    self.resolve_expr(it, sc);
                }
            }
            Expr::Dict(pairs) => {
                for (k, v) in pairs {
                    self.resolve_expr(k, sc);
                    self.resolve_expr(v, sc);
                }
            }
            Expr::Unary(_, x) => self.resolve_expr(x, sc),
            Expr::Binary(_, a, b) => {
                self.resolve_expr(a, sc);
                self.resolve_expr(b, sc);
            }
            Expr::BoolOp(_, a, b) => {
                self.resolve_expr(a, sc);
                self.resolve_expr(b, sc);
            }
            Expr::Compare(a, ops) => {
                self.resolve_expr(a, sc);
                for (_, r) in ops {
                    self.resolve_expr(r, sc);
                }
            }
            Expr::IfExp { cond, then, otherwise } => {
                self.resolve_expr(cond, sc);
                self.resolve_expr(then, sc);
                self.resolve_expr(otherwise, sc);
            }
            Expr::Call { func, args } => {
                self.resolve_expr(func, sc);
                for a in args {
                    match a {
                        Arg::Pos(x) | Arg::Star(x) | Arg::KwStar(x) => self.resolve_expr(x, sc),
                        Arg::Kw(_, x) => self.resolve_expr(x, sc),
                    }
                }
            }
            Expr::Attr(o, _) => self.resolve_expr(o, sc),
            Expr::Index(o, i) => {
                self.resolve_expr(o, sc);
                self.resolve_expr(i, sc);
            }
            Expr::Slice(a, b, c) => {
                if let Some(x) = a {
                    self.resolve_expr(x, sc);
                }
                if let Some(x) = b {
                    self.resolve_expr(x, sc);
                }
                if let Some(x) = c {
                    self.resolve_expr(x, sc);
                }
            }
            Expr::FString(parts) => {
                for p in parts {
                    if let FPart::Val { expr, .. } = p {
                        self.resolve_expr(expr, sc);
                    }
                }
            }
            Expr::Yield(e) => {
                if let Some(x) = e {
                    self.resolve_expr(x, sc);
                }
            }
            Expr::Await(x) => self.resolve_expr(x, sc),
            Expr::ListComp(body, clauses) => {
                let mut child = sc.clone();
                for c in clauses.iter_mut() {
                    self.resolve_clause(c, &mut child);
                }
                self.resolve_expr(body, &mut child);
            }
            Expr::SetComp(body, clauses) => {
                let mut child = sc.clone();
                for c in clauses.iter_mut() {
                    self.resolve_clause(c, &mut child);
                }
                self.resolve_expr(body, &mut child);
            }
            Expr::DictComp(k, v, clauses) => {
                let mut child = sc.clone();
                for c in clauses.iter_mut() {
                    self.resolve_clause(c, &mut child);
                }
                self.resolve_expr(k, &mut child);
                self.resolve_expr(v, &mut child);
            }
            Expr::Int(_) | Expr::Float(_) | Expr::Str(_) | Expr::Bool(_) | Expr::None | Expr::Local(_) | Expr::Global(_) | Expr::Lambda(..) => {}
        }
    }

    fn resolve_clause(&mut self, clause: &mut Clause, sc: &mut Scope) {
        match clause {
            Clause::For(target, iter) => {
                self.resolve_expr(iter, sc);
                self.bind_fresh_target(target, sc);
            }
            Clause::If(cond) => self.resolve_expr(cond, sc),
        }
    }

    fn bind_fresh_target(&mut self, t: &mut Target, sc: &mut Scope) {
        match t {
            Target::Name(n) => {
                let slot = self.fresh_slot(sc.is_global);
                sc.vars.insert(n.clone(), slot);
                match slot {
                    Slot::Local(i) => *t = Target::Local(i),
                    Slot::Global(i) => *t = Target::Global(i),
                }
            }
            Target::Tuple(items) => {
                for it in items {
                    self.bind_fresh_target(it, sc);
                }
            }
            _ => {}
        }
    }

    fn resolve_stmts(&mut self, stmts: &mut Vec<Stmt>, sc: &mut Scope, top: &Scope) {
        for s in stmts.iter_mut() {
            match s {
                Stmt::Expr(e) => self.resolve_expr(e, sc),
                Stmt::Assign(targets, rhs) => {
                    self.resolve_expr(rhs, sc);
                    for t in targets {
                        self.resolve_target(t, sc);
                    }
                }
                Stmt::AugAssign(t, _, rhs) => {
                    self.resolve_target(t, sc);
                    self.resolve_expr(rhs, sc);
                }
                Stmt::If(c, a, b) => {
                    self.resolve_expr(c, sc);
                    self.resolve_stmts(a, sc, top);
                    self.resolve_stmts(b, sc, top);
                }
                Stmt::While(c, b) => {
                    self.resolve_expr(c, sc);
                    self.resolve_stmts(b, sc, top);
                }
                Stmt::For(t, it, b) => {
                    self.resolve_expr(it, sc);
                    self.resolve_target(t, sc);
                    self.resolve_stmts(b, sc, top);
                }
                Stmt::Def(d) => {
                    self.resolve_def(d, sc, top);
                }
                Stmt::Return(e) => {
                    if let Some(x) = e {
                        self.resolve_expr(x, sc);
                    }
                }
                Stmt::Try { body, handlers, finally } => {
                    self.resolve_stmts(body, sc, top);
                    for h in handlers.iter_mut() {
                        if let Some(ts) = &mut h.types {
                            for te in ts {
                                self.resolve_expr(te, sc);
                            }
                        }
                        self.resolve_stmts(&mut h.body, sc, top);
                    }
                    if let Some(f) = finally {
                        self.resolve_stmts(f, sc, top);
                    }
                }
                Stmt::Raise(e) => {
                    if let Some(x) = e {
                        self.resolve_expr(x, sc);
                    }
                }
                Stmt::Assert(c, m, _) => {
                    self.resolve_expr(c, sc);
                    if let Some(x) = m {
                        self.resolve_expr(x, sc);
                    }
                }
                Stmt::With(items, body) => {
                    for it in items.iter_mut() {
                        self.resolve_expr(&mut it.context, sc);
                        if let Some(t) = &mut it.target {
                            self.resolve_target(t, sc);
                        }
                    }
                    self.resolve_stmts(body, sc, top);
                }
                Stmt::Break | Stmt::Continue | Stmt::Pass | Stmt::Import(_) | Stmt::FromImport { .. } | Stmt::ClassDef { .. } | Stmt::Delete(_) | Stmt::Global(_) | Stmt::Nonlocal(_) => {}
            }
        }
    }

    fn resolve_def(&mut self, d: &mut Def, _sc: &mut Scope, top: &Scope) {
        for dec in d.decorators.iter_mut() {
            let mut top_mut = top.clone();
            self.resolve_expr(dec, &mut top_mut);
        }
        for p in d.params.iter_mut() {
            if let Some(def) = &mut p.default {
                let mut top_mut = top.clone();
                self.resolve_expr(def, &mut top_mut);
            }
        }
        self.locals_count = 0;
        let mut fsc = Scope { vars: HashMap::new(), is_global: false };
        for p in d.params.iter() {
            let idx = self.locals_count;
            self.locals_count += 1;
            fsc.vars.insert(p.name.clone(), Slot::Local(idx));
        }
        let mut names = HashSet::new();
        collect_names(&d.body, &mut names);
        let mut sorted: Vec<String> = names.into_iter().collect();
        sorted.sort();
        for n in sorted {
            if !fsc.vars.contains_key(&n) {
                let idx = self.locals_count;
                self.locals_count += 1;
                fsc.vars.insert(n, Slot::Local(idx));
            }
        }
        let top_clone = top.clone();
        self.resolve_stmts(&mut d.body, &mut fsc, &top_clone);
        d.n_locals = self.locals_count;
        d.is_fast = true;
    }
}

/// Résout uniquement les variables locales d'une fonction (sans lier les noms
/// globaux). Utilisé pour compiler les générateurs et coroutines des modules
/// qui ne sont pas en mode rapide : les noms globaux restent des `Expr::Name`
/// évalués dans l'environnement lexical au moment de l'exécution.
pub fn resolve_function_locals(d: &Def) -> Def {
    let mut r = Resolver { global_map: HashMap::new(), global_init: Vec::new(), locals_count: 0 };
    let top = Scope { vars: HashMap::new(), is_global: true };
    let mut def = d.clone();
    let mut dummy = top.clone();
    r.resolve_def(&mut def, &mut dummy, &top);
    def
}

pub fn resolve_module(mut stmts: Vec<Stmt>) -> ResolvedModule {
    let mut r = Resolver::new();
    let mut names = HashSet::new();
    collect_names(&stmts, &mut names);
    let mut top = Scope { vars: HashMap::new(), is_global: true };
    let mut sorted: Vec<String> = names.into_iter().collect();
    sorted.sort();
    for n in sorted {
        let i = r.ensure_global(&n);
        top.vars.insert(n, Slot::Global(i));
    }
    let top_clone = top.clone();
    r.resolve_stmts(&mut stmts, &mut top, &top_clone);
    ResolvedModule { stmts, globals: r.global_init, global_map: r.global_map }
}

#[allow(dead_code)]
fn _keep_reconstruct() {
    let _ = reconstruct(|| 0);
    let _ = Target::Name(String::new()).is_assignable();
}
