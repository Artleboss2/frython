//! Arbre syntaxique abstrait du langage Frython.

#[derive(Clone, Debug)]
pub enum Expr {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    None,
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
}
