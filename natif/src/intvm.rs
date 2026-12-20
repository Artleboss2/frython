//! Palier rapide pour les fonctions numériques pures (entiers 64 bits non encapsulés).
//!
//! Une fonction composée uniquement de `si`/`sinon`, `retourner`, d'opérations
//! entières, de comparaisons et d'appels récursifs à elle-même est compilée en
//! instructions entières. Elle s'exécute alors sans `Value`, sans compteur de
//! références et avec des trames sur pile, ce qui accélère fortement les
//! fonctions récursives comme fibonacci ou factorielle. Tout autre fonction
//! garde le chemin normal de la machine virtuelle.

use crate::ast::{BinOp, CmpOp, Expr, Param, ParamKind, Stmt, UnOp};
use crate::interp::Interpreter;
use crate::value::Value;
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
pub enum IntInstr {
    Const(i64),
    LoadLocal(u32),
    Neg,
    Pop,
    Bin(BinOp),
    Cmp(CmpOp),
    JumpIfFalse(u32),
    Jump(u32),
    CmpLocalConstJumpIfFalse(u32, CmpOp, i64, u32),
    CallSelf(u16),
    CallSelfLocalBinConst(u32, BinOp, i64),
    ReturnLocal(u32),
    ReturnConst(i64),
    ReturnBin(BinOp),
    Return,
}

pub struct IntCode {
    pub name: Rc<str>,
    pub n_params: usize,
    pub instrs: Vec<IntInstr>,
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
    if !block_always_returns(body) {
        return None;
    }
    let mut b = Builder { self_slot, n_params: params.len(), instrs: Vec::new() };
    if !b.compile_block(body) {
        return None;
    }
    Some(Rc::new(IntCode { name: Rc::from(name), n_params: params.len(), instrs: b.instrs }))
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
            IntInstr::ReturnLocal(slot) => {
                let v = locals[fbase + slot as usize];
                if let Some((ret_ip, old_fbase, callee_base)) = frames.pop() {
                    locals.truncate(callee_base);
                    fbase = old_fbase;
                    ip = ret_ip;
                    stack.push(v);
                } else {
                    return Ok(v);
                }
            }
            IntInstr::ReturnConst(c) => {
                if let Some((ret_ip, old_fbase, callee_base)) = frames.pop() {
                    locals.truncate(callee_base);
                    fbase = old_fbase;
                    ip = ret_ip;
                    stack.push(c);
                } else {
                    return Ok(c);
                }
            }
            IntInstr::ReturnBin(op) => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                let v = int_bin(interp, op, a, b)?;
                if let Some((ret_ip, old_fbase, callee_base)) = frames.pop() {
                    locals.truncate(callee_base);
                    fbase = old_fbase;
                    ip = ret_ip;
                    stack.push(v);
                } else {
                    return Ok(v);
                }
            }
            IntInstr::Return => {
                let v = stack.pop().unwrap();
                if let Some((ret_ip, old_fbase, callee_base)) = frames.pop() {
                    locals.truncate(callee_base);
                    fbase = old_fbase;
                    ip = ret_ip;
                    stack.push(v);
                } else {
                    return Ok(v);
                }
            }
        }
    }
    Err(interp.make_exc("ErreurRuntime", "fin inattendue de la fonction entière"))
}
