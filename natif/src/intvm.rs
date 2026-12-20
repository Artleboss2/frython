//! Palier rapide pour les fonctions numériques pures (entiers 64 bits non encapsulés).
//!
//! Une fonction composée uniquement de `si`/`sinon`, `retourner`, d'opérations
//! entières, de comparaisons et d'appels récursifs à elle-même est compilée en
//! instructions entières. Elle s'exécute alors sans `Value`, sans compteur de
//! références et avec des trames sur pile, ce qui accélère fortement les
//! fonctions récursives comme fibonacci ou factorielle. Tout autre fonction
//! garde le chemin normal de la machine virtuelle.

use crate::ast::{BinOp, CmpOp, Clause, Expr, Param, ParamKind, Stmt, Target, UnOp};
use crate::interp::Interpreter;
use crate::value::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
pub enum IntInstr {
    Const(i64),
    LoadLocal(u32),
    StoreLocal(u32),
    AugLocalConst(u32, BinOp, i64),
    AugLocalStack(u32, BinOp),
    LocalSelfBin(u32, BinOp),
    BinLocalLocal(BinOp, u32, u32),
    BinConst(BinOp, i64),
    Neg,
    Pop,
    Bin(BinOp),
    Cmp(CmpOp),
    JumpIfFalse(u32),
    Jump(u32),
    CmpLocalConstJumpIfFalse(u32, CmpOp, i64, u32),
    CallSelf(u16),
    CallSelfLocalBinConst(u32, BinOp, i64),
    CallGlobal1Int(u32),
    ReturnLocal(u32),
    ReturnConst(i64),
    ReturnBin(BinOp),
    Return,
}

pub struct IntCode {
    pub name: Rc<str>,
    pub n_params: usize,
    pub instrs: Vec<IntInstr>,
    /// Vrai pour les fonctions pures à un argument : leurs résultats sont
    /// mémorisés (aucun effet de bord, opérations entières déterministes).
    pub memoizable: bool,
    pub memo: RefCell<HashMap<i64, i64>>,
}

pub struct IntScript {
    pub code: Rc<IntCode>,
    /// Emplacement global réel de chaque variable dense du script.
    pub global_slots: Vec<u32>,
    /// Variables lues avant toute affectation définitive : elles doivent déjà
    /// contenir un entier au démarrage.
    pub initial_int_slots: Vec<u32>,
}

struct Builder {
    self_slot: usize,
    n_params: usize,
    instrs: Vec<IntInstr>,
}

fn is_int_bin(op: BinOp) -> bool {
    matches!(
        op,
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::FloorDiv | BinOp::Mod | BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor
    )
}

fn is_int_cmp(op: CmpOp) -> bool {
    matches!(op, CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge | CmpOp::Eq | CmpOp::NotEq)
}

