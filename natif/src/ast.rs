//! Arbre syntaxique abstrait du langage Frython.

#[derive(Clone, Debug)]
pub enum Expr {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    None,
    Ellipsis,
    Walrus(String, Box<Expr>),
    Name(String),
    Local(usize),
    Global(usize),
    List(Vec<Expr>),
    Tuple(Vec<Expr>),
    Dict(Vec<(Expr, Expr)>),
    Set(Vec<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Compare(Box<Expr>, Vec<(CmpOp, Expr)>),
    BoolOp(BoolOp, Box<Expr>, Box<Expr>),
    IfExp { cond: Box<Expr>, then: Box<Expr>, otherwise: Box<Expr> },
    Call { func: Box<Expr>, args: Vec<Arg> },
    Attr(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Slice(Option<Box<Expr>>, Option<Box<Expr>>, Option<Box<Expr>>),
    Lambda(Vec<Param>, Box<Expr>),
    ListComp(Box<Expr>, Vec<Clause>),
    DictComp(Box<Expr>, Box<Expr>, Vec<Clause>),
    SetComp(Box<Expr>, Vec<Clause>),
    FString(Vec<FPart>),
    Yield(Option<Box<Expr>>),
    Await(Box<Expr>),
}

#[derive(Clone, Debug)]
pub enum FPart {
    Lit(String),
    Val { expr: Expr, conv: Option<char>, spec: Option<String> },
}

#[derive(Clone, Debug)]
pub enum Clause {
    For(Target, Expr),
    If(Expr),
}

#[derive(Clone, Debug)]
pub enum Arg {
    Pos(Expr),
    Kw(String, Expr),
    Star(Expr),
    KwStar(Expr),
}

#[derive(Clone, Debug)]
pub enum Target {
    Name(String),
    Local(usize),
    Global(usize),
    Index(Box<Expr>, Box<Expr>),
    Attr(Box<Expr>, String),
    Tuple(Vec<Target>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UnOp {
    Neg,
    Pos,
    Not,
    Invert,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
    BitAnd,
    BitOr,
    BitXor,
    LShift,
    RShift,
    MatMul,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CmpOp {
    Eq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    In,
    NotIn,
    Is,
    IsNot,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoolOp {
    And,
    Or,
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub default: Option<Expr>,
    pub kind: ParamKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParamKind {
    Normal,
    VarArgs,
    KwArgs,
}

#[derive(Clone, Debug)]
pub struct ExceptHandler {
    pub types: Option<Vec<Expr>>,
    pub name: Option<String>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug)]
pub struct Def {
    pub name: String,
    pub params: Vec<Param>,
    pub body: Vec<Stmt>,
    pub decorators: Vec<Expr>,
    pub n_locals: usize,
    pub is_fast: bool,
    pub is_async: bool,
}

#[derive(Clone, Debug)]
pub struct WithItem {
    pub context: Expr,
    pub target: Option<Target>,
}

#[derive(Clone, Debug)]
pub enum Stmt {
    Expr(Expr),
    Assign(Vec<Target>, Expr),
    AugAssign(Target, BinOp, Expr),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    For(Target, Expr, Vec<Stmt>),
    Def(Def),
    Return(Option<Expr>),
    Break,
    Continue,
    Pass,
    ClassDef { name: String, bases: Vec<Expr>, body: Vec<Stmt>, decorators: Vec<Expr> },
    Import(Vec<(String, Option<String>)>),
    FromImport { module: String, names: Vec<(String, Option<String>)> },
    Try { body: Vec<Stmt>, handlers: Vec<ExceptHandler>, finally: Option<Vec<Stmt>> },
    Raise(Option<Expr>),
    Assert(Expr, Option<Expr>, u32),
    Delete(Vec<Target>),
    Global(Vec<String>),
    Nonlocal(Vec<String>),
    With(Vec<WithItem>, Vec<Stmt>),
}

/// Vrai si le bloc contient un `rendement` au niveau de la fonction courante
/// (sans descendre dans les fonctions ou lambdas imbriquées).
pub fn block_has_yield(stmts: &[Stmt]) -> bool {
    stmts.iter().any(stmt_has_yield)
}

pub fn stmt_has_yield(s: &Stmt) -> bool {
    match s {
        Stmt::Expr(e) | Stmt::Return(Some(e)) | Stmt::Raise(Some(e)) | Stmt::AugAssign(_, _, e) => expr_has_yield(e),
        Stmt::Assign(_, e) => expr_has_yield(e),
        Stmt::If(c, a, b) => expr_has_yield(c) || block_has_yield(a) || block_has_yield(b),
        Stmt::While(c, b) => expr_has_yield(c) || block_has_yield(b),
        Stmt::For(_, it, b) => expr_has_yield(it) || block_has_yield(b),
        Stmt::With(items, b) => items.iter().any(|it| expr_has_yield(&it.context)) || block_has_yield(b),
        Stmt::Try { body, handlers, finally } => {
            block_has_yield(body)
                || handlers.iter().any(|h| block_has_yield(&h.body))
                || finally.as_ref().map(|f| block_has_yield(f)).unwrap_or(false)
        }
        Stmt::Assert(c, m, _) => expr_has_yield(c) || m.as_ref().map(expr_has_yield).unwrap_or(false),
        _ => false,
    }
}

pub fn expr_has_yield(e: &Expr) -> bool {
    match e {
        Expr::Yield(_) => true,
        Expr::Walrus(_, x) => expr_has_yield(x),
        Expr::Unary(_, x) | Expr::Await(x) | Expr::Attr(x, _) => expr_has_yield(x),
        Expr::Binary(_, a, b) | Expr::BoolOp(_, a, b) => expr_has_yield(a) || expr_has_yield(b),
        Expr::Compare(a, ops) => expr_has_yield(a) || ops.iter().any(|(_, r)| expr_has_yield(r)),
        Expr::IfExp { cond, then, otherwise } => expr_has_yield(cond) || expr_has_yield(then) || expr_has_yield(otherwise),
        Expr::Call { func, args } => {
            expr_has_yield(func)
                || args.iter().any(|a| match a {
                    Arg::Pos(x) | Arg::Kw(_, x) | Arg::Star(x) | Arg::KwStar(x) => expr_has_yield(x),
                })
        }
        Expr::Index(o, i) => expr_has_yield(o) || expr_has_yield(i),
        Expr::Slice(a, b, c) => {
            a.as_ref().map(|x| expr_has_yield(x)).unwrap_or(false)
                || b.as_ref().map(|x| expr_has_yield(x)).unwrap_or(false)
                || c.as_ref().map(|x| expr_has_yield(x)).unwrap_or(false)
        }
        Expr::List(xs) | Expr::Tuple(xs) | Expr::Set(xs) => xs.iter().any(expr_has_yield),
        Expr::Dict(ps) => ps.iter().any(|(k, v)| expr_has_yield(k) || expr_has_yield(v)),
        Expr::ListComp(b, cl) | Expr::SetComp(b, cl) => expr_has_yield(b) || clauses_have_yield(cl),
        Expr::DictComp(k, v, cl) => expr_has_yield(k) || expr_has_yield(v) || clauses_have_yield(cl),
        Expr::FString(parts) => parts.iter().any(|p| matches!(p, FPart::Val { expr, .. } if expr_has_yield(expr))),
        Expr::Lambda(..) => false,
        _ => false,
    }
}

fn clauses_have_yield(clauses: &[Clause]) -> bool {
    clauses.iter().any(|c| match c {
        Clause::For(_, e) | Clause::If(e) => expr_has_yield(e),
    })
}
