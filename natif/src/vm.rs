//! Compilateur en octets (bytecode) et machine virtuelle pour le mode rapide.
//!
//! Les modules sans classes, closures ni lambdas sont résolus en emplacements
//! numérotés puis compilés en instructions compactes. Les expressions ou
//! instructions rares retombent sur l'évaluation d'arbre (EvalExpr / ExecStmt).

use crate::ast::*;
use crate::interp::{Flow, Interpreter};
use crate::value::{dict_rc, list_val, tuple_val, EnvRef, IterState, Value};
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
pub enum Instr {
    Const(u32),
    LoadLocal(u32),
    StoreLocal(u32),
    LoadGlobal(u32),
    StoreGlobal(u32),
    Pop,
    Dup,
    Bin(BinOp),
    BinConst(BinOp, u32),
    BinGlobal(BinOp, u32),
    BinLocal(BinOp, u32),
    LocalBinConst(u32, BinOp, u32),
    GlobalBinConst(u32, BinOp, u32),
    GlobalSelfBin(u32, BinOp),
    AugGlobalConst(u32, BinOp, u32),
    AugLocalConst(u32, BinOp, u32),
    AugGlobal(u32, BinOp),
    AugLocal(u32, BinOp),
    Un(UnOp),
    Cmp(CmpOp),
    CmpConst(CmpOp, u32),
    CmpLocalConst(u32, CmpOp, u32),
    CmpGlobalConst(u32, CmpOp, u32),
    CmpLocalGlobal(u32, CmpOp, u32),
    CmpGlobalGlobal(u32, CmpOp, u32),
    CmpConstJumpIfFalsePop(CmpOp, u32, u32),
    CmpLocalConstJumpIfFalsePop(u32, CmpOp, u32, u32),
    CmpGlobalConstJumpIfFalsePop(u32, CmpOp, u32, u32),
    CmpLocalGlobalJumpIfFalsePop(u32, CmpOp, u32, u32),
    CmpGlobalGlobalJumpIfFalsePop(u32, CmpOp, u32, u32),
    Jump(u32),
    JumpIfFalsePop(u32),
    JumpIfFalseKeep(u32),
    JumpIfTrueKeep(u32),
    Call(u16),
    CallGlobal(u32, u16),
    CallGlobal1LocalBinOp(u32, u32, BinOp, u32),
    CallMethod(u32, u16),
    GetAttr(u32),
    GetItem,
    SetItem,
    BuildList(u32),
    BuildTuple(u32),
    BuildSet(u32),
    BuildDict(u32),
    NewList,
    ListAppend,
    ListAppendGlobal(u32),
    ListAppendLocal(u32),
    GetIter,
    IterNextLocal(u32, u32),
    IterNextGlobal(u32, u32),
    IterNextStoreLocal(u32, u32, u32),
    IterNextStoreGlobal(u32, u32, u32),
    Def(u32),
    EvalExpr(u32),
    ExecStmt(u32),
    StoreTarget(u32),
    Return,
    ReturnLocal(u32),
    ReturnGlobal(u32),
    ReturnBin(BinOp),
}

fn expr_is_pure(e: &Expr) -> bool {
    match e {
        Expr::Int(_) | Expr::Float(_) | Expr::Str(_) | Expr::Bool(_) | Expr::None | Expr::Local(_) | Expr::Global(_) => true,
        Expr::Unary(_, x) => expr_is_pure(x),
        Expr::Binary(_, a, b) => expr_is_pure(a) && expr_is_pure(b),
        Expr::Compare(f, ops) => expr_is_pure(f) && ops.iter().all(|(_, r)| expr_is_pure(r)),
        Expr::BoolOp(_, a, b) => expr_is_pure(a) && expr_is_pure(b),
        Expr::IfExp { cond, then, otherwise } => expr_is_pure(cond) && expr_is_pure(then) && expr_is_pure(otherwise),
        Expr::List(xs) | Expr::Tuple(xs) | Expr::Set(xs) => xs.iter().all(expr_is_pure),
        Expr::Dict(ps) => ps.iter().all(|(k, v)| expr_is_pure(k) && expr_is_pure(v)),
        _ => false,
    }
}

pub struct CompiledDef {
    pub name: String,
    pub params: Vec<Param>,
    pub decorators: Vec<Expr>,
    pub code: Rc<Code>,
    pub int_code: Option<Rc<crate::intvm::IntCode>>,
}

pub struct Code {
    pub instrs: Vec<Instr>,
    pub consts: Vec<Value>,
    pub names: Vec<String>,
    pub exprs: Vec<Expr>,
    pub stmts: Vec<Stmt>,
    pub targets: Vec<Target>,
    pub defs: Vec<CompiledDef>,
    /// Taille totale de trame pour une fonction (params + variables + temporaires).
    pub n_locals: usize,
    /// Emplacements globaux temporaires en plus, pour le code de module.
    pub n_globals_extra: usize,
}

impl Code {
    /// Vrai si le code contient des retombées (EvalExpr/ExecStmt/StoreTarget)
    /// qui lisent les variables locales via self.frames.
    pub fn uses_frames(&self) -> bool {
        !self.exprs.is_empty() || !self.stmts.is_empty() || !self.targets.is_empty()
    }
}

struct LoopCtx {
    continue_target: u32,
    breaks: Vec<usize>,
}

struct Compiler<'a> {
    module_mode: bool,
    base_slots: usize,
    n_temps: usize,
    code: Code,
    loops: Vec<LoopCtx>,
    global_map: &'a HashMap<String, usize>,
}

fn stmt_escapes_flow(s: &Stmt) -> bool {
    match s {
        Stmt::Return(_) | Stmt::Break | Stmt::Continue => true,
        Stmt::If(_, a, b) => a.iter().any(stmt_escapes_flow) || b.iter().any(stmt_escapes_flow),
        Stmt::While(_, b) | Stmt::For(_, _, b) => b.iter().any(stmt_escapes_flow),
        Stmt::Try { body, handlers, finally } => {
            body.iter().any(stmt_escapes_flow)
                || handlers.iter().any(|h| h.body.iter().any(stmt_escapes_flow))
                || finally.as_ref().map(|f| f.iter().any(stmt_escapes_flow)).unwrap_or(false)
        }
        _ => false,
    }
}

impl<'a> Compiler<'a> {
    fn new(module_mode: bool, base_slots: usize, global_map: &'a HashMap<String, usize>) -> Self {
        Compiler {
            module_mode,
            base_slots,
            n_temps: 0,
            code: Code {
                instrs: Vec::new(),
                consts: Vec::new(),
                names: Vec::new(),
                exprs: Vec::new(),
                stmts: Vec::new(),
                targets: Vec::new(),
                defs: Vec::new(),
                n_locals: 0,
                n_globals_extra: 0,
            },
            loops: Vec::new(),
            global_map,
        }
    }

    fn alloc_temp(&mut self) -> u32 {
        let s = self.base_slots + self.n_temps;
        self.n_temps += 1;
        s as u32
    }

    fn push_load_slot(&self, slot: u32, out: &mut Vec<Instr>) {
        if self.module_mode {
            out.push(Instr::LoadGlobal(slot));
        } else {
            out.push(Instr::LoadLocal(slot));
        }
    }

    fn push_store_slot(&self, slot: u32, out: &mut Vec<Instr>) {
        if self.module_mode {
            out.push(Instr::StoreGlobal(slot));
        } else {
            out.push(Instr::StoreLocal(slot));
        }
    }

    fn iter_next_instr(&self, slot: u32, end: u32) -> Instr {
        if self.module_mode {
            Instr::IterNextGlobal(slot, end)
        } else {
            Instr::IterNextLocal(slot, end)
        }
    }

    fn add_const(&mut self, v: Value) -> u32 {
        let idx = self.code.consts.len() as u32;
        self.code.consts.push(v);
        idx
    }