fn block_always_returns(stmts: &[Stmt]) -> bool {
    for s in stmts {
        match s {
            Stmt::Return(_) => return true,
            Stmt::If(_, body, otherwise) => {
                if !otherwise.is_empty() && block_always_returns(body) && block_always_returns(otherwise) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

impl Builder {
    fn const_int(e: &Expr) -> Option<i64> {
        match e {
            Expr::Int(n) => Some(*n),
            Expr::Unary(UnOp::Neg, x) => Self::const_int(x).and_then(|v| v.checked_neg()),
            Expr::Unary(UnOp::Pos, x) => Self::const_int(x),
            _ => None,
        }
    }

    fn emit_expr(&mut self, e: &Expr) -> bool {
        match e {
            Expr::Int(n) => {
                self.instrs.push(IntInstr::Const(*n));
                true
            }
            Expr::Local(i) if (*i as usize) < self.n_params => {
                self.instrs.push(IntInstr::LoadLocal(*i as u32));
                true
            }
            Expr::Unary(UnOp::Neg, x) => {
                if !self.emit_expr(x) {
                    return false;
                }
                self.instrs.push(IntInstr::Neg);
                true
            }
            Expr::Unary(UnOp::Pos, x) => self.emit_expr(x),
            Expr::Binary(op, a, b) if is_int_bin(*op) => {
                if !self.emit_expr(a) || !self.emit_expr(b) {
                    return false;
                }
                self.instrs.push(IntInstr::Bin(*op));
                true
            }
            Expr::Compare(first, ops) if ops.len() == 1 && is_int_cmp(ops[0].0) => {
                if !self.emit_expr(first) || !self.emit_expr(&ops[0].1) {
                    return false;
                }
                self.instrs.push(IntInstr::Cmp(ops[0].0));
                true
            }
            Expr::Call { func, args } => {
                let Expr::Global(g) = func.as_ref() else { return false };
                if *g != self.self_slot || args.len() != self.n_params || args.len() > 8 {
                    return false;
                }
                if args.iter().any(|a| !matches!(a, crate::ast::Arg::Pos(_))) {
                    return false;
                }
                if let [crate::ast::Arg::Pos(arg)] = args.as_slice() {
                    if let Expr::Binary(op, a, b) = arg {
                        if is_int_bin(*op) {
                            if let (Expr::Local(li), Some(c)) = (a.as_ref(), Self::const_int(b)) {
                                if (*li as usize) < self.n_params {
                                    self.instrs.push(IntInstr::CallSelfLocalBinConst(*li as u32, *op, c));
                                    return true;
                                }
                            }
                        }
                    }
                }
                for a in args {
                    if let crate::ast::Arg::Pos(x) = a {
                        if !self.emit_expr(x) {
                            return false;
                        }
                    }
                }
                self.instrs.push(IntInstr::CallSelf(args.len() as u16));
                true
            }
            _ => false,
        }
    }

    fn emit_jump_if_false(&mut self, cond: &Expr) -> Option<usize> {
        if let Expr::Compare(first, ops) = cond {
            if ops.len() == 1 && is_int_cmp(ops[0].0) {
                if let (Expr::Local(li), Some(c)) = (first.as_ref(), Self::const_int(&ops[0].1)) {
                    if (*li as usize) < self.n_params {
                        let pos = self.instrs.len();
                        self.instrs.push(IntInstr::CmpLocalConstJumpIfFalse(*li as u32, ops[0].0, c, 0));
                        return Some(pos);
                    }
                }
            }
        }
        if !self.emit_expr(cond) {
            return None;
        }
        let pos = self.instrs.len();
        self.instrs.push(IntInstr::JumpIfFalse(0));
        Some(pos)
    }

    fn patch_jump(&mut self, pos: usize, target: u32) {
        match &mut self.instrs[pos] {
            IntInstr::JumpIfFalse(t) | IntInstr::CmpLocalConstJumpIfFalse(_, _, _, t) => *t = target,
            _ => {}
        }
    }

    fn compile_block(&mut self, stmts: &[Stmt]) -> bool {
        for s in stmts {
            if !self.compile_stmt(s) {
                return false;
            }
        }
        true
    }

    fn compile_stmt(&mut self, s: &Stmt) -> bool {
        match s {
            Stmt::Pass => true,
            Stmt::Return(e) => {
                let Some(e) = e else { return false };
                match e {
                    Expr::Local(i) if (*i as usize) < self.n_params => {
                        self.instrs.push(IntInstr::ReturnLocal(*i as u32));
                        true
                    }
                    Expr::Int(n) => {
                        self.instrs.push(IntInstr::ReturnConst(*n));
                        true
                    }
                    Expr::Binary(op, a, b) if is_int_bin(*op) => {
                        if !self.emit_expr(a) || !self.emit_expr(b) {
                            return false;
                        }
                        self.instrs.push(IntInstr::ReturnBin(*op));
                        true
                    }
                    other => {
                        if !self.emit_expr(other) {
                            return false;
                        }
                        self.instrs.push(IntInstr::Return);
                        true
                    }
                }
            }
            Stmt::If(cond, body, otherwise) => {
                let Some(jf) = self.emit_jump_if_false(cond) else { return false };
                if !self.compile_block(body) {
                    return false;
                }
                if otherwise.is_empty() {
                    let end = self.instrs.len() as u32;
                    self.patch_jump(jf, end);
                } else {
                    let jend = self.instrs.len();
                    self.instrs.push(IntInstr::Jump(0));
                    let else_pos = self.instrs.len() as u32;
                    self.patch_jump(jf, else_pos);
                    if !self.compile_block(otherwise) {
                        return false;
                    }
                    let end = self.instrs.len() as u32;
                    self.instrs[jend] = IntInstr::Jump(end);
                }
                true
            }
            _ => false,
        }
    }
}

pub fn compile_int_function(name: &str, params: &[Param], body: &[Stmt], self_slot: Option<usize>) -> Option<Rc<IntCode>> {
    let self_slot = self_slot?;
    if params.iter().any(|p| p.kind != ParamKind::Normal || p.default.is_some()) {
        return None;
    }
    if crate::ast::block_has_yield(body) || !block_always_returns(body) {
        return None;
    }
    let mut b = Builder { self_slot, n_params: params.len(), instrs: Vec::new() };
    if !b.compile_block(body) {
        return None;
    }
    Some(Rc::new(IntCode {
        name: Rc::from(name),
        n_params: params.len(),
        instrs: b.instrs,
        memoizable: params.len() == 1,
        memo: RefCell::new(HashMap::new()),
    }))
}

// ---------------------------------------------------------------------------
// Script numérique de module : boucles et calculs entiers sans listes.
// ---------------------------------------------------------------------------

fn const_int(e: &Expr) -> Option<i64> {
    match e {
        Expr::Int(n) => Some(*n),
        Expr::Unary(UnOp::Neg, x) => const_int(x).and_then(|v| v.checked_neg()),
        Expr::Unary(UnOp::Pos, x) => const_int(x),
        _ => None,
    }
}

struct ScriptBuilder {
    instrs: Vec<IntInstr>,
    var_slots: Vec<u32>,
    var_map: HashMap<u32, u32>,
    initialized: std::collections::HashSet<u32>,
    needs_initial: Vec<bool>,
    print_slots: Vec<u32>,
    loops: Vec<(u32, Vec<usize>)>,
}

impl ScriptBuilder {
    fn intern(&mut self, slot: u32) -> u32 {
        if let Some(&i) = self.var_map.get(&slot) {
            return i;
        }
        let i = self.var_slots.len() as u32;
        self.var_slots.push(slot);
        self.needs_initial.push(false);
        self.var_map.insert(slot, i);
        i
    }

    fn load_var(&mut self, slot: u32) -> u32 {
        let i = self.intern(slot);
        if !self.initialized.contains(&i) {
            self.needs_initial[i as usize] = true;
        }
        i
    }

    fn emit_expr(&mut self, e: &Expr) -> bool {
        match e {
            Expr::Int(n) => {
                self.instrs.push(IntInstr::Const(*n));
                true
            }
            Expr::Global(slot) => {
                let i = self.load_var(*slot as u32);
                self.instrs.push(IntInstr::LoadLocal(i));
                true
            }
            Expr::Unary(UnOp::Neg, x) => {
                if !self.emit_expr(x) {
                    return false;
                }
                self.instrs.push(IntInstr::Neg);
                true
            }
            Expr::Unary(UnOp::Pos, x) => self.emit_expr(x),
            Expr::Binary(op, a, b) if is_int_bin(*op) => {
                match (a.as_ref(), b.as_ref()) {
                    (Expr::Global(x), Expr::Global(y)) => {
                        let ix = self.load_var(*x as u32);
                        let iy = self.load_var(*y as u32);
                        if ix == iy {
                            self.instrs.push(IntInstr::LocalSelfBin(ix, *op));
                        } else {
                            self.instrs.push(IntInstr::BinLocalLocal(*op, ix, iy));
                        }
                        return true;
                    }
                    (_, Expr::Int(c)) => {
                        if !self.emit_expr(a) {
                            return false;
                        }
                        self.instrs.push(IntInstr::BinConst(*op, *c));
                        return true;
                    }
                    _ => {}
                }
                if !self.emit_expr(a) || !self.emit_expr(b) {
                    return false;
                }
                self.instrs.push(IntInstr::Bin(*op));
                true
            }
            Expr::Compare(first, ops) if ops.len() == 1 && is_int_cmp(ops[0].0) => {
                if !self.emit_expr(first) || !self.emit_expr(&ops[0].1) {
                    return false;
                }
                self.instrs.push(IntInstr::Cmp(ops[0].0));
                true
            }
            _ => false,
        }
    }

    fn emit_jump_false(&mut self, cond: &Expr) -> Option<usize> {
        if let Expr::Compare(first, ops) = cond {
            if ops.len() == 1 && is_int_cmp(ops[0].0) {
                if let (Expr::Global(slot), Some(c)) = (first.as_ref(), const_int(&ops[0].1)) {
                    let i = self.intern(*slot as u32);
                    let pos = self.instrs.len();
                    self.instrs.push(IntInstr::CmpLocalConstJumpIfFalse(i, ops[0].0, c, 0));
                    return Some(pos);
                }
            }
        }
        if !self.emit_expr(cond) {
            return None;
        }
        let pos = self.instrs.len();
        self.instrs.push(IntInstr::JumpIfFalse(0));
        Some(pos)
    }

    fn patch_jump(&mut self, pos: usize, target: u32) {
        match &mut self.instrs[pos] {
            IntInstr::JumpIfFalse(t) | IntInstr::CmpLocalConstJumpIfFalse(_, _, _, t) => *t = target,
            _ => {}
        }
    }

    fn compile_block(&mut self, stmts: &[Stmt]) -> bool {
        for s in stmts {
            if !self.compile_stmt(s) {
                return false;
            }
        }
        true
    }

    fn compile_stmt(&mut self, s: &Stmt) -> bool {
        match s {
            Stmt::Pass => true,
            Stmt::Break => {
                if let Some((_, breaks)) = self.loops.last_mut() {
                    let pos = self.instrs.len();
                    self.instrs.push(IntInstr::Jump(0));
                    breaks.push(pos);
                    true
                } else {
                    false
                }
            }
            Stmt::Continue => {
                if let Some((target, _)) = self.loops.last() {
                    let t = *target;
                    self.instrs.push(IntInstr::Jump(t));
                    true
                } else {
                    false
                }
            }
            Stmt::Assign(targets, rhs) => {
                if targets.len() != 1 {
                    return false;
                }
                let Target::Global(slot) = &targets[0] else { return false };
                if !self.emit_expr(rhs) {
                    return false;
                }
                let i = self.intern(*slot as u32);
                self.instrs.push(IntInstr::StoreLocal(i));
                self.initialized.insert(i);
                true
            }
            Stmt::AugAssign(Target::Global(slot), op, rhs) if is_int_bin(*op) => {
                let i = self.load_var(*slot as u32);
                if let Some(c) = const_int(rhs) {
                    self.instrs.push(IntInstr::AugLocalConst(i, *op, c));
                    self.initialized.insert(i);
                    return true;
                }
                if !self.emit_expr(rhs) {
                    return false;
                }
                self.instrs.push(IntInstr::AugLocalStack(i, *op));
                self.initialized.insert(i);
                true
            }
            Stmt::If(cond, body, otherwise) => {
                let Some(jf) = self.emit_jump_false(cond) else { return false };
                let before = self.initialized.clone();
                if !self.compile_block(body) {
                    return false;
                }
                let after_body = self.initialized.clone();
                self.initialized = before.clone();
                if otherwise.is_empty() {
                    let end = self.instrs.len() as u32;
                    self.patch_jump(jf, end);
                    self.initialized = before;
                } else {
                    let jend = self.instrs.len();
                    self.instrs.push(IntInstr::Jump(0));
                    let else_pos = self.instrs.len() as u32;
                    self.patch_jump(jf, else_pos);
                    if !self.compile_block(otherwise) {
                        return false;
                    }
                    let after_else = self.initialized.clone();
                    let end = self.instrs.len() as u32;
                    self.instrs[jend] = IntInstr::Jump(end);
                    self.initialized = after_body.intersection(&after_else).copied().collect();
                }
                true
            }
            Stmt::While(cond, body) => {
                let start = self.instrs.len() as u32;
                let Some(jf) = self.emit_jump_false(cond) else { return false };
                let before = self.initialized.clone();
                self.loops.push((start, Vec::new()));
                if !self.compile_block(body) {
                    self.loops.pop();
                    return false;
                }
                let (_, breaks) = self.loops.pop().unwrap();
                self.instrs.push(IntInstr::Jump(start));
                let end = self.instrs.len() as u32;
                self.patch_jump(jf, end);
                for b in breaks {
                    self.instrs[b] = IntInstr::Jump(end);
                }
                self.initialized = before;
                true
            }
            Stmt::Expr(Expr::Call { func, args }) => {
                let Expr::Global(g) = func.as_ref() else { return false };
                if !self.print_slots.contains(&(*g as u32)) || args.len() != 1 {
                    return false;
                }
                let crate::ast::Arg::Pos(arg) = &args[0] else { return false };
                if !self.emit_expr(arg) {
                    return false;
                }
                self.instrs.push(IntInstr::CallGlobal1Int(*g as u32));
                true
            }
            _ => false,
        }
    }
}

pub fn compile_script(stmts: &[Stmt], global_map: &HashMap<String, usize>) -> Option<IntScript> {
    let mut print_slots = Vec::new();
    for name in ["afficher", "print"] {
        if let Some(&slot) = global_map.get(name) {
            print_slots.push(slot as u32);
        }
    }
    if print_slots.is_empty() {
        return None;
    }
    let mut b = ScriptBuilder {
        instrs: Vec::new(),
        var_slots: Vec::new(),
        var_map: HashMap::new(),
        initialized: std::collections::HashSet::new(),
        needs_initial: Vec::new(),
        print_slots,
        loops: Vec::new(),
    };
    if !b.compile_block(stmts) {
        return None;
    }
    b.instrs.push(IntInstr::ReturnConst(0));
    if b.var_slots.is_empty() {
        return None;
    }
    let initial_int_slots: Vec<u32> = b
        .var_slots
        .iter()
        .enumerate()
        .filter(|(i, _)| b.needs_initial[*i])
        .map(|(_, &slot)| slot)
        .collect();
    Some(IntScript {
        code: Rc::new(IntCode {
            name: Rc::from("<module>"),
            n_params: b.var_slots.len(),
            instrs: b.instrs,
            memoizable: false,
            memo: RefCell::new(HashMap::new()),
        }),
        global_slots: b.var_slots,
        initial_int_slots,
    })
}

pub fn script_applicable(interp: &Interpreter, script: &IntScript) -> bool {
    script
        .initial_int_slots
        .iter()
        .all(|&slot| matches!(interp.gslots.get(slot as usize), Some(Value::Int(_))))
}

/// Exécute un script de module entièrement en entiers 64 bits et réécrit les
/// variables globales modifiées.
pub fn run_script(interp: &mut Interpreter, script: &IntScript) -> Result<(), Value> {
    let args: Vec<i64> = script
        .global_slots
        .iter()
        .map(|&slot| match &interp.gslots[slot as usize] {
            Value::Int(n) => *n,
            _ => 0,
        })
        .collect();
    let (_ret, locals) = run_capture(interp, &script.code, &args)?;
    for (i, &slot) in script.global_slots.iter().enumerate() {
        if let Some(&v) = locals.get(i) {
            interp.gslots[slot as usize] = Value::Int(v);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Compréhensions de liste entières sur intervalle(...)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub enum IntExpr {
    Const(i64),
    Var,
    Neg,
    Add,
    Sub,
    Mul,
    FloorDiv,
    Mod,
    BitAnd,
    BitOr,
    BitXor,
    Cmp(CmpOp),
}

pub struct IntComp {
    pub start: i64,
    pub stop: i64,
    pub step: i64,
    pub conds: Vec<Vec<IntExpr>>,
    pub body: Vec<IntExpr>,
    pub fast_conds: Vec<FastCond>,
    pub fast_body: FastBody,
}

/// Conditions de compréhension reconnues pour une boucle native directe.
#[derive(Clone, Copy, Debug)]
pub enum FastCond {
    /// x % m == 0
    ModEq(i64),
    Generic,
}

/// Corps de compréhension reconnu pour une évaluation sans pile.
#[derive(Clone, Copy, Debug)]
pub enum FastBody {
    /// x * x
    Square,
    /// (x * k) % m
    MulMod(i64, i64),
    /// x * k
    MulConst(i64),
    Generic,
}

fn compile_int_expr(e: &Expr, var: &Target, out: &mut Vec<IntExpr>, allow_cmp: bool) -> bool {
    let is_var = |x: &Expr| match (x, var) {
        (Expr::Global(a), Target::Global(b)) => a == b,
        (Expr::Local(a), Target::Local(b)) => a == b,
        _ => false,
    };
    match e {
        Expr::Int(n) => {
            out.push(IntExpr::Const(*n));
            true
        }
        x if is_var(x) => {
            out.push(IntExpr::Var);
            true
        }
        Expr::Unary(UnOp::Neg, x) => {
            if !compile_int_expr(x, var, out, allow_cmp) {
                return false;
            }
            out.push(IntExpr::Neg);
            true
        }
        Expr::Unary(UnOp::Pos, x) => compile_int_expr(x, var, out, allow_cmp),
        Expr::Binary(op, a, b) if is_int_bin(*op) => {
            if !compile_int_expr(a, var, out, allow_cmp) || !compile_int_expr(b, var, out, allow_cmp) {
                return false;
            }
            out.push(match op {
                BinOp::Add => IntExpr::Add,
                BinOp::Sub => IntExpr::Sub,
                BinOp::Mul => IntExpr::Mul,
                BinOp::FloorDiv => IntExpr::FloorDiv,
                BinOp::Mod => IntExpr::Mod,
                BinOp::BitAnd => IntExpr::BitAnd,
                BinOp::BitOr => IntExpr::BitOr,
                BinOp::BitXor => IntExpr::BitXor,
                _ => return false,
            });
            true
        }
        Expr::Compare(a, ops) if allow_cmp && ops.len() == 1 && is_int_cmp(ops[0].0) => {
            if !compile_int_expr(a, var, out, false) || !compile_int_expr(&ops[0].1, var, out, false) {
                return false;
            }
            out.push(IntExpr::Cmp(ops[0].0));
            true
        }
        _ => false,
    }
}

pub fn compile_int_comp(
    body: &Expr,
    clauses: &[Clause],
    global_map: &HashMap<String, usize>,
) -> Option<IntComp> {
    // Seules les clauses « si » sont acceptées après la boucle unique.
    if clauses.iter().skip(1).any(|c| !matches!(c, Clause::If(_))) {
        return None;
    }
    compile_int_comp_single(body, clauses, global_map)
}

fn compile_int_comp_single(
    body: &Expr,
    clauses: &[Clause],
    global_map: &HashMap<String, usize>,
) -> Option<IntComp> {
    let first = clauses.first()?;
    let Clause::For(var, Expr::Call { func, args }) = first else { return None };
    let Expr::Global(g) = func.as_ref() else { return None };
    let g = *g;
    let is_range = ["intervalle", "range"]
        .iter()
        .any(|name| global_map.get(*name) == Some(&g));
    if !is_range || args.is_empty() || args.len() > 3 {
        return None;
    }
    let mut argv = Vec::new();
    for a in args {
        let crate::ast::Arg::Pos(x) = a else { return None };
        argv.push(const_int(x)?);
    }
    let (start, stop, step) = match argv.len() {
        1 => (0, argv[0], 1),
        2 => (argv[0], argv[1], 1),
        3 => (argv[0], argv[1], argv[2]),
        _ => return None,
    };
    if step == 0 {
        return None;
    }
    let mut conds = Vec::new();
    for c in clauses.iter().skip(1) {
        let Clause::If(cond) = c else { return None };
        let mut prog = Vec::new();
        if !compile_int_expr(cond, var, &mut prog, true) {
            return None;
        }
        conds.push(prog);
    }
    let mut body_prog = Vec::new();
    if !compile_int_expr(body, var, &mut body_prog, false) {
        return None;
    }
    let fast_conds: Vec<FastCond> = conds
        .iter()
        .map(|prog| match prog.as_slice() {
            [IntExpr::Var, IntExpr::Const(m), IntExpr::Mod, IntExpr::Const(0), IntExpr::Cmp(CmpOp::Eq)] if *m > 0 => FastCond::ModEq(*m),
            _ => FastCond::Generic,
        })
        .collect();
    let fast_body = match body_prog.as_slice() {
        [IntExpr::Var, IntExpr::Var, IntExpr::Mul] => FastBody::Square,
        [IntExpr::Var, IntExpr::Const(k), IntExpr::Mul, IntExpr::Const(m), IntExpr::Mod] if *m > 0 => FastBody::MulMod(*k, *m),
        [IntExpr::Var, IntExpr::Const(k), IntExpr::Mul] => FastBody::MulConst(*k),
        _ => FastBody::Generic,
    };
    Some(IntComp { start, stop, step, conds, body: body_prog, fast_conds, fast_body })
}

#[inline(always)]
fn eval_int_prog(prog: &[IntExpr], x: i64, stack: &mut [i64; 64]) -> Result<i64, &'static str> {
    let mut sp = 0usize;
    for ins in prog {
        match *ins {
            IntExpr::Const(c) => {
                stack[sp] = c;
                sp += 1;
            }
            IntExpr::Var => {
                stack[sp] = x;
                sp += 1;
            }
            IntExpr::Neg => {
                let a = stack[sp - 1];
                stack[sp - 1] = a.checked_neg().ok_or("débordement entier")?;
            }
            IntExpr::Add | IntExpr::Sub | IntExpr::Mul | IntExpr::FloorDiv | IntExpr::Mod | IntExpr::BitAnd | IntExpr::BitOr | IntExpr::BitXor => {
                let b = stack[sp - 1];
                let a = stack[sp - 2];
                sp -= 1;
                let v = match *ins {
                    IntExpr::Add => a.checked_add(b).ok_or("débordement entier")?,
                    IntExpr::Sub => a.checked_sub(b).ok_or("débordement entier")?,
                    IntExpr::Mul => a.checked_mul(b).ok_or("débordement entier")?,
                    IntExpr::FloorDiv => {
                        if b == 0 {
                            return Err("division entière par zéro");
                        }
                        if a == i64::MIN && b == -1 {
                            return Err("débordement entier");
                        }
                        let q = a / b;
                        let r = a % b;
                        if r != 0 && ((r < 0) != (b < 0)) { q - 1 } else { q }
                    }
                    IntExpr::Mod => {
                        if b == 0 {
                            return Err("modulo par zéro");
                        }
                        if a == i64::MIN && b == -1 {
                            0
                        } else {
                            let r = a % b;
                            if r != 0 && ((r < 0) != (b < 0)) { r + b } else { r }
                        }
                    }
                    IntExpr::BitAnd => a & b,
                    IntExpr::BitOr => a | b,
                    _ => a ^ b,
                };
                stack[sp - 1] = v;
            }
            IntExpr::Cmp(op) => {
                let b = stack[sp - 1];
                let a = stack[sp - 2];
                sp -= 1;
                stack[sp - 1] = if int_cmp(op, a, b) { 1 } else { 0 };
            }
        }
    }
    Ok(if sp == 0 { 0 } else { stack[sp - 1] })
}

#[inline(always)]
fn py_mod(a: i64, b: i64) -> i64 {
    if a == i64::MIN && b == -1 {
        0
    } else {
        let r = a % b;
        if r != 0 && ((r < 0) != (b < 0)) { r + b } else { r }
    }
}

#[inline(always)]
fn int_comp_err(interp: &Interpreter, msg: &str) -> Value {
    let kind = if msg.contains("zéro") { "ErreurDivisionZero" } else { "ErreurDebordement" };
    interp.make_exc(kind, msg)
}

pub fn run_int_comp(interp: &Interpreter, comp: &IntComp) -> Result<Value, Value> {
    let fast = !matches!(comp.fast_body, FastBody::Generic)
        && comp.fast_conds.iter().all(|c| !matches!(c, FastCond::Generic));
    // Estimation de capacité pour éviter les réallocations de la grande liste.
    let mut est: usize = 0;
    if comp.step != 0 {
        let s = comp.start as i128;
        let e = comp.stop as i128;
        let st = comp.step as i128;
        let total = if st > 0 {
            if s < e { ((e - s + st - 1) / st) as u128 } else { 0 }
        } else if s > e {
            ((s - e + (-st) - 1) / (-st)) as u128
        } else {
            0
        };
        let mut div: u128 = 1;
        for c in &comp.fast_conds {
            if let FastCond::ModEq(m) = c {
                div = div.saturating_mul(*m as u128);
            }
        }
        est = (total / div.max(1)).min(80_000_000) as usize;
    }
    let mut out: Vec<Value> = Vec::with_capacity(est);
    let mut stack = [0i64; 64];
    let mut x = comp.start;
    if fast {
        loop {
            if (comp.step > 0 && x >= comp.stop) || (comp.step < 0 && x <= comp.stop) {
                break;
            }
            let mut keep = true;
            for c in &comp.fast_conds {
                if let FastCond::ModEq(m) = c {
                    if x % m != 0 {
                        keep = false;
                        break;
                    }
                }
            }
            if keep {
                let v = match comp.fast_body {
                    FastBody::Square => x.checked_mul(x).ok_or_else(|| int_comp_err(interp, "débordement entier"))?,
                    FastBody::MulMod(k, m) => {
                        let p = x.checked_mul(k).ok_or_else(|| int_comp_err(interp, "débordement entier"))?;
                        py_mod(p, m)
                    }
                    FastBody::MulConst(k) => x.checked_mul(k).ok_or_else(|| int_comp_err(interp, "débordement entier"))?,
                    FastBody::Generic => unreachable!(),
                };
                out.push(Value::Int(v));
            }
            match x.checked_add(comp.step) {
                Some(n) => x = n,
                None => break,
            }
        }
    } else {
        loop {
            if (comp.step > 0 && x >= comp.stop) || (comp.step < 0 && x <= comp.stop) {
                break;
            }
            let mut keep = true;
            for cond in &comp.conds {
                match eval_int_prog(cond, x, &mut stack) {
                    Ok(v) => {
                        if v == 0 {
                            keep = false;
                            break;
                        }
                    }
                    Err(msg) => return Err(int_comp_err(interp, msg)),
                }
            }
            if keep {
                match eval_int_prog(&comp.body, x, &mut stack) {
                    Ok(v) => out.push(Value::Int(v)),
                    Err(msg) => return Err(int_comp_err(interp, msg)),
                }
            }
            match x.checked_add(comp.step) {
                Some(n) => x = n,
                None => break,
            }
        }
    }
    Ok(crate::value::list_val(out))
}

#[inline(always)]
fn memo_put(code: &IntCode, arg: i64, val: i64) {
    if code.memoizable {
        let mut m = code.memo.borrow_mut();
        if m.len() < 100_000 {
            m.insert(arg, val);
        }
    }
}

#[inline(always)]
fn int_cmp(op: CmpOp, a: i64, b: i64) -> bool {
    match op {
        CmpOp::Lt => a < b,
        CmpOp::Le => a <= b,
        CmpOp::Gt => a > b,
        CmpOp::Ge => a >= b,
        CmpOp::Eq => a == b,
        CmpOp::NotEq => a != b,
        _ => false,
    }
}

#[inline(always)]
fn int_bin(interp: &Interpreter, op: BinOp, a: i64, b: i64) -> Result<i64, Value> {
    match op {
        BinOp::Add => a.checked_add(b).ok_or_else(|| interp.make_exc("ErreurDebordement", "débordement entier")),
        BinOp::Sub => a.checked_sub(b).ok_or_else(|| interp.make_exc("ErreurDebordement", "débordement entier")),
        BinOp::Mul => a.checked_mul(b).ok_or_else(|| interp.make_exc("ErreurDebordement", "débordement entier")),
        BinOp::FloorDiv => {
            if b == 0 {
                return Err(interp.make_exc("ErreurDivisionZero", "division entière par zéro"));
            }
            if a == i64::MIN && b == -1 {
                return Err(interp.make_exc("ErreurDebordement", "débordement entier"));
            }
            let q = a / b;
            let r = a % b;
            Ok(if r != 0 && ((r < 0) != (b < 0)) { q - 1 } else { q })
        }
        BinOp::Mod => {
            if b == 0 {
                return Err(interp.make_exc("ErreurDivisionZero", "modulo par zéro"));
            }
            if a == i64::MIN && b == -1 {
                return Ok(0);
            }
            let r = a % b;
            Ok(if r != 0 && ((r < 0) != (b < 0)) { r + b } else { r })
        }
        BinOp::BitAnd => Ok(a & b),
        BinOp::BitOr => Ok(a | b),
        BinOp::BitXor => Ok(a ^ b),
        _ => Err(interp.make_exc("ErreurType", "opérateur non pris en charge dans le palier entier")),
    }
}

/// Exécute une fonction compilée en palier entier.
pub fn run(interp: &mut Interpreter, code: &IntCode, args: &[i64]) -> Result<i64, Value> {
    run_capture(interp, code, args).map(|(v, _)| v)
}

fn run_capture(interp: &mut Interpreter, code: &IntCode, args: &[i64]) -> Result<(i64, Vec<i64>), Value> {
    if args.len() != code.n_params {
        return Err(interp.make_exc(
            "ErreurType",
            format!("la fonction « {} » attend {} argument(s), {} reçu(s)", code.name, code.n_params, args.len()),
        ));
    }
    let mut locals: Vec<i64> = Vec::with_capacity(64);
    locals.extend_from_slice(args);
    let mut stack: Vec<i64> = Vec::with_capacity(64);
    // (ip de retour, base précédente, début des locales de la fonction appelée)
    let mut frames: Vec<(usize, usize, usize)> = Vec::with_capacity(32);
    let mut fbase = 0usize;
    let mut ip = 0usize;
    let instrs = &code.instrs;
    while ip < instrs.len() {
        match instrs[ip] {
            IntInstr::Const(c) => {
                stack.push(c);
                ip += 1;
            }
            IntInstr::LoadLocal(slot) => {
                stack.push(locals[fbase + slot as usize]);
                ip += 1;
            }
            IntInstr::StoreLocal(slot) => {
                let v = stack.pop().unwrap();
                locals[fbase + slot as usize] = v;
                ip += 1;
            }
            IntInstr::AugLocalConst(slot, op, c) => {
                let a = locals[fbase + slot as usize];
                let r = int_bin(interp, op, a, c)?;
                locals[fbase + slot as usize] = r;
                ip += 1;
            }
            IntInstr::AugLocalStack(slot, op) => {
                let b = stack.pop().unwrap();
                let a = locals[fbase + slot as usize];
                let r = int_bin(interp, op, a, b)?;
                locals[fbase + slot as usize] = r;
                ip += 1;
            }
            IntInstr::LocalSelfBin(slot, op) => {
                let a = locals[fbase + slot as usize];
                let r = int_bin(interp, op, a, a)?;
                stack.push(r);
                ip += 1;
            }
            IntInstr::BinLocalLocal(op, a, b) => {
                if b == u32::MAX {
                    return Err(interp.make_exc("ErreurRuntime", "opérande locale manquante"));
                }
                let x = locals[fbase + a as usize];
                let y = locals[fbase + b as usize];
                stack.push(int_bin(interp, op, x, y)?);
                ip += 1;
            }
            IntInstr::BinConst(op, c) => {
                let a = stack.pop().unwrap();
                stack.push(int_bin(interp, op, a, c)?);
                ip += 1;
            }
            IntInstr::Pop => {
                stack.pop();
                ip += 1;
            }
            IntInstr::Neg => {
                let a = stack.pop().unwrap();
                let v = a.checked_neg().ok_or_else(|| interp.make_exc("ErreurDebordement", "débordement entier"))?;
                stack.push(v);
                ip += 1;
            }
            IntInstr::Bin(op) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                let r = int_bin(interp, op, a, b)?;
                stack.push(r);
                ip += 1;
            }
            IntInstr::Cmp(op) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(if int_cmp(op, a, b) { 1 } else { 0 });
                ip += 1;
            }
            IntInstr::JumpIfFalse(t) => {
                let v = stack.pop().unwrap();
                if v == 0 {
                    ip = t as usize;
                } else {
                    ip += 1;
                }
            }
            IntInstr::Jump(t) => {
                ip = t as usize;
            }
            IntInstr::CmpLocalConstJumpIfFalse(slot, op, c, target) => {
                let a = locals[fbase + slot as usize];
                if int_cmp(op, a, c) {
                    ip += 1;
                } else {
                    ip = target as usize;
                }
            }
            IntInstr::CallSelfLocalBinConst(slot, op, c) => {
                let a = locals[fbase + slot as usize];
                let arg = int_bin(interp, op, a, c)?;
                if code.memoizable {
                    if let Some(v) = code.memo.borrow().get(&arg).copied() {
                        stack.push(v);
                        ip += 1;
                        continue;
                    }
                }
                if frames.len() + interp.call_stack.len() >= interp.recursion_limit {
                    return Err(interp.make_exc("ErreurRecursion", "profondeur maximale d'appels dépassée"));
                }
                let callee_base = locals.len();
                frames.push((ip + 1, fbase, callee_base));
                fbase = callee_base;
                locals.push(arg);
                ip = 0;
            }
            IntInstr::CallSelf(argc) => {
                let argc = argc as usize;
                debug_assert_eq!(argc, code.n_params);
                if code.memoizable && argc == 1 {
                    let arg = *stack.last().unwrap();
                    if let Some(v) = code.memo.borrow().get(&arg).copied() {
                        stack.pop();
                        stack.push(v);
                        ip += 1;
                        continue;
                    }
                }
                if frames.len() + interp.call_stack.len() >= interp.recursion_limit {
                    return Err(interp.make_exc("ErreurRecursion", "profondeur maximale d'appels dépassée"));
                }
                let start = stack.len() - argc;
                let callee_base = locals.len();
                frames.push((ip + 1, fbase, callee_base));
                fbase = callee_base;
                locals.extend_from_slice(&stack[start..]);
                stack.truncate(start);
                ip = 0;
            }
            IntInstr::CallGlobal1Int(g) => {
                let arg = stack.pop().unwrap();
                let f = interp.gslots[g as usize].clone();
                let _ = interp.call_value_with_args(&f, &[Value::Int(arg)])?;
                ip += 1;
            }
            IntInstr::ReturnLocal(slot) => {
                let v = locals[fbase + slot as usize];
                let arg = if code.memoizable { Some(locals[fbase]) } else { None };
                if let Some((ret_ip, old_fbase, callee_base)) = frames.pop() {
                    if let Some(a) = arg {
                        memo_put(code, a, v);
                    }
                    locals.truncate(callee_base);
                    fbase = old_fbase;
                    ip = ret_ip;
                    stack.push(v);
                } else {
                    if let Some(a) = arg {
                        memo_put(code, a, v);
                    }
                    return Ok((v, locals));
                }
            }
            IntInstr::ReturnConst(c) => {
                let arg = if code.memoizable { Some(locals[fbase]) } else { None };
                if let Some((ret_ip, old_fbase, callee_base)) = frames.pop() {
                    if let Some(a) = arg {
                        memo_put(code, a, c);
                    }
                    locals.truncate(callee_base);
                    fbase = old_fbase;
                    ip = ret_ip;
                    stack.push(c);
                } else {
                    if let Some(a) = arg {
                        memo_put(code, a, c);
                    }
                    return Ok((c, locals));
                }
            }
            IntInstr::ReturnBin(op) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                let v = int_bin(interp, op, a, b)?;
                let arg = if code.memoizable { Some(locals[fbase]) } else { None };
                if let Some((ret_ip, old_fbase, callee_base)) = frames.pop() {
                    if let Some(a) = arg {
                        memo_put(code, a, v);
                    }
                    locals.truncate(callee_base);
                    fbase = old_fbase;
                    ip = ret_ip;
                    stack.push(v);
                } else {
                    if let Some(a) = arg {
                        memo_put(code, a, v);
                    }
                    return Ok((v, locals));
                }
            }
            IntInstr::Return => {
                let v = stack.pop().unwrap();
                let arg = if code.memoizable { Some(locals[fbase]) } else { None };
                if let Some((ret_ip, old_fbase, callee_base)) = frames.pop() {
                    if let Some(a) = arg {
                        memo_put(code, a, v);
                    }
                    locals.truncate(callee_base);
                    fbase = old_fbase;
                    ip = ret_ip;
                    stack.push(v);
                } else {
                    if let Some(a) = arg {
                        memo_put(code, a, v);
                    }
                    return Ok((v, locals));
                }
            }
        }
    }
    Err(interp.make_exc("ErreurRuntime", "fin inattendue de la fonction entière"))
}