    fn add_name(&mut self, n: &str) -> u32 {
        let idx = self.code.names.len() as u32;
        self.code.names.push(n.to_string());
        idx
    }

    fn emit_expr(&mut self, e: &Expr, out: &mut Vec<Instr>) {
        let start = out.len();
        if !self.try_expr(e, out) {
            out.truncate(start);
            let idx = self.code.exprs.len() as u32;
            self.code.exprs.push(e.clone());
            out.push(Instr::EvalExpr(idx));
        }
    }

    fn try_expr(&mut self, e: &Expr, out: &mut Vec<Instr>) -> bool {
        match e {
            Expr::Int(n) => {
                let c = self.add_const(Value::Int(*n));
                out.push(Instr::Const(c));
            }
            Expr::Float(f) => {
                let c = self.add_const(Value::Float(*f));
                out.push(Instr::Const(c));
            }
            Expr::Str(s) => {
                let c = self.add_const(Value::str(s.clone()));
                out.push(Instr::Const(c));
            }
            Expr::Bool(b) => {
                let c = self.add_const(Value::Bool(*b));
                out.push(Instr::Const(c));
            }
            Expr::None => {
                let c = self.add_const(Value::None);
                out.push(Instr::Const(c));
            }
            Expr::Local(i) => out.push(Instr::LoadLocal(*i as u32)),
            Expr::Global(i) => out.push(Instr::LoadGlobal(*i as u32)),
            Expr::Unary(op, x) => {
                self.emit_expr(x, out);
                out.push(Instr::Un(*op));
            }
            Expr::Binary(op, a, b) => {
                if let (Expr::Global(ga), Expr::Global(gb)) = (a.as_ref(), b.as_ref()) {
                    if ga == gb {
                        out.push(Instr::GlobalSelfBin(*ga as u32, *op));
                        return true;
                    }
                }
                if let Some(ci) = self.const_of(b) {
                    match a.as_ref() {
                        Expr::Local(i) => out.push(Instr::LocalBinConst(*i as u32, *op, ci)),
                        Expr::Global(i) => out.push(Instr::GlobalBinConst(*i as u32, *op, ci)),
                        _ => {
                            self.emit_expr(a, out);
                            out.push(Instr::BinConst(*op, ci));
                        }
                    }
                } else {
                    self.emit_expr(a, out);
                    match b.as_ref() {
                        Expr::Global(i) => out.push(Instr::BinGlobal(*op, *i as u32)),
                        Expr::Local(i) => out.push(Instr::BinLocal(*op, *i as u32)),
                        _ => {
                            self.emit_expr(b, out);
                            out.push(Instr::Bin(*op));
                        }
                    }
                }
            }
            Expr::Compare(first, ops) => {
                if ops.len() != 1 {
                    return false;
                }
                let (op, rhs) = &ops[0];
                let ci = self.const_of(rhs);
                match first.as_ref() {
                    Expr::Local(li) => {
                        if let Some(ci) = ci {
                            out.push(Instr::CmpLocalConst(*li as u32, *op, ci));
                        } else if let Expr::Global(gi) = rhs {
                            out.push(Instr::CmpLocalGlobal(*li as u32, *op, *gi as u32));
                        } else {
                            self.emit_expr(first, out);
                            self.emit_expr(rhs, out);
                            out.push(Instr::Cmp(*op));
                        }
                    }
                    Expr::Global(gi) => {
                        if let Some(ci) = ci {
                            out.push(Instr::CmpGlobalConst(*gi as u32, *op, ci));
                        } else if let Expr::Global(gj) = rhs {
                            out.push(Instr::CmpGlobalGlobal(*gi as u32, *op, *gj as u32));
                        } else {
                            self.emit_expr(first, out);
                            self.emit_expr(rhs, out);
                            out.push(Instr::Cmp(*op));
                        }
                    }
                    _ => {
                        self.emit_expr(first, out);
                        if let Some(ci) = ci {
                            out.push(Instr::CmpConst(*op, ci));
                        } else {
                            self.emit_expr(rhs, out);
                            out.push(Instr::Cmp(*op));
                        }
                    }
                }
            }
            Expr::BoolOp(op, a, b) => {
                self.emit_expr(a, out);
                let jpos = out.len();
                out.push(match op {
                    BoolOp::And => Instr::JumpIfFalseKeep(0),
                    BoolOp::Or => Instr::JumpIfTrueKeep(0),
                });
                out.push(Instr::Pop);
                self.emit_expr(b, out);
                let end = out.len() as u32;
                out[jpos] = match op {
                    BoolOp::And => Instr::JumpIfFalseKeep(end),
                    BoolOp::Or => Instr::JumpIfTrueKeep(end),
                };
            }
            Expr::IfExp { cond, then, otherwise } => {
                self.emit_expr(cond, out);
                let jf = out.len();
                out.push(Instr::JumpIfFalsePop(0));
                self.emit_expr(then, out);
                let jend = out.len();
                out.push(Instr::Jump(0));
                let else_pos = out.len() as u32;
                out[jf] = Instr::JumpIfFalsePop(else_pos);
                self.emit_expr(otherwise, out);
                let end = out.len() as u32;
                out[jend] = Instr::Jump(end);
            }
            Expr::Call { func, args } => {
                if args.len() > 8 || args.iter().any(|a| !matches!(a, Arg::Pos(_))) {
                    return false;
                }
                let argc = args.len() as u16;
                if let Expr::Attr(obj, name) = func.as_ref() {
                    let ni = self.add_name(name);
                    self.emit_expr(obj, out);
                    for a in args {
                        if let Arg::Pos(e) = a {
                            self.emit_expr(e, out);
                        }
                    }
                    out.push(Instr::CallMethod(ni, argc));
                } else if let Expr::Global(g) = func.as_ref() {
                    if let [Arg::Pos(arg)] = args.as_slice() {
                        if let Expr::Binary(op, a, b) = arg {
                            if let (Expr::Local(li), Some(ci)) = (a.as_ref(), self.const_of(b)) {
                                out.push(Instr::CallGlobal1LocalBinOp(*g as u32, *li as u32, *op, ci));
                                return true;
                            }
                        }
                    }
                    // Les arguments purs n'ont pas d'effet de bord : charger la
                    // fonction globale après eux est équivalent et évite un saut.
                    if args.iter().all(|a| matches!(a, Arg::Pos(e) if expr_is_pure(e))) {
                        for a in args {
                            if let Arg::Pos(e) = a {
                                self.emit_expr(e, out);
                            }
                        }
                        out.push(Instr::CallGlobal(*g as u32, argc));
                    } else {
                        self.emit_expr(func, out);
                        for a in args {
                            if let Arg::Pos(e) = a {
                                self.emit_expr(e, out);
                            }
                        }
                        out.push(Instr::Call(argc));
                    }
                } else {
                    self.emit_expr(func, out);
                    for a in args {
                        if let Arg::Pos(e) = a {
                            self.emit_expr(e, out);
                        }
                    }
                    out.push(Instr::Call(argc));
                }
            }
            Expr::Attr(obj, name) => {
                let ni = self.add_name(name);
                self.emit_expr(obj, out);
                out.push(Instr::GetAttr(ni));
            }
            Expr::Index(obj, idx) => {
                self.emit_expr(obj, out);
                self.emit_expr(idx, out);
                out.push(Instr::GetItem);
            }
            Expr::List(items) => {
                for it in items {
                    self.emit_expr(it, out);
                }
                out.push(Instr::BuildList(items.len() as u32));
            }
            Expr::Tuple(items) => {
                for it in items {
                    self.emit_expr(it, out);
                }
                out.push(Instr::BuildTuple(items.len() as u32));
            }
            Expr::Set(items) => {
                for it in items {
                    self.emit_expr(it, out);
                }
                out.push(Instr::BuildSet(items.len() as u32));
            }
            Expr::Dict(pairs) => {
                for (k, v) in pairs {
                    self.emit_expr(k, out);
                    self.emit_expr(v, out);
                }
                out.push(Instr::BuildDict(pairs.len() as u32));
            }
            Expr::ListComp(body, clauses) => {
                self.compile_listcomp(body, clauses, out);
            }
            Expr::Name(_)
            | Expr::Slice(..)
            | Expr::Lambda(..)
            | Expr::DictComp(..)
            | Expr::SetComp(..)
            | Expr::FString(..) => return false,
        }
        true
    }

    fn const_of(&mut self, e: &Expr) -> Option<u32> {
        match e {
            Expr::Int(n) => Some(self.add_const(Value::Int(*n))),
            Expr::Float(f) => Some(self.add_const(Value::Float(*f))),
            Expr::Str(s) => Some(self.add_const(Value::str(s.clone()))),
            Expr::Bool(b) => Some(self.add_const(Value::Bool(*b))),
            Expr::None => Some(self.add_const(Value::None)),
            _ => None,
        }
    }

    /// Émet le test d'une condition et un saut si elle est fausse.
    /// Retourne la position de l'instruction de saut à compléter.
    fn emit_branch_if_false(&mut self, cond: &Expr, out: &mut Vec<Instr>) -> usize {
        if let Expr::Compare(first, ops) = cond {
            if ops.len() == 1 {
                let op = ops[0].0;
                let rhs = &ops[0].1;
                let ci = self.const_of(rhs);
                let pos = out.len();
                match first.as_ref() {
                    Expr::Local(li) => {
                        if let Some(ci) = ci {
                            out.push(Instr::CmpLocalConstJumpIfFalsePop(*li as u32, op, ci, 0));
                            return pos;
                        }
                        if let Expr::Global(gi) = rhs {
                            out.push(Instr::CmpLocalGlobalJumpIfFalsePop(*li as u32, op, *gi as u32, 0));
                            return pos;
                        }
                    }
                    Expr::Global(gi) => {
                        if let Some(ci) = ci {
                            out.push(Instr::CmpGlobalConstJumpIfFalsePop(*gi as u32, op, ci, 0));
                            return pos;
                        }
                        if let Expr::Global(gj) = rhs {
                            out.push(Instr::CmpGlobalGlobalJumpIfFalsePop(*gi as u32, op, *gj as u32, 0));
                            return pos;
                        }
                    }
                    _ => {}
                }
                if let Some(ci) = ci {
                    self.emit_expr(first, out);
                    let pos = out.len();
                    out.push(Instr::CmpConstJumpIfFalsePop(op, ci, 0));
                    return pos;
                }
            }
        }
        self.emit_expr(cond, out);
        let pos = out.len();
        out.push(Instr::JumpIfFalsePop(0));
        pos
    }

    fn patch_jump_false(&self, out: &mut Vec<Instr>, pos: usize, target: u32) {
        out[pos] = match out[pos] {
            Instr::CmpConstJumpIfFalsePop(op, c, _) => Instr::CmpConstJumpIfFalsePop(op, c, target),
            Instr::CmpLocalConstJumpIfFalsePop(l, op, c, _) => Instr::CmpLocalConstJumpIfFalsePop(l, op, c, target),
            Instr::CmpGlobalConstJumpIfFalsePop(g, op, c, _) => Instr::CmpGlobalConstJumpIfFalsePop(g, op, c, target),
            Instr::CmpLocalGlobalJumpIfFalsePop(l, op, g, _) => Instr::CmpLocalGlobalJumpIfFalsePop(l, op, g, target),
            Instr::CmpGlobalGlobalJumpIfFalsePop(g1, op, g2, _) => Instr::CmpGlobalGlobalJumpIfFalsePop(g1, op, g2, target),
            _ => Instr::JumpIfFalsePop(target),
        };
    }

    fn compile_listcomp(&mut self, body: &Expr, clauses: &[Clause], out: &mut Vec<Instr>) {
        let out_slot = self.alloc_temp();
        out.push(Instr::NewList);
        self.push_store_slot(out_slot, out);
        self.compile_clauses(body, clauses, 0, out_slot, out);
        self.push_load_slot(out_slot, out);
    }

    fn compile_clauses(&mut self, body: &Expr, clauses: &[Clause], i: usize, out_slot: u32, out: &mut Vec<Instr>) {
        if i >= clauses.len() {
            self.emit_expr(body, out);
            if self.module_mode {
                out.push(Instr::ListAppendGlobal(out_slot));
            } else {
                out.push(Instr::ListAppendLocal(out_slot));
            }
            return;
        }
        match &clauses[i] {
            Clause::For(t, iter) => {
                self.emit_expr(iter, out);
                out.push(Instr::GetIter);
                let it_slot = self.alloc_temp();
                self.push_store_slot(it_slot, out);
                let loop_start = out.len() as u32;
                let next_pos = out.len();
                self.emit_iter_next(t, it_slot, out);
                self.compile_clauses(body, clauses, i + 1, out_slot, out);
                out.push(Instr::Jump(loop_start));
                let end = out.len() as u32;
                self.patch_iter_next(out, next_pos, it_slot, end);
            }
            Clause::If(cond) => {
                let jf = self.emit_branch_if_false(cond, out);
                self.compile_clauses(body, clauses, i + 1, out_slot, out);
                let end = out.len() as u32;
                self.patch_jump_false(out, jf, end);
            }
        }
    }

    /// Émet IterNext + affectation de la cible (fusionnés si la cible est un emplacement).
    fn emit_iter_next(&mut self, t: &Target, it_slot: u32, out: &mut Vec<Instr>) {
        match t {
            Target::Local(l) => out.push(Instr::IterNextStoreLocal(it_slot, *l as u32, 0)),
            Target::Global(g) => out.push(Instr::IterNextStoreGlobal(it_slot, *g as u32, 0)),
            other => {
                out.push(self.iter_next_instr(it_slot, 0));
                self.emit_store_target(other, out);
            }
        }
    }

    fn patch_iter_next(&self, out: &mut Vec<Instr>, pos: usize, it_slot: u32, end: u32) {
        out[pos] = match out[pos] {
            Instr::IterNextStoreLocal(a, b, _) => Instr::IterNextStoreLocal(a, b, end),
            Instr::IterNextStoreGlobal(a, b, _) => Instr::IterNextStoreGlobal(a, b, end),
            _ => self.iter_next_instr(it_slot, end),
        };
    }

    fn emit_store_target(&mut self, t: &Target, out: &mut Vec<Instr>) {
        match t {
            Target::Local(i) => out.push(Instr::StoreLocal(*i as u32)),
            Target::Global(i) => out.push(Instr::StoreGlobal(*i as u32)),
            other => {
                let idx = self.code.targets.len() as u32;
                self.code.targets.push(other.clone());
                out.push(Instr::StoreTarget(idx));
            }
        }
    }

    fn compile_block(&mut self, stmts: &[Stmt], out: &mut Vec<Instr>) -> bool {
        for s in stmts {
            let start = out.len();
            if self.try_stmt(s, out) {
                continue;
            }
            out.truncate(start);
            if stmt_escapes_flow(s) {
                return false;
            }
            let idx = self.code.stmts.len() as u32;
            self.code.stmts.push(s.clone());
            out.push(Instr::ExecStmt(idx));
        }
        true
    }

    fn try_stmt(&mut self, stmt: &Stmt, out: &mut Vec<Instr>) -> bool {
        match stmt {
            Stmt::Expr(e) => {
                self.emit_expr(e, out);
                out.push(Instr::Pop);
                true
            }
            Stmt::Assign(targets, rhs) => {
                if targets.is_empty() {
                    return false;
                }
                self.emit_expr(rhs, out);
                let last = targets.len() - 1;
                for (k, t) in targets.iter().enumerate() {
                    if k != last {
                        out.push(Instr::Dup);
                    }
                    match t {
                        Target::Local(i) => out.push(Instr::StoreLocal(*i as u32)),
                        Target::Global(i) => out.push(Instr::StoreGlobal(*i as u32)),
                        Target::Index(o, ix) => {
                            self.emit_expr(o, out);
                            self.emit_expr(ix, out);
                            out.push(Instr::SetItem);
                        }
                        other => {
                            let idx = self.code.targets.len() as u32;
                            self.code.targets.push(other.clone());
                            out.push(Instr::StoreTarget(idx));
                        }
                    }
                }
                true
            }
            Stmt::AugAssign(t, op, rhs) => match t {
                Target::Local(i) => {
                    let li = *i as u32;
                    if let Some(ci) = self.const_of(rhs) {
                        out.push(Instr::AugLocalConst(li, *op, ci));
                    } else if expr_is_pure(rhs) {
                        self.emit_expr(rhs, out);
                        out.push(Instr::AugLocal(li, *op));
                    } else {
                        out.push(Instr::LoadLocal(li));
                        self.emit_expr(rhs, out);
                        out.push(Instr::Bin(*op));
                        out.push(Instr::StoreLocal(li));
                    }
                    true
                }
                Target::Global(i) => {
                    let gi = *i as u32;
                    if let Some(ci) = self.const_of(rhs) {
                        out.push(Instr::AugGlobalConst(gi, *op, ci));
                    } else if expr_is_pure(rhs) {
                        self.emit_expr(rhs, out);
                        out.push(Instr::AugGlobal(gi, *op));
                    } else {
                        out.push(Instr::LoadGlobal(gi));
                        self.emit_expr(rhs, out);
                        out.push(Instr::Bin(*op));
                        out.push(Instr::StoreGlobal(gi));
                    }
                    true
                }
                _ => false,
            },
            Stmt::If(cond, body, otherwise) => {
                let jf = self.emit_branch_if_false(cond, out);
                if !self.compile_block(body, out) {
                    return false;
                }
                if otherwise.is_empty() {
                    let end = out.len() as u32;
                    self.patch_jump_false(out, jf, end);
                } else {
                    let jend = out.len();
                    out.push(Instr::Jump(0));
                    let else_pos = out.len() as u32;
                    self.patch_jump_false(out, jf, else_pos);
                    if !self.compile_block(otherwise, out) {
                        return false;
                    }
                    let end = out.len() as u32;
                    out[jend] = Instr::Jump(end);
                }
                true
            }
            Stmt::While(cond, body) => {
                let start = out.len() as u32;
                let jf = self.emit_branch_if_false(cond, out);
                self.loops.push(LoopCtx { continue_target: start, breaks: Vec::new() });
                if !self.compile_block(body, out) {
                    self.loops.pop();
                    return false;
                }
                let ctx = self.loops.pop().unwrap();
                out.push(Instr::Jump(start));
                let end = out.len() as u32;
                self.patch_jump_false(out, jf, end);
                for b in ctx.breaks {
                    out[b] = Instr::Jump(end);
                }
                true
            }
            Stmt::For(t, iter, body) => {
                self.emit_expr(iter, out);
                out.push(Instr::GetIter);
                let it_slot = self.alloc_temp();
                self.push_store_slot(it_slot, out);
                let loop_start = out.len() as u32;
                let next_pos = out.len();
                self.emit_iter_next(t, it_slot, out);
                self.loops.push(LoopCtx { continue_target: loop_start, breaks: Vec::new() });
                if !self.compile_block(body, out) {
                    self.loops.pop();
                    return false;
                }
                let ctx = self.loops.pop().unwrap();
                out.push(Instr::Jump(loop_start));
                let end = out.len() as u32;
                self.patch_iter_next(out, next_pos, it_slot, end);
                for b in ctx.breaks {
                    out[b] = Instr::Jump(end);
                }
                true
            }
            Stmt::Return(e) => {
                match e {
                    Some(Expr::Local(i)) => {
                        out.push(Instr::ReturnLocal(*i as u32));
                        return true;
                    }
                    Some(Expr::Global(i)) => {
                        out.push(Instr::ReturnGlobal(*i as u32));
                        return true;
                    }
                    Some(Expr::Binary(op, a, b)) => {
                        self.emit_expr(a, out);
                        self.emit_expr(b, out);
                        out.push(Instr::ReturnBin(*op));
                        return true;
                    }
                    Some(x) => self.emit_expr(x, out),
                    None => {
                        let c = self.add_const(Value::None);
                        out.push(Instr::Const(c));
                    }
                }
                out.push(Instr::Return);
                true
            }
            Stmt::Break => {
                if let Some(ctx) = self.loops.last_mut() {
                    let pos = out.len();
                    out.push(Instr::Jump(0));
                    ctx.breaks.push(pos);
                    true
                } else {
                    false
                }
            }
            Stmt::Continue => {
                if let Some(ctx) = self.loops.last() {
                    out.push(Instr::Jump(ctx.continue_target));
                    true
                } else {
                    false
                }
            }
            Stmt::Pass => true,
            Stmt::Def(d) => {
                if !self.module_mode {
                    return false;
                }
                let self_slot = self.global_map.get(&d.name).copied();
                match compile_function(d, self_slot) {
                    Some((fcode, int_code)) => {
                        let idx = self.code.defs.len() as u32;
                        self.code.defs.push(CompiledDef {
                            name: d.name.clone(),
                            params: d.params.clone(),
                            decorators: d.decorators.clone(),
                            code: fcode,
                            int_code,
                        });
                        out.push(Instr::Def(idx));
                        true
                    }
                    None => false,
                }
            }
            _ => false,
        }
    }
}

fn compile_function(d: &Def, self_slot: Option<usize>) -> Option<(Rc<Code>, Option<Rc<crate::intvm::IntCode>>)> {
    let empty_map: HashMap<String, usize> = HashMap::new();
    let mut c = Compiler::new(false, d.n_locals, &empty_map);
    let mut instrs = Vec::new();
    if !c.compile_block(&d.body, &mut instrs) {
        return None;
    }
    c.code.instrs = instrs;
    c.code.n_locals = d.n_locals + c.n_temps;
    let int_code = crate::intvm::compile_int_function(&d.name, &d.params, &d.body, self_slot);
    Some((Rc::new(c.code), int_code))
}

pub fn compile_module(stmts: &[Stmt], base_globals: usize, global_map: &HashMap<String, usize>) -> Option<Rc<Code>> {
    let mut c = Compiler::new(true, base_globals, global_map);
    let mut instrs = Vec::new();
    if !c.compile_block(stmts, &mut instrs) {
        return None;
    }
    c.code.instrs = instrs;
    c.code.n_globals_extra = c.n_temps;
    Some(Rc::new(c.code))
}

impl Interpreter {
    pub fn run_vm(&mut self, code: &Rc<Code>, env: &EnvRef) -> Result<Flow, Value> {
        let base = self.vstack.len();
        let res = self.vm_loop(code, env, None);
        self.vstack.truncate(base);
        res
    }

    /// Exécute une fonction compilée dont les variables locales sont déjà
    /// placées sur self.vstack à partir de arg_start (trame sur la pile).
    pub(crate) fn vm_run_stack_frame(&mut self, func: &Rc<crate::value::Function>, code: &Rc<Code>, env: &EnvRef, arg_start: usize) -> Result<Value, Value> {
        self.call_stack.push(func.name.clone());
        let res = self.vm_loop(code, env, Some(arg_start));
        self.call_stack.pop();
        self.vstack.truncate(arg_start);
        match res? {
            Flow::Return(v) => Ok(v),
            _ => Ok(Value::None),
        }
    }

    #[inline(always)]
    fn lget(&self, stack: bool, fbase: usize, i: usize) -> Value {
        if stack {
            self.vstack[fbase + i].clone()
        } else {
            self.frames.last().unwrap()[i].clone()
        }
    }

    #[inline(always)]
    fn lset(&mut self, stack: bool, fbase: usize, i: usize, v: Value) {
        if stack {
            self.vstack[fbase + i] = v;
        } else {
            self.frames.last_mut().unwrap()[i] = v;
        }
    }

    #[inline(always)]
    fn vm_bin(&mut self, op: BinOp, a: Value, b: Value) -> Result<Value, Value> {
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
                BinOp::Mod => {
                    if *y == 0 {
                        return self.err("ErreurDivisionZero", "modulo par zéro");
                    }
                    let r = x.wrapping_rem(*y);
                    let r = if r != 0 && ((r < 0) != (*y < 0)) { r + *y } else { r };
                    return Ok(Value::Int(r));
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
                _ => {}
            }
        }
        self.apply_binop(op, a, b)
    }

    #[inline(always)]
    fn vm_cmp(&mut self, op: CmpOp, a: &Value, b: &Value) -> Result<bool, Value> {
        if let (Value::Int(x), Value::Int(y)) = (a, b) {
            return match op {
                CmpOp::Lt => Ok(x < y),
                CmpOp::Le => Ok(x <= y),
                CmpOp::Gt => Ok(x > y),
                CmpOp::Ge => Ok(x >= y),
                CmpOp::Eq => Ok(x == y),
                CmpOp::NotEq => Ok(x != y),
                _ => self.apply_compare(op, a, b),
            };
        }
        self.apply_compare(op, a, b)
    }

    #[inline(always)]
    fn vm_truthy(&self, v: &Value) -> bool {
        match v {
            Value::Bool(b) => *b,
            Value::Int(n) => *n != 0,
            Value::None => false,
            _ => self.truthy(v),
        }
    }

    #[inline(always)]
    fn vm_fast_call_target(f: &Value, argc: usize) -> Option<(Rc<str>, Rc<Code>, usize)> {
        if let Value::Func(func) = f {
            if func.simple_params {
                if let Some(c2) = &func.code {
                    if !c2.uses_frames() && argc == func.params.len() {
                        return Some((func.name.clone(), c2.clone(), c2.n_locals));
                    }
                }
            }
        }
        None
    }

    pub(crate) fn vm_loop(&mut self, code_in: &Rc<Code>, env_in: &EnvRef, frame: Option<usize>) -> Result<Flow, Value> {
        let (mut stack, mut fbase) = match frame {
            Some(b) => (true, b),
            None => (false, 0),
        };
        let mut code = code_in.clone();
        let mut env = env_in.clone();
        let mut ip = 0usize;
        struct VmCall {
            code: Rc<Code>,
            env: EnvRef,
            ip: usize,
            stack: bool,
            fbase: usize,
        }
        let mut calls: Vec<VmCall> = Vec::new();
        let base_call_depth = self.call_stack.len();
        let res = (|| -> Result<Flow, Value> {
            loop {
                if ip >= code.instrs.len() {
                    let ret = Value::None;
                    if let Some(cf) = calls.pop() {
                        self.vstack.truncate(fbase);
                        self.call_stack.pop();
                        code = cf.code;
                        env = cf.env;
                        ip = cf.ip;
                        stack = cf.stack;
                        fbase = cf.fbase;
                        self.vstack.push(ret);
                        continue;
                    }
                    return Ok(Flow::Normal);
                }
                let instr = code.instrs[ip];
                match instr {
                Instr::Const(i) => {
                    self.vstack.push(code.consts[i as usize].clone());
                    ip += 1;
                }
                Instr::LoadLocal(i) => {
                    let v = self.lget(stack, fbase, i as usize);
                    self.vstack.push(v);
                    ip += 1;
                }
                Instr::StoreLocal(i) => {
                    let v = self.vstack.pop().unwrap();
                    self.lset(stack, fbase, i as usize, v);
                    ip += 1;
                }
                Instr::LoadGlobal(i) => {
                    let v = self.gslots[i as usize].clone();
                    self.vstack.push(v);
                    ip += 1;
                }
                Instr::StoreGlobal(i) => {
                    let v = self.vstack.pop().unwrap();
                    self.gslots[i as usize] = v;
                    ip += 1;
                }
                Instr::Pop => {
                    self.vstack.pop();
                    ip += 1;
                }
                Instr::Dup => {
                    let v = self.vstack.last().unwrap().clone();
                    self.vstack.push(v);
                    ip += 1;
                }
                Instr::Bin(op) => {
                    let b = self.vstack.pop().unwrap();
                    let a = self.vstack.pop().unwrap();
                    let r = self.vm_bin(op, a, b)?;
                    self.vstack.push(r);
                    ip += 1;
                }
                Instr::BinConst(op, ci) => {
                    let a = self.vstack.pop().unwrap();
                    let b = code.consts[ci as usize].clone();
                    let r = self.vm_bin(op, a, b)?;
                    self.vstack.push(r);
                    ip += 1;
                }
                Instr::BinGlobal(op, gi) => {
                    let a = self.vstack.pop().unwrap();
                    let vi = gi as usize;
                    let b = self.gslots[vi].clone();
                    let r = self.vm_bin(op, a, b)?;
                    self.vstack.push(r);
                    ip += 1;
                }
                Instr::BinLocal(op, li) => {
                    let a = self.vstack.pop().unwrap();
                    let b = self.lget(stack, fbase, li as usize);
                    let r = self.vm_bin(op, a, b)?;
                    self.vstack.push(r);
                    ip += 1;
                }
                Instr::LocalBinConst(li, op, ci) => {
                    let a = self.lget(stack, fbase, li as usize);
                    let b = code.consts[ci as usize].clone();
                    let r = self.vm_bin(op, a, b)?;
                    self.vstack.push(r);
                    ip += 1;
                }
                Instr::GlobalBinConst(gi, op, ci) => {
                    let a = self.gslots[gi as usize].clone();
                    let b = code.consts[ci as usize].clone();
                    let r = self.vm_bin(op, a, b)?;
                    self.vstack.push(r);
                    ip += 1;
                }
                Instr::GlobalSelfBin(gi, op) => {
                    let a = self.gslots[gi as usize].clone();
                    let b = a.clone();
                    let r = self.vm_bin(op, a, b)?;
                    self.vstack.push(r);
                    ip += 1;
                }
                Instr::AugGlobalConst(gi, op, ci) => {
                    let a = self.gslots[gi as usize].clone();
                    let b = code.consts[ci as usize].clone();
                    let r = self.vm_bin(op, a, b)?;
                    self.gslots[gi as usize] = r;
                    ip += 1;
                }
                Instr::AugLocalConst(li, op, ci) => {
                    let a = self.lget(stack, fbase, li as usize);
                    let b = code.consts[ci as usize].clone();
                    let r = self.vm_bin(op, a, b)?;
                    self.lset(stack, fbase, li as usize, r);
                    ip += 1;
                }
                Instr::AugGlobal(gi, op) => {
                    let b = self.vstack.pop().unwrap();
                    let a = self.gslots[gi as usize].clone();
                    let r = self.vm_bin(op, a, b)?;
                    self.gslots[gi as usize] = r;
                    ip += 1;
                }
                Instr::AugLocal(li, op) => {
                    let b = self.vstack.pop().unwrap();
                    let a = self.lget(stack, fbase, li as usize);
                    let r = self.vm_bin(op, a, b)?;
                    self.lset(stack, fbase, li as usize, r);
                    ip += 1;
                }
                Instr::Un(op) => {
                    let a = self.vstack.pop().unwrap();
                    let r = self.apply_unary(op, a)?;
                    self.vstack.push(r);
                    ip += 1;
                }
                Instr::Cmp(op) => {
                    let b = self.vstack.pop().unwrap();
                    let a = self.vstack.pop().unwrap();
                    let r = self.vm_cmp(op, &a, &b)?;
                    self.vstack.push(Value::Bool(r));
                    ip += 1;
                }
                Instr::CmpConst(op, ci) => {
                    let a = self.vstack.pop().unwrap();
                    let b = code.consts[ci as usize].clone();
                    let r = self.vm_cmp(op, &a, &b)?;
                    self.vstack.push(Value::Bool(r));
                    ip += 1;
                }
                Instr::CmpConstJumpIfFalsePop(op, ci, target) => {
                    let a = self.vstack.pop().unwrap();
                    let b = code.consts[ci as usize].clone();
                    let r = self.vm_cmp(op, &a, &b)?;
                    if r {
                        ip += 1;
                    } else {
                        ip = target as usize;
                    }
                }
                Instr::CmpLocalConst(li, op, ci) => {
                    let a = self.lget(stack, fbase, li as usize);
                    let b = code.consts[ci as usize].clone();
                    let r = self.vm_cmp(op, &a, &b)?;
                    self.vstack.push(Value::Bool(r));
                    ip += 1;
                }
                Instr::CmpGlobalConst(gi, op, ci) => {
                    let a = self.gslots[gi as usize].clone();
                    let b = code.consts[ci as usize].clone();
                    let r = self.vm_cmp(op, &a, &b)?;
                    self.vstack.push(Value::Bool(r));
                    ip += 1;
                }
                Instr::CmpLocalGlobal(li, op, gi) => {
                    let a = self.lget(stack, fbase, li as usize);
                    let b = self.gslots[gi as usize].clone();
                    let r = self.vm_cmp(op, &a, &b)?;
                    self.vstack.push(Value::Bool(r));
                    ip += 1;
                }
                Instr::CmpGlobalGlobal(g1, op, g2) => {
                    let a = self.gslots[g1 as usize].clone();
                    let b = self.gslots[g2 as usize].clone();
                    let r = self.vm_cmp(op, &a, &b)?;
                    self.vstack.push(Value::Bool(r));
                    ip += 1;
                }
                Instr::CmpLocalConstJumpIfFalsePop(li, op, ci, target) => {
                    let a = self.lget(stack, fbase, li as usize);
                    let b = code.consts[ci as usize].clone();
                    let r = self.vm_cmp(op, &a, &b)?;
                    if r {
                        ip += 1;
                    } else {
                        ip = target as usize;
                    }
                }
                Instr::CmpGlobalConstJumpIfFalsePop(gi, op, ci, target) => {
                    let a = self.gslots[gi as usize].clone();
                    let b = code.consts[ci as usize].clone();
                    let r = self.vm_cmp(op, &a, &b)?;
                    if r {
                        ip += 1;
                    } else {
                        ip = target as usize;
                    }
                }
                Instr::CmpLocalGlobalJumpIfFalsePop(li, op, gi, target) => {
                    let a = self.lget(stack, fbase, li as usize);
                    let b = self.gslots[gi as usize].clone();
                    let r = self.vm_cmp(op, &a, &b)?;
                    if r {
                        ip += 1;
                    } else {
                        ip = target as usize;
                    }
                }
                Instr::CmpGlobalGlobalJumpIfFalsePop(g1, op, g2, target) => {
                    let a = self.gslots[g1 as usize].clone();
                    let b = self.gslots[g2 as usize].clone();
                    let r = self.vm_cmp(op, &a, &b)?;
                    if r {
                        ip += 1;
                    } else {
                        ip = target as usize;
                    }
                }
                Instr::Jump(a) => {
                    ip = a as usize;
                }
                Instr::JumpIfFalsePop(a) => {
                    let v = self.vstack.pop().unwrap();
                    if !self.vm_truthy(&v) {
                        ip = a as usize;
                    } else {
                        ip += 1;
                    }
                }
                Instr::JumpIfFalseKeep(a) => {
                    let v = self.vstack.last().unwrap();
                    if !self.vm_truthy(v) {
                        ip = a as usize;
                    } else {
                        ip += 1;
                    }
                }
                Instr::JumpIfTrueKeep(a) => {
                    let v = self.vstack.last().unwrap();
                    if self.vm_truthy(v) {
                        ip = a as usize;
                    } else {
                        ip += 1;
                    }
                }
                Instr::Call(argc) => {
                    let n = argc as usize;
                    let fpos = self.vstack.len() - n - 1;
                    let f = self.vstack[fpos].clone();
                    if let Some((name, c2, nloc)) = Self::vm_fast_call_target(&f, n) {
                        if self.call_stack.len() >= self.recursion_limit {
                            return self.err("ErreurRecursion", "profondeur maximale d'appels dépassée");
                        }
                        self.vstack.remove(fpos);
                        for _ in n..nloc {
                            self.vstack.push(Value::None);
                        }
                        calls.push(VmCall { code: code.clone(), env: env.clone(), ip: ip + 1, stack, fbase });
                        self.call_stack.push(name);
                        code = c2;
                        ip = 0;
                        stack = true;
                        fbase = fpos;
                        continue;
                    }
                    let mut buf: [Value; 8] = std::array::from_fn(|_| Value::None);
                    for k in (0..n).rev() {
                        buf[k] = self.vstack.pop().unwrap();
                    }
                    let _ = self.vstack.pop().unwrap();
                    let res = self.call_value_with_args(&f, &buf[..n])?;
                    self.vstack.push(res);
                    ip += 1;
                }
                Instr::CallGlobal(g, argc) => {
                    let n = argc as usize;
                    if let Value::Func(func) = &self.gslots[g as usize] {
                        if let Some(ic) = &func.int_fn {
                            if n == func.params.len() && self.vstack.len() >= n && self.vstack[self.vstack.len() - n..].iter().all(|v| matches!(v, Value::Int(_))) {
                                let start = self.vstack.len() - n;
                                let mut int_args: Vec<i64> = Vec::with_capacity(n);
                                for v in &self.vstack[start..] {
                                    if let Value::Int(x) = v {
                                        int_args.push(*x);
                                    }
                                }
                                let ic = ic.clone();
                                self.vstack.truncate(start);
                                let r = crate::intvm::run(self, &ic, &int_args)?;
                                self.vstack.push(Value::Int(r));
                                ip += 1;
                                continue;
                            }
                        }
                    }
                    if let Some((name, c2, nloc)) = Self::vm_fast_call_target(&self.gslots[g as usize], n) {
                        if self.call_stack.len() >= self.recursion_limit {
                            return self.err("ErreurRecursion", "profondeur maximale d'appels dépassée");
                        }
                        let arg_start = self.vstack.len() - n;
                        for _ in n..nloc {
                            self.vstack.push(Value::None);
                        }
                        calls.push(VmCall { code: code.clone(), env: env.clone(), ip: ip + 1, stack, fbase });
                        self.call_stack.push(name);
                        code = c2;
                        ip = 0;
                        stack = true;
                        fbase = arg_start;
                        continue;
                    }
                    let f = self.gslots[g as usize].clone();
                    let mut buf: [Value; 8] = std::array::from_fn(|_| Value::None);
                    for k in (0..n).rev() {
                        buf[k] = self.vstack.pop().unwrap();
                    }
                    let res = self.call_value_with_args(&f, &buf[..n])?;
                    self.vstack.push(res);
                    ip += 1;
                }
                Instr::CallGlobal1LocalBinOp(g, li, op, ci) => {
                    let a = self.lget(stack, fbase, li as usize);
                    let b = code.consts[ci as usize].clone();
                    let arg = self.vm_bin(op, a, b)?;
                    if let (Value::Int(n), Value::Func(func)) = (&arg, &self.gslots[g as usize]) {
                        if func.params.len() == 1 {
                            if let Some(ic) = &func.int_fn {
                                let n = *n;
                                let ic = ic.clone();
                                let r = crate::intvm::run(self, &ic, &[n])?;
                                self.vstack.push(Value::Int(r));
                                ip += 1;
                                continue;
                            }
                        }
                    }
                    if let Some((name, c2, nloc)) = Self::vm_fast_call_target(&self.gslots[g as usize], 1) {
                        if self.call_stack.len() >= self.recursion_limit {
                            return self.err("ErreurRecursion", "profondeur maximale d'appels dépassée");
                        }
                        let arg_start = self.vstack.len();
                        self.vstack.push(arg);
                        for _ in 1..nloc {
                            self.vstack.push(Value::None);
                        }
                        calls.push(VmCall { code: code.clone(), env: env.clone(), ip: ip + 1, stack, fbase });
                        self.call_stack.push(name);
                        code = c2;
                        ip = 0;
                        stack = true;
                        fbase = arg_start;
                        continue;
                    }
                    let f = self.gslots[g as usize].clone();
                    let res = self.call_value_with_args(&f, &[arg])?;
                    self.vstack.push(res);
                    ip += 1;
                }
                Instr::CallMethod(ni, argc) => {
                    let n = argc as usize;
                    let mut args = Vec::with_capacity(n);
                    for _ in 0..n {
                        args.push(self.vstack.pop().unwrap());
                    }
                    args.reverse();
                    let recv = self.vstack.pop().unwrap();
                    let name = code.names[ni as usize].as_str();
                    let res = match &recv {
                        Value::Str(_) | Value::List(_) | Value::Dict(_) | Value::Set(_) | Value::File(_) | Value::Image(_) | Value::Regex(_) => {
                            self.call_method(&recv, name, args, Vec::new())?
                        }
                        _ => {
                            let f = self.get_attr(&recv, name)?;
                            self.call_value(&f, args, Vec::new())?
                        }
                    };
                    self.vstack.push(res);
                    ip += 1;
                }
                Instr::GetAttr(ni) => {
                    let obj = self.vstack.pop().unwrap();
                    let r = self.get_attr(&obj, &code.names[ni as usize])?;
                    self.vstack.push(r);
                    ip += 1;
                }
                Instr::GetItem => {
                    let idx = self.vstack.pop().unwrap();
                    let obj = self.vstack.pop().unwrap();
                    if let (Value::List(l), Value::Int(i)) = (&obj, &idx) {
                        let b = l.borrow();
                        let len = b.len() as i64;
                        let ii = if *i < 0 { *i + len } else { *i };
                        if ii >= 0 && ii < len {
                            let v = b[ii as usize].clone();
                            drop(b);
                            self.vstack.push(v);
                            ip += 1;
                            continue;
                        }
                    }
                    let r = self.get_index(&obj, &idx)?;
                    self.vstack.push(r);
                    ip += 1;
                }
                Instr::SetItem => {
                    let idx = self.vstack.pop().unwrap();
                    let obj = self.vstack.pop().unwrap();
                    let val = self.vstack.pop().unwrap();
                    if let (Value::List(l), Value::Int(i)) = (&obj, &idx) {
                        let mut b = l.borrow_mut();
                        let len = b.len() as i64;
                        let ii = if *i < 0 { *i + len } else { *i };
                        if ii >= 0 && ii < len {
                            b[ii as usize] = val;
                            ip += 1;
                            continue;
                        }
                    }
                    self.set_index(&obj, &idx, val)?;
                    ip += 1;
                }
                Instr::BuildList(n) => {
                    let count = n as usize;
                    let start = self.vstack.len() - count;
                    let items = self.vstack.split_off(start);
                    self.vstack.push(list_val(items));
                    ip += 1;
                }
                Instr::BuildTuple(n) => {
                    let count = n as usize;
                    let start = self.vstack.len() - count;
                    let items = self.vstack.split_off(start);
                    self.vstack.push(tuple_val(items));
                    ip += 1;
                }
                Instr::BuildSet(n) => {
                    let count = n as usize;
                    let start = self.vstack.len() - count;
                    let items = self.vstack.split_off(start);
                    let d = dict_rc();
                    for v in items {
                        if !d.borrow_mut().get_or_insert_empty(v.clone()) {
                            return self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", v.type_name()));
                        }
                    }
                    self.vstack.push(Value::Set(d));
                    ip += 1;
                }
                Instr::BuildDict(n) => {
                    let count = n as usize;
                    let start = self.vstack.len() - 2 * count;
                    let vals = self.vstack.split_off(start);
                    let d = dict_rc();
                    let mut k = 0;
                    while k + 1 < vals.len() {
                        if !d.borrow_mut().insert(vals[k].clone(), vals[k + 1].clone()) {
                            return self.err("ErreurType", format!("l'objet de type « {} » n'est pas hachable", vals[k].type_name()));
                        }
                        k += 2;
                    }
                    self.vstack.push(Value::Dict(d));
                    ip += 1;
                }
                Instr::NewList => {
                    self.vstack.push(list_val(Vec::new()));
                    ip += 1;
                }
                Instr::ListAppend => {
                    let val = self.vstack.pop().unwrap();
                    let list = self.vstack.pop().unwrap();
                    match list {
                        Value::List(l) => l.borrow_mut().push(val),
                        other => return self.err("ErreurType", format!("impossible d'ajouter à un objet de type « {} »", other.type_name())),
                    }
                    ip += 1;
                }
                Instr::ListAppendGlobal(slot) => {
                    let val = self.vstack.pop().unwrap();
                    let l = match &self.gslots[slot as usize] {
                        Value::List(l) => l.clone(),
                        other => return self.err("ErreurType", format!("impossible d'ajouter à un objet de type « {} »", other.type_name())),
                    };
                    l.borrow_mut().push(val);
                    ip += 1;
                }
                Instr::ListAppendLocal(slot) => {
                    let val = self.vstack.pop().unwrap();
                    let l = match if stack {
                        &self.vstack[fbase + slot as usize]
                    } else {
                        &self.frames.last().unwrap()[slot as usize]
                    } {
                        Value::List(l) => l.clone(),
                        other => return self.err("ErreurType", format!("impossible d'ajouter à un objet de type « {} »", other.type_name())),
                    };
                    l.borrow_mut().push(val);
                    ip += 1;
                }
                Instr::GetIter => {
                    let v = self.vstack.pop().unwrap();
                    let it = self.as_iterator(&v)?;
                    self.vstack.push(Value::Iter(it));
                    ip += 1;
                }
                Instr::IterNextLocal(slot, end) => {
                    let slot = slot as usize;
                    let it_val = if stack {
                        std::mem::replace(&mut self.vstack[fbase + slot], Value::None)
                    } else {
                        std::mem::replace(&mut self.frames.last_mut().unwrap()[slot], Value::None)
                    };
                    let next = match &it_val {
                        Value::Iter(rc) => {
                            let mut b = rc.borrow_mut();
                            match &mut *b {
                                IterState::Range { cur, stop, step } => {
                                    let c = *cur;
                                    if (*step > 0 && c >= *stop) || (*step < 0 && c <= *stop) || *step == 0 {
                                        None
                                    } else {
                                        match c.checked_add(*step) {
                                            Some(n) => {
                                                *cur = n;
                                                Some(Value::Int(c))
                                            }
                                            None => {
                                                *cur = *stop;
                                                Some(Value::Int(c))
                                            }
                                        }
                                    }
                                }
                                IterState::ListRef { list, idx } => {
                                    let lb = list.borrow();
                                    if *idx < lb.len() {
                                        let v = lb[*idx].clone();
                                        drop(lb);
                                        *idx += 1;
                                        Some(v)
                                    } else {
                                        None
                                    }
                                }
                                other => self.iter_next(other)?,
                            }
                        }
                        _ => {
                            self.lset(stack, fbase, slot, it_val);
                            return self.err("ErreurType", "itérateur invalide");
                        }
                    };
                    match next {
                        Some(v) => {
                            self.lset(stack, fbase, slot, it_val);
                            self.vstack.push(v);
                            ip += 1;
                        }
                        None => ip = end as usize,
                    }
                }
                Instr::IterNextStoreGlobal(is, tg, end) => {
                    let is = is as usize;
                    let it_val = std::mem::replace(&mut self.gslots[is], Value::None);
                    let next = match &it_val {
                        Value::Iter(rc) => {
                            let mut b = rc.borrow_mut();
                            match &mut *b {
                                IterState::Range { cur, stop, step } => {
                                    let c = *cur;
                                    if (*step > 0 && c >= *stop) || (*step < 0 && c <= *stop) || *step == 0 {
                                        None
                                    } else {
                                        match c.checked_add(*step) {
                                            Some(n) => {
                                                *cur = n;
                                                Some(Value::Int(c))
                                            }
                                            None => {
                                                *cur = *stop;
                                                Some(Value::Int(c))
                                            }
                                        }
                                    }
                                }
                                IterState::ListRef { list, idx } => {
                                    let lb = list.borrow();
                                    if *idx < lb.len() {
                                        let v = lb[*idx].clone();
                                        drop(lb);
                                        *idx += 1;
                                        Some(v)
                                    } else {
                                        None
                                    }
                                }
                                other => self.iter_next(other)?,
                            }
                        }
                        _ => {
                            self.gslots[is] = it_val;
                            return self.err("ErreurType", "itérateur invalide");
                        }
                    };
                    match next {
                        Some(v) => {
                            self.gslots[is] = it_val;
                            self.gslots[tg as usize] = v;
                            ip += 1;
                        }
                        None => ip = end as usize,
                    }
                }
                Instr::IterNextStoreLocal(is, tg, end) => {
                    let is = is as usize;
                    let it_val = if stack {
                        std::mem::replace(&mut self.vstack[fbase + is], Value::None)
                    } else {
                        std::mem::replace(&mut self.frames.last_mut().unwrap()[is], Value::None)
                    };
                    let next = match &it_val {
                        Value::Iter(rc) => {
                            let mut b = rc.borrow_mut();
                            match &mut *b {
                                IterState::Range { cur, stop, step } => {
                                    let c = *cur;
                                    if (*step > 0 && c >= *stop) || (*step < 0 && c <= *stop) || *step == 0 {
                                        None
                                    } else {
                                        match c.checked_add(*step) {
                                            Some(n) => {
                                                *cur = n;
                                                Some(Value::Int(c))
                                            }
                                            None => {
                                                *cur = *stop;
                                                Some(Value::Int(c))
                                            }
                                        }
                                    }
                                }
                                IterState::ListRef { list, idx } => {
                                    let lb = list.borrow();
                                    if *idx < lb.len() {
                                        let v = lb[*idx].clone();
                                        drop(lb);
                                        *idx += 1;
                                        Some(v)
                                    } else {
                                        None
                                    }
                                }
                                other => self.iter_next(other)?,
                            }
                        }
                        _ => {
                            self.lset(stack, fbase, is, it_val);
                            return self.err("ErreurType", "itérateur invalide");
                        }
                    };
                    match next {
                        Some(v) => {
                            self.lset(stack, fbase, is, it_val);
                            self.lset(stack, fbase, tg as usize, v);
                            ip += 1;
                        }
                        None => ip = end as usize,
                    }
                }
                Instr::IterNextGlobal(slot, end) => {
                    let slot = slot as usize;
                    let it_val = std::mem::replace(&mut self.gslots[slot], Value::None);
                    let next = match &it_val {
                        Value::Iter(rc) => {
                            let mut b = rc.borrow_mut();
                            match &mut *b {
                                IterState::Range { cur, stop, step } => {
                                    let c = *cur;
                                    if (*step > 0 && c >= *stop) || (*step < 0 && c <= *stop) || *step == 0 {
                                        None
                                    } else {
                                        match c.checked_add(*step) {
                                            Some(n) => {
                                                *cur = n;
                                                Some(Value::Int(c))
                                            }
                                            None => {
                                                *cur = *stop;
                                                Some(Value::Int(c))
                                            }
                                        }
                                    }
                                }
                                IterState::ListRef { list, idx } => {
                                    let lb = list.borrow();
                                    if *idx < lb.len() {
                                        let v = lb[*idx].clone();
                                        drop(lb);
                                        *idx += 1;
                                        Some(v)
                                    } else {
                                        None
                                    }
                                }
                                other => self.iter_next(other)?,
                            }
                        }
                        _ => {
                            self.gslots[slot] = it_val;
                            return self.err("ErreurType", "itérateur invalide");
                        }
                    };
                    match next {
                        Some(v) => {
                            self.gslots[slot] = it_val;
                            self.vstack.push(v);
                            ip += 1;
                        }
                        None => ip = end as usize,
                    }
                }
                Instr::Def(idx) => {
                    let d = &code.defs[idx as usize];
                    let f = Rc::new(crate::value::Function {
                        name: Rc::from(d.name.as_str()),
                        params: Rc::new(d.params.clone()),
                        body: Some(Rc::new(Vec::new())),
                        lambda_expr: None,
                        closure: env.clone(),
                        n_locals: d.code.n_locals,
                        is_fast: true,
                        simple_params: d.params.iter().all(|p| p.kind == ParamKind::Normal && p.default.is_none()),
                        code: Some(d.code.clone()),
                        int_fn: d.int_code.clone(),
                    });
                    let mut val = Value::Func(f);
                    for dec in d.decorators.iter().rev() {
                        let dv = self.eval(dec, &env)?;
                        val = self.call_value(&dv, vec![val], Vec::new())?;
                    }
                    self.set_binding(&env, &d.name, val);
                    ip += 1;
                }
                Instr::EvalExpr(i) => {
                    let v = self.eval(&code.exprs[i as usize], &env)?;
                    self.vstack.push(v);
                    ip += 1;
                }
                Instr::ExecStmt(i) => match self.exec_stmt(&code.stmts[i as usize], &env)? {
                    Flow::Normal => ip += 1,
                    other => return Ok(other),
                },
                Instr::StoreTarget(i) => {
                    let v = self.vstack.pop().unwrap();
                    self.assign_target(&code.targets[i as usize], v, &env)?;
                    ip += 1;
                }
                Instr::Return => {
                    let v = self.vstack.pop().unwrap();
                    if let Some(cf) = calls.pop() {
                        self.vstack.truncate(fbase);
                        self.call_stack.pop();
                        code = cf.code;
                        env = cf.env;
                        ip = cf.ip;
                        stack = cf.stack;
                        fbase = cf.fbase;
                        self.vstack.push(v);
                        continue;
                    }
                    return Ok(Flow::Return(v));
                }
                Instr::ReturnLocal(li) => {
                    let v = self.lget(stack, fbase, li as usize);
                    if let Some(cf) = calls.pop() {
                        self.vstack.truncate(fbase);
                        self.call_stack.pop();
                        code = cf.code;
                        env = cf.env;
                        ip = cf.ip;
                        stack = cf.stack;
                        fbase = cf.fbase;
                        self.vstack.push(v);
                        continue;
                    }
                    return Ok(Flow::Return(v));
                }
                Instr::ReturnGlobal(gi) => {
                    let v = self.gslots[gi as usize].clone();
                    if let Some(cf) = calls.pop() {
                        self.vstack.truncate(fbase);
                        self.call_stack.pop();
                        code = cf.code;
                        env = cf.env;
                        ip = cf.ip;
                        stack = cf.stack;
                        fbase = cf.fbase;
                        self.vstack.push(v);
                        continue;
                    }
                    return Ok(Flow::Return(v));
                }
                Instr::ReturnBin(op) => {
                    let b = self.vstack.pop().unwrap();
                    let a = self.vstack.pop().unwrap();
                    let v = self.vm_bin(op, a, b)?;
                    if let Some(cf) = calls.pop() {
                        self.vstack.truncate(fbase);
                        self.call_stack.pop();
                        code = cf.code;
                        env = cf.env;
                        ip = cf.ip;
                        stack = cf.stack;
                        fbase = cf.fbase;
                        self.vstack.push(v);
                        continue;
                    }
                    return Ok(Flow::Return(v));
                }
                }
            }
        })();
        self.call_stack.truncate(base_call_depth);
        res
    }
}
