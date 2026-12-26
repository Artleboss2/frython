//! Analyse syntaxique : productions récursives, indentation, compréhensions, f-chaînes.

use crate::ast::*;
use crate::lexer::{unescape, Kw, Lexer, Tok, Token};
use std::mem::discriminant;

pub struct Parser {
    toks: Vec<Token>,
    pos: usize,
    match_counter: usize,
}

fn syntax_err(line: u32, col: u32, msg: &str) -> String {
    format!("ErreurSyntaxe: ligne {}, colonne {}: {}", line, col.max(1), msg)
}

/// Décrit un jeton en français simple pour les messages d'erreur.
fn decrire_tok(t: &Tok) -> String {
    match t {
        Tok::Newline => "la fin de la ligne".to_string(),
        Tok::Eof => "la fin du fichier".to_string(),
        Tok::Indent => "une indentation".to_string(),
        Tok::Dedent => "une fin de bloc".to_string(),
        Tok::Semi => "« ; »".to_string(),
        Tok::Ident(s) => format!("le nom « {} »", s),
        Tok::Kw(_) => "un mot-clé".to_string(),
        Tok::Int(n) => format!("le nombre {}", n),
        Tok::Float(f) => format!("le nombre {}", f),
        Tok::Str(_) | Tok::FStr(_) => "un texte".to_string(),
        Tok::Colon => "« : »".to_string(),
        Tok::Comma => "« , »".to_string(),
        Tok::Dot => "« . »".to_string(),
        Tok::Eq => "« = »".to_string(),
        Tok::EqEq => "« == »".to_string(),
        Tok::LParen => "« ( »".to_string(),
        Tok::RParen => "« ) »".to_string(),
        Tok::LBracket => "« [ »".to_string(),
        Tok::RBracket => "« ] »".to_string(),
        Tok::LBrace => "« { »".to_string(),
        Tok::RBrace => "« } »".to_string(),
        Tok::Plus => "« + »".to_string(),
        Tok::Minus => "« - »".to_string(),
        Tok::Star => "« * »".to_string(),
        Tok::Slash => "« / »".to_string(),
        Tok::Arrow => "« -> »".to_string(),
        _ => "un symbole inattendu".to_string(),
    }
}

/// Met en forme un élément attendu (« : », fin de ligne, etc.).
fn attendu_msg(what: &str) -> String {
    if what.chars().all(|c| !c.is_alphabetic()) {
        format!("attendu : « {} »", what)
    } else {
        format!("attendu : {}", what)
    }
}

impl Parser {
    pub fn new(toks: Vec<Token>) -> Self {
        Parser { toks, pos: 0, match_counter: 0 }
    }

    fn cur(&self) -> &Token {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }

    fn cur_tok(&self) -> &Tok {
        &self.cur().tok
    }

    fn line(&self) -> u32 {
        self.cur().line
    }

    fn col(&self) -> u32 {
        self.cur().col
    }

    fn peek_tok_at(&self, off: usize) -> &Tok {
        &self.toks[(self.pos + off).min(self.toks.len() - 1)].tok
    }

    fn at(&self, t: &Tok) -> bool {
        discriminant(self.cur_tok()) == discriminant(t)
    }

    fn at_offset(&self, off: usize, t: &Tok) -> bool {
        discriminant(self.peek_tok_at(off)) == discriminant(t)
    }

    fn eat(&mut self, t: &Tok) -> bool {
        if self.at(t) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, t: &Tok, what: &str) -> Result<(), String> {
        if self.eat(t) {
            Ok(())
        } else {
            Err(syntax_err(self.line(), self.col(), &attendu_msg(what)))
        }
    }

    fn at_kw(&self, k: Kw) -> bool {
        matches!(self.cur_tok(), Tok::Kw(x) if *x == k)
    }

    fn at_kw_offset(&self, off: usize, k: Kw) -> bool {
        matches!(self.peek_tok_at(off), Tok::Kw(x) if *x == k)
    }

    fn eat_kw(&mut self, k: Kw) -> bool {
        if self.at_kw(k) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect_kw(&mut self, k: Kw, what: &str) -> Result<(), String> {
        if self.eat_kw(k) {
            Ok(())
        } else {
            Err(syntax_err(self.line(), self.col(), &attendu_msg(what)))
        }
    }

    fn take_name(&mut self) -> Result<String, String> {
        match self.cur_tok().clone() {
            Tok::Ident(s) => {
                self.pos += 1;
                Ok(s)
            }
            Tok::Kw(Kw::Soi) => {
                self.pos += 1;
                Ok("soi".to_string())
            }
            other => Err(syntax_err(
                self.line(),
                self.col(),
                &format!("nom attendu, trouvé {}", decrire_tok(&other)),
            )),
        }
    }

    fn at_name(&self) -> bool {
        matches!(self.cur_tok(), Tok::Ident(_) | Tok::Kw(Kw::Soi))
    }

    fn at_line_end(&self) -> bool {
        self.at(&Tok::Newline) || self.at(&Tok::Eof) || self.at(&Tok::Dedent) || self.at(&Tok::Semi)
    }

    pub fn program(&mut self) -> Result<Vec<Stmt>, String> {
        let mut stmts = Vec::new();
        loop {
            while self.eat(&Tok::Newline) || self.eat(&Tok::Semi) {}
            if self.at(&Tok::Eof) {
                break;
            }
            if self.at(&Tok::Indent) || self.at(&Tok::Dedent) {
                return Err(syntax_err(self.line(), self.col(), "indentation inattendue"));
            }
            stmts.push(self.statement()?);
        }
        Ok(stmts)
    }

    fn statement(&mut self) -> Result<Stmt, String> {
        let mut decorators = Vec::new();
        while self.eat(&Tok::At) {
            let d = self.parse_expr()?;
            self.expect(&Tok::Newline, "fin de ligne")?;
            decorators.push(d);
        }
        if self.at_kw(Kw::Asynchrone) {
            self.pos += 1;
            if self.at_kw(Kw::Def) {
                let mut d = self.parse_def()?;
                d.decorators = decorators;
                d.is_async = true;
                return Ok(Stmt::Def(d));
            }
            if !decorators.is_empty() {
                return Err(syntax_err(self.line(), self.col(), "un décorateur doit précéder une fonction ou une classe"));
            }
            if self.at_kw(Kw::Avec) {
                return self.parse_with();
            }
            if self.at_kw(Kw::Pour) {
                return self.parse_for();
            }
            return Err(syntax_err(self.line(), self.col(), "après « asynchrone », attendez « déf », « avec » ou « pour »"));
        }
        if self.at_kw(Kw::Def) {
            let mut d = self.parse_def()?;
            d.decorators = decorators;
            return Ok(Stmt::Def(d));
        }
        if self.at_kw(Kw::Classe) {
            return self.parse_class(decorators);
        }
        if !decorators.is_empty() {
            return Err(syntax_err(self.line(), self.col(), "un décorateur doit précéder une fonction ou une classe"));
        }
        if self.looks_like_match_stmt() {
            return self.parse_match_stmt();
        }
        match self.cur_tok() {
            Tok::Kw(Kw::Si) => self.parse_if(),
            Tok::Kw(Kw::Tantque) => self.parse_while(),
            Tok::Kw(Kw::Pour) => self.parse_for(),
            Tok::Kw(Kw::Essayer) => self.parse_try(),
            Tok::Kw(Kw::Avec) => self.parse_with(),
            Tok::Kw(Kw::Importer) => self.parse_import(),
            Tok::Kw(Kw::De) => self.parse_from_import(),
            _ => {
                let stmt = self.small_stmt()?;
                if self.at(&Tok::Semi) {
                    // Plusieurs instructions sur une ligne.
                    self.pos += 1;
                    return Ok(stmt);
                }
                self.expect(&Tok::Newline, "fin de ligne")?;
                Ok(stmt)
            }
        }
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, String> {
        if self.eat(&Tok::Newline) {
            self.expect(&Tok::Indent, "bloc indenté")?;
            let mut stmts = Vec::new();
            loop {
                while self.eat(&Tok::Newline) || self.eat(&Tok::Semi) {}
                if self.at(&Tok::Dedent) {
                    self.pos += 1;
                    break;
                }
                if self.at(&Tok::Eof) {
                    return Err(syntax_err(self.line(), self.col(), "bloc non terminé"));
                }
                stmts.push(self.statement()?);
            }
            Ok(stmts)
        } else {
            // Suite sur une seule ligne : si x: afficher(1)
            self.small_stmt_line()
        }
    }

    fn small_stmt_line(&mut self) -> Result<Vec<Stmt>, String> {
        let mut stmts = Vec::new();
        loop {
            stmts.push(self.small_stmt()?);
            if self.eat(&Tok::Semi) {
                if self.at_line_end() {
                    break;
                }
                continue;
            }
            break;
        }
        if !self.eat(&Tok::Newline) && !self.at(&Tok::Eof) && !self.at(&Tok::Dedent) {
            return Err(syntax_err(self.line(), self.col(), "fin de ligne attendue"));
        }
        Ok(stmts)
    }

    fn parse_def(&mut self) -> Result<Def, String> {
        self.expect_kw(Kw::Def, "déf")?;
        let name = self.take_name()?;
        self.expect(&Tok::LParen, "(")?;
        let params = self.parse_params(&Tok::RParen, true)?;
        self.expect(&Tok::RParen, ")")?;
        if self.eat(&Tok::Arrow) {
            let _ = self.parse_expr()?;
        }
        self.expect(&Tok::Colon, ":")?;
        let body = self.parse_block()?;
        Ok(Def { name, params, body, decorators: Vec::new(), n_locals: 0, is_fast: false, is_async: false })
    }

    fn parse_with(&mut self) -> Result<Stmt, String> {
        self.expect_kw(Kw::Avec, "avec")?;
        let mut items = Vec::new();
        loop {
            let context = self.parse_expr()?;
            let target = if self.eat_kw(Kw::Comme) {
                let te = self.parse_expr()?;
                Some(self.to_target(te).map_err(|e| syntax_err(self.line(), self.col(), &e))?)
            } else {
                None
            };
            items.push(WithItem { context, target });
            if !self.eat(&Tok::Comma) {
                break;
            }
        }
        self.expect(&Tok::Colon, ":")?;
        let body = self.parse_block()?;
        Ok(Stmt::With(items, body))
    }

    fn parse_params(&mut self, stop: &Tok, allow_annotations: bool) -> Result<Vec<Param>, String> {
        let mut params = Vec::new();
        while !self.at(stop) {
            let mut kind = ParamKind::Normal;
            if self.eat(&Tok::StarStar) {
                kind = ParamKind::KwArgs;
            } else if self.eat(&Tok::Star) {
                kind = ParamKind::VarArgs;
            }
            let name = self.take_name()?;
            if allow_annotations && kind == ParamKind::Normal && self.eat(&Tok::Colon) {
                let _ = self.parse_expr()?;
            }
            let default = if kind == ParamKind::Normal && self.eat(&Tok::Eq) {
                Some(self.parse_expr()?)
            } else {
                None
            };
            params.push(Param { name, default, kind });
            if !self.eat(&Tok::Comma) {
                break;
            }
        }
        Ok(params)
    }

    fn looks_like_match_stmt(&self) -> bool {
        let is_kw = matches!(self.cur_tok(), Tok::Ident(s) if s == "match" || s == "correspondre");
        if !is_kw {
            return false;
        }
        let mut depth = 0i32;
        let mut i = self.pos + 1;
        let mut seen = 0usize;
        while i < self.toks.len() {
            let t = &self.toks[i].tok;
            if depth == 0 {
                match t {
                    Tok::Colon => return seen > 0,
                    Tok::Newline | Tok::Eof | Tok::Semi | Tok::Eq => return false,
                    _ => {}
                }
            }
            match t {
                Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RBrace => depth -= 1,
                _ => {}
            }
            if !matches!(t, Tok::Colon) {
                seen += 1;
            }
            i += 1;
        }
        false
    }

    fn parse_pattern(&mut self) -> Result<Pat, String> {
        let mut alts = vec![self.parse_pattern_atom()?];
        while self.eat(&Tok::Pipe) {
            alts.push(self.parse_pattern_atom()?);
        }
        if alts.len() == 1 {
            Ok(alts.pop().unwrap())
        } else {
            Ok(Pat::Or(alts))
        }
    }

    fn parse_pattern_atom(&mut self) -> Result<Pat, String> {
        let line = self.line();
        let mut pat = match self.cur_tok().clone() {
            Tok::Ident(n) => {
                self.pos += 1;
                if n == "_" { Pat::Wild } else { Pat::Capture(n) }
            }
            Tok::Int(n) => { self.pos += 1; Pat::Lit(Expr::Int(n)) }
            Tok::Float(f) => { self.pos += 1; Pat::Lit(Expr::Float(f)) }
            Tok::Str(s) => { self.pos += 1; Pat::Lit(Expr::Str(s)) }
            Tok::Minus => {
                self.pos += 1;
                match self.cur_tok().clone() {
                    Tok::Int(n) => { self.pos += 1; Pat::Lit(Expr::Unary(UnOp::Neg, Box::new(Expr::Int(n)))) }
                    Tok::Float(f) => { self.pos += 1; Pat::Lit(Expr::Unary(UnOp::Neg, Box::new(Expr::Float(f)))) }
                    _ => return Err(syntax_err(line, self.col(), "nombre attendu après « - » dans un motif")),
                }
            }
            Tok::Kw(Kw::Vrai) => { self.pos += 1; Pat::Lit(Expr::Bool(true)) }
            Tok::Kw(Kw::Faux) => { self.pos += 1; Pat::Lit(Expr::Bool(false)) }
            Tok::Kw(Kw::Rien) => { self.pos += 1; Pat::Lit(Expr::None) }
            Tok::LParen => {
                self.pos += 1;
                if self.eat(&Tok::RParen) {
                    Pat::Tuple(Vec::new())
                } else {
                    let first = self.parse_pattern()?;
                    if self.eat(&Tok::Comma) {
                        let mut items = vec![first];
                        while !self.at(&Tok::RParen) {
                            items.push(self.parse_pattern()?);
                            if !self.eat(&Tok::Comma) { break; }
                        }
                        self.expect(&Tok::RParen, ")")?;
                        Pat::Tuple(items)
                    } else {
                        self.expect(&Tok::RParen, ")")?;
                        first
                    }
                }
            }
            Tok::LBracket => {
                self.pos += 1;
                let mut items = Vec::new();
                while !self.at(&Tok::RBracket) {
                    items.push(self.parse_pattern()?);
                    if !self.eat(&Tok::Comma) { break; }
                }
                self.expect(&Tok::RBracket, "]")?;
                Pat::List(items)
            }
            other => return Err(syntax_err(line, self.col(), &format!("motif invalide : {}", decrire_tok(&other)))),
        };
        if self.eat_kw(Kw::Comme) {
            let name = self.take_name()?;
            pat = Pat::As(Box::new(pat), name);
        }
        Ok(pat)
    }

    fn parse_case_pattern(&mut self) -> Result<Pat, String> {
        let first = self.parse_pattern()?;
        if self.at(&Tok::Comma) {
            let mut items = vec![first];
            while self.eat(&Tok::Comma) {
                if self.at(&Tok::Colon) || self.at_kw(Kw::Si) {
                    break;
                }
                items.push(self.parse_pattern()?);
            }
            Ok(Pat::Tuple(items))
        } else {
            Ok(first)
        }
    }

    fn pattern_condition(&mut self, pat: &Pat, subj: &Expr, bindings: &mut Vec<(String, Expr)>) -> Result<Expr, String> {
        Ok(match pat {
            Pat::Wild => Expr::Bool(true),
            Pat::Capture(n) => {
                bindings.push((n.clone(), subj.clone()));
                Expr::Bool(true)
            }
            Pat::Lit(e) => Expr::Compare(Box::new(subj.clone()), vec![(CmpOp::Eq, e.clone())]),
            Pat::As(inner, n) => {
                let cond = self.pattern_condition(inner, subj, bindings)?;
                bindings.push((n.clone(), subj.clone()));
                cond
            }
            Pat::Or(alts) => {
                let mut cond: Option<Expr> = None;
                for alt in alts {
                    let mut alt_bindings = Vec::new();
                    let c = self.pattern_condition(alt, subj, &mut alt_bindings)?;
                    if !alt_bindings.is_empty() {
                        return Err(syntax_err(self.line(), self.col(), "un motif « | » ne peut pas contenir de capture") );
                    }
                    cond = Some(match cond {
                        None => c,
                        Some(prev) => Expr::BoolOp(BoolOp::Or, Box::new(prev), Box::new(c)),
                    });
                }
                cond.unwrap_or(Expr::Bool(true))
            }
            Pat::Tuple(items) | Pat::List(items) => {
                let type_expr = Expr::Call {
                    func: Box::new(Expr::Name("est_instance".to_string())),
                    args: vec![
                        Arg::Pos(subj.clone()),
                        Arg::Pos(Expr::Tuple(vec![Expr::Name("tuple".to_string()), Expr::Name("liste".to_string())])),
                    ],
                };
                let len_expr = Expr::Compare(
                    Box::new(Expr::Call {
                        func: Box::new(Expr::Name("longueur".to_string())),
                        args: vec![Arg::Pos(subj.clone())],
                    }),
                    vec![(CmpOp::Eq, Expr::Int(items.len() as i64))],
                );
                let mut cond = Expr::BoolOp(BoolOp::And, Box::new(type_expr), Box::new(len_expr));
                for (i, p) in items.iter().enumerate() {
                    let elem = Expr::Index(Box::new(subj.clone()), Box::new(Expr::Int(i as i64)));
                    let sub = self.pattern_condition(p, &elem, bindings)?;
                    cond = Expr::BoolOp(BoolOp::And, Box::new(cond), Box::new(sub));
                }
                cond
            }
        })
    }

    fn parse_match_stmt(&mut self) -> Result<Stmt, String> {
        self.pos += 1;
        let subject = self.parse_expr_list()?;
        self.expect(&Tok::Colon, ":")?;
        self.expect(&Tok::Newline, "fin de ligne")?;
        self.expect(&Tok::Indent, "bloc indenté")?;
        let mut cases: Vec<(Pat, Option<Expr>, Vec<Stmt>)> = Vec::new();
        loop {
            while self.eat(&Tok::Newline) {}
            if self.at(&Tok::Dedent) {
                self.pos += 1;
                break;
            }
            if self.at(&Tok::Eof) {
                return Err(syntax_err(self.line(), self.col(), "bloc « match » non terminé"));
            }
            let is_case = matches!(self.cur_tok(), Tok::Ident(s) if s == "cas" || s == "case");
            if !is_case {
                return Err(syntax_err(self.line(), self.col(), "« cas » attendu dans un bloc « correspondre »"));
            }
            self.pos += 1;
            let pat = self.parse_case_pattern()?;
            let guard = if self.eat_kw(Kw::Si) {
                Some(self.parse_expr()?)
            } else {
                None
            };
            self.expect(&Tok::Colon, ":")?;
            let body = self.parse_block()?;
            cases.push((pat, guard, body));
        }
        if cases.is_empty() {
            return Err(syntax_err(self.line(), self.col(), "un bloc « correspondre » attend au moins un « cas »"));
        }
        self.match_counter += 1;
        let temp_name = format!("__correspondance_{}", self.match_counter);
        let temp_ref = Expr::Index(
            Box::new(Expr::Name(temp_name.clone())),
            Box::new(Expr::Int(0)),
        );
        let mut compiled: Vec<(Expr, Vec<Stmt>)> = Vec::new();
        let mut default_body: Option<Vec<Stmt>> = None;
        for (pat, guard, body) in cases {
            if matches!(pat, Pat::Wild) && guard.is_none() {
                default_body = Some(body);
                break;
            }
            let mut bindings: Vec<(String, Expr)> = Vec::new();
            let mut cond = self.pattern_condition(&pat, &temp_ref, &mut bindings)?;
            for (name, expr) in bindings {
                let bind_expr = Expr::Tuple(vec![Expr::Walrus(name, Box::new(expr))]);
                cond = Expr::BoolOp(BoolOp::And, Box::new(cond), Box::new(bind_expr));
            }
            if let Some(g) = guard {
                cond = Expr::BoolOp(BoolOp::And, Box::new(cond), Box::new(g));
            }
            compiled.push((cond, body));
        }
        let tail = default_body.unwrap_or_default();
        if compiled.is_empty() {
            let assign_cond = Expr::Walrus(
                temp_name,
                Box::new(Expr::Tuple(vec![subject])),
            );
            return Ok(Stmt::If(assign_cond, tail, Vec::new()));
        }
        let mut result = tail;
        for (i, (cond, body)) in compiled.into_iter().enumerate().rev() {
            let final_cond = if i == 0 {
                Expr::BoolOp(
                    BoolOp::And,
                    Box::new(Expr::Walrus(temp_name.clone(), Box::new(Expr::Tuple(vec![subject.clone()])))),
                    Box::new(cond),
                )
            } else {
                cond
            };
            result = vec![Stmt::If(final_cond, body, result)];
        }
        Ok(result.pop().unwrap())
    }

    fn parse_class(&mut self, decorators: Vec<Expr>) -> Result<Stmt, String> {
        self.expect_kw(Kw::Classe, "classe")?;
        let name = self.take_name()?;
        let mut bases = Vec::new();
        if self.eat(&Tok::LParen) {
            while !self.at(&Tok::RParen) {
                bases.push(self.parse_expr()?);
                if !self.eat(&Tok::Comma) {
                    break;
                }
            }
            self.expect(&Tok::RParen, ")")?;
        }
        self.expect(&Tok::Colon, ":")?;
        let body = self.parse_block()?;
        Ok(Stmt::ClassDef { name, bases, body, decorators })
    }

    fn parse_if(&mut self) -> Result<Stmt, String> {
        self.expect_kw(Kw::Si, "si")?;
        let cond = self.parse_expr()?;
        self.expect(&Tok::Colon, ":")?;
        let body = self.parse_block()?;
        let otherwise = if self.eat_kw(Kw::Sinonsi) {
            let cond2 = self.parse_expr()?;
            self.expect(&Tok::Colon, ":")?;
            let body2 = self.parse_block()?;
            let tail = self.parse_if_tail(cond2, body2)?;
            vec![tail]
        } else if self.eat_kw(Kw::Sinon) {
            self.expect(&Tok::Colon, ":")?;
            self.parse_block()?
        } else {
            Vec::new()
        };
        Ok(Stmt::If(cond, body, otherwise))
    }

    fn parse_if_tail(&mut self, cond: Expr, body: Vec<Stmt>) -> Result<Stmt, String> {
        let otherwise = if self.eat_kw(Kw::Sinonsi) {
            let cond2 = self.parse_expr()?;
            self.expect(&Tok::Colon, ":")?;
            let body2 = self.parse_block()?;
            vec![self.parse_if_tail(cond2, body2)?]
        } else if self.eat_kw(Kw::Sinon) {
            self.expect(&Tok::Colon, ":")?;
            self.parse_block()?
        } else {
            Vec::new()
        };
        Ok(Stmt::If(cond, body, otherwise))
    }

    fn parse_while(&mut self) -> Result<Stmt, String> {
        self.expect_kw(Kw::Tantque, "tantque")?;
        let cond = self.parse_expr()?;
        self.expect(&Tok::Colon, ":")?;
        let body = self.parse_block()?;
        Ok(Stmt::While(cond, body))
    }

    fn parse_for(&mut self) -> Result<Stmt, String> {
        self.expect_kw(Kw::Pour, "pour")?;
        let target = self.parse_for_target()?;
        self.expect_kw(Kw::Dans, "dans")?;
        let iter = self.parse_expr_list()?;
        self.expect(&Tok::Colon, ":")?;
        let body = self.parse_block()?;
        Ok(Stmt::For(target, iter, body))
    }

    fn parse_for_target(&mut self) -> Result<Target, String> {
        let first = self.parse_single_target()?;
        if !self.eat(&Tok::Comma) {
            return Ok(first);
        }
        let mut items = vec![first];
        loop {
            if self.at_kw(Kw::Dans) || self.at(&Tok::Colon) {
                break;
            }
            if self.eat(&Tok::LParen) {
                let t = self.parse_target_tuple()?;
                items.push(t);
            } else {
                items.push(self.parse_single_target()?);
            }
            if !self.eat(&Tok::Comma) {
                break;
            }
        }
        Ok(Target::Tuple(items))
    }

    fn parse_target_tuple(&mut self) -> Result<Target, String> {
        let mut items = Vec::new();
        while !self.at(&Tok::RParen) {
            items.push(self.parse_target_atom()?);
            if !self.eat(&Tok::Comma) {
                break;
            }
        }
        self.expect(&Tok::RParen, ")")?;
        if items.len() == 1 {
            Ok(items.pop().unwrap())
        } else {
            Ok(Target::Tuple(items))
        }
    }

    fn parse_single_target(&mut self) -> Result<Target, String> {
        if self.eat(&Tok::LParen) {
            return self.parse_target_tuple();
        }
        Ok(Target::Name(self.take_name()?))
    }

    fn parse_target_atom(&mut self) -> Result<Target, String> {
        if self.eat(&Tok::LParen) {
            return self.parse_target_tuple();
        }
        Ok(Target::Name(self.take_name()?))
    }

    fn parse_try(&mut self) -> Result<Stmt, String> {
        self.expect_kw(Kw::Essayer, "essayer")?;
        self.expect(&Tok::Colon, ":")?;
        let body = self.parse_block()?;
        let mut handlers = Vec::new();
        while self.eat_kw(Kw::Sauf) {
            let mut types = None;
            let mut name = None;
            if !self.at(&Tok::Colon) {
                let mut list = Vec::new();
                if self.eat(&Tok::LParen) {
                    while !self.at(&Tok::RParen) {
                        list.push(self.parse_expr()?);
                        if !self.eat(&Tok::Comma) {
                            break;
                        }
                    }
                    self.expect(&Tok::RParen, ")")?;
                } else {
                    list.push(self.parse_expr()?);
                }
                types = Some(list);
                if self.eat_kw(Kw::Comme) {
                    name = Some(self.take_name()?);
                }
            }
            self.expect(&Tok::Colon, ":")?;
            let hbody = self.parse_block()?;
            handlers.push(ExceptHandler { types, name, body: hbody });
        }
        let finally = if self.eat_kw(Kw::Enfin) {
            self.expect(&Tok::Colon, ":")?;
            Some(self.parse_block()?)
        } else {
            None
        };
        if handlers.is_empty() && finally.is_none() {
            return Err(syntax_err(self.line(), self.col(), "« essayer » sans « sauf » ni « enfin »"));
        }
        Ok(Stmt::Try { body, handlers, finally })
    }

    fn parse_import(&mut self) -> Result<Stmt, String> {
        self.expect_kw(Kw::Importer, "importer")?;
        let mut items = Vec::new();
        loop {
            let mut module = self.take_name()?;
            while self.eat(&Tok::Dot) {
                module.push('.');
                module.push_str(&self.take_name()?);
            }
            let alias = if self.eat_kw(Kw::Comme) {
                Some(self.take_name()?)
            } else {
                None
            };
            items.push((module, alias));
            if !self.eat(&Tok::Comma) {
                break;
            }
        }
        self.expect(&Tok::Newline, "fin de ligne")?;
        Ok(Stmt::Import(items))
    }

    fn parse_from_import(&mut self) -> Result<Stmt, String> {
        self.expect_kw(Kw::De, "de")?;
        let mut module = self.take_name()?;
        while self.eat(&Tok::Dot) {
            module.push('.');
            module.push_str(&self.take_name()?);
        }
        self.expect_kw(Kw::Importer, "importer")?;
        let mut names = Vec::new();
        loop {
            if self.eat(&Tok::Star) {
                names.push(("*".to_string(), None));
                break;
            }
            let n = self.take_name()?;
            let alias = if self.eat_kw(Kw::Comme) {
                Some(self.take_name()?)
            } else {
                None
            };
            names.push((n, alias));
            if !self.eat(&Tok::Comma) {
                break;
            }
        }
        self.expect(&Tok::Newline, "fin de ligne")?;
        Ok(Stmt::FromImport { module, names })
    }

    fn small_stmt(&mut self) -> Result<Stmt, String> {
        if self.eat_kw(Kw::Passer) {
            return Ok(Stmt::Pass);
        }
        if self.eat_kw(Kw::Casser) {
            return Ok(Stmt::Break);
        }
        if self.eat_kw(Kw::Continuer) {
            return Ok(Stmt::Continue);
        }
        if self.eat_kw(Kw::Retourner) {
            if self.at_line_end() {
                return Ok(Stmt::Return(None));
            }
            let e = self.parse_expr_list()?;
            return Ok(Stmt::Return(Some(e)));
        }
        if self.eat_kw(Kw::Lever) {
            if self.at_line_end() {
                return Ok(Stmt::Raise(None));
            }
            let e = self.parse_expr()?;
            return Ok(Stmt::Raise(Some(e)));
        }
        if self.eat_kw(Kw::Affirmer) {
            let line = self.line();
            let cond = self.parse_expr()?;
            let msg = if self.eat(&Tok::Comma) {
                Some(self.parse_expr()?)
            } else {
                None
            };
            return Ok(Stmt::Assert(cond, msg, line));
        }
        if self.eat_kw(Kw::Supprimer) {
            let mut targets = Vec::new();
            loop {
                let e = self.parse_expr()?;
                targets.push(self.to_target(e)?);
                if !self.eat(&Tok::Comma) {
                    break;
                }
            }
            return Ok(Stmt::Delete(targets));
        }
        if self.at_kw(Kw::Global) || self.at_kw(Kw::Nonlocal) {
            let is_global = self.at_kw(Kw::Global);
            self.pos += 1;
            let mut names = Vec::new();
            loop {
                names.push(self.take_name()?);
                if !self.eat(&Tok::Comma) {
                    break;
                }
            }
            return Ok(if is_global { Stmt::Global(names) } else { Stmt::Nonlocal(names) });
        }
        let first = self.parse_expr_list()?;
        let line = self.line();
        if self.at(&Tok::Eq) {
            let mut targets = vec![self.to_target(first)?];
            loop {
                self.expect(&Tok::Eq, "=")?;
                let rhs = self.parse_expr_list()?;
                if self.at(&Tok::Eq) {
                    targets.push(self.to_target(rhs)?);
                } else {
                    return Ok(Stmt::Assign(targets, rhs));
                }
            }
        }
        let aug = match self.cur_tok() {
            Tok::PlusEq => Some(BinOp::Add),
            Tok::MinusEq => Some(BinOp::Sub),
            Tok::StarEq => Some(BinOp::Mul),
            Tok::SlashEq => Some(BinOp::Div),
            Tok::SlashSlashEq => Some(BinOp::FloorDiv),
            Tok::PercentEq => Some(BinOp::Mod),
            Tok::StarStarEq => Some(BinOp::Pow),
            Tok::AmpEq => Some(BinOp::BitAnd),
            Tok::PipeEq => Some(BinOp::BitOr),
            Tok::CaretEq => Some(BinOp::BitXor),
            Tok::LShiftEq => Some(BinOp::LShift),
            Tok::RShiftEq => Some(BinOp::RShift),
            Tok::AtEq => Some(BinOp::MatMul),
            _ => None,
        };
        if let Some(op) = aug {
            self.pos += 1;
            let target = self.to_target(first).map_err(|e| syntax_err(line, self.col(), &e))?;
            let rhs = self.parse_expr_list()?;
            return Ok(Stmt::AugAssign(target, op, rhs));
        }
        Ok(Stmt::Expr(first))
    }

    fn to_target(&self, e: Expr) -> Result<Target, String> {
        match e {
            Expr::Name(n) => Ok(Target::Name(n)),
            Expr::Tuple(items) => {
                let mut ts = Vec::new();
                for it in items {
                    ts.push(self.to_target(it)?);
                }
                Ok(Target::Tuple(ts))
            }
            Expr::List(items) => {
                let mut ts = Vec::new();
                for it in items {
                    ts.push(self.to_target(it)?);
                }
                Ok(Target::Tuple(ts))
            }
            Expr::Index(obj, idx) => Ok(Target::Index(obj, idx)),
            Expr::Attr(obj, name) => Ok(Target::Attr(obj, name)),
            _ => Err("cible d'affectation invalide".to_string()),
        }
    }

    pub fn parse_expr_list(&mut self) -> Result<Expr, String> {
        let first = self.parse_expr()?;
        if !self.at(&Tok::Comma) {
            return Ok(first);
        }
        let mut items = vec![first];
        while self.eat(&Tok::Comma) {
            if self.at_line_end() || self.at(&Tok::RParen) || self.at(&Tok::RBracket) || self.at(&Tok::RBrace) || self.at(&Tok::Colon) {
                break;
            }
            items.push(self.parse_expr()?);
        }
        Ok(Expr::Tuple(items))
    }

    pub fn parse_expr(&mut self) -> Result<Expr, String> {
        if let Tok::Ident(nom) = self.cur_tok().clone() {
            if self.at_offset(1, &Tok::Walrus) {
                self.pos += 2;
                let valeur = self.parse_expr()?;
                return Ok(Expr::Walrus(nom, Box::new(valeur)));
            }
        }
        if self.at_kw(Kw::Lambda) {
            return self.parse_lambda();
        }
        if self.at_kw(Kw::Rendement) {
            self.pos += 1;
            if self.at_line_end()
                || self.at(&Tok::Comma)
                || self.at(&Tok::RParen)
                || self.at(&Tok::RBracket)
                || self.at(&Tok::RBrace)
                || self.at(&Tok::Colon)
            {
                return Ok(Expr::Yield(None));
            }
            let value = self.parse_expr()?;
            return Ok(Expr::Yield(Some(Box::new(value))));
        }
        self.parse_ternary()
    }

    fn parse_lambda(&mut self) -> Result<Expr, String> {
        self.expect_kw(Kw::Lambda, "lambda")?;
        let params = self.parse_params(&Tok::Colon, false)?;
        self.expect(&Tok::Colon, ":")?;
        let body = self.parse_expr()?;
        Ok(Expr::Lambda(params, Box::new(body)))
    }

    fn parse_ternary(&mut self) -> Result<Expr, String> {
        let then = self.parse_or()?;
        if self.eat_kw(Kw::Si) {
            let cond = self.parse_or()?;
            if !self.eat_kw(Kw::Sinon) {
                return Err(syntax_err(self.line(), self.col(), "« sinon » attendu dans une expression conditionnelle"));
            }
            let otherwise = self.parse_expr()?;
            return Ok(Expr::IfExp {
                cond: Box::new(cond),
                then: Box::new(then),
                otherwise: Box::new(otherwise),
            });
        }
        Ok(then)
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;
        while self.eat_kw(Kw::Ou) {
            let right = self.parse_and()?;
            left = Expr::BoolOp(BoolOp::Or, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_not()?;
        while self.eat_kw(Kw::Et) {
            let right = self.parse_not()?;
            left = Expr::BoolOp(BoolOp::And, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<Expr, String> {
        if self.eat_kw(Kw::Non) {
            let e = self.parse_not()?;
            return Ok(Expr::Unary(UnOp::Not, Box::new(e)));
        }
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let lhs = self.parse_bitor()?;
        let mut ops: Vec<(CmpOp, Expr)> = Vec::new();
        loop {
            let op = if self.eat(&Tok::EqEq) {
                CmpOp::Eq
            } else if self.eat(&Tok::NotEq) {
                CmpOp::NotEq
            } else if self.eat(&Tok::Lt) {
                CmpOp::Lt
            } else if self.eat(&Tok::Le) {
                CmpOp::Le
            } else if self.eat(&Tok::Gt) {
                CmpOp::Gt
            } else if self.eat(&Tok::Ge) {
                CmpOp::Ge
            } else if self.eat_kw(Kw::Dans) {
                CmpOp::In
            } else if self.at_kw(Kw::Non) && self.at_kw_offset(1, Kw::Dans) {
                self.pos += 2;
                CmpOp::NotIn
            } else if self.at_kw(Kw::Non) && self.at_kw_offset(1, Kw::Est) {
                self.pos += 2;
                if self.eat_kw(Kw::Non) {
                    CmpOp::Is
                } else {
                    CmpOp::IsNot
                }
            } else if self.eat_kw(Kw::Est) {
                if self.eat_kw(Kw::Non) {
                    CmpOp::IsNot
                } else {
                    CmpOp::Is
                }
            } else {
                break;
            };
            let rhs = self.parse_bitor()?;
            ops.push((op, rhs));
        }
        if ops.is_empty() {
            Ok(lhs)
        } else {
            Ok(Expr::Compare(Box::new(lhs), ops))
        }
    }

    fn parse_bitor(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_bitxor()?;
        while self.eat(&Tok::Pipe) {
            let right = self.parse_bitxor()?;
            left = Expr::Binary(BinOp::BitOr, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_bitxor(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_bitand()?;
        while self.eat(&Tok::Caret) {
            let right = self.parse_bitand()?;
            left = Expr::Binary(BinOp::BitXor, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_bitand(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_shift()?;
        while self.eat(&Tok::Amp) {
            let right = self.parse_shift()?;
            left = Expr::Binary(BinOp::BitAnd, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_shift(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_arith()?;
        loop {
            if self.eat(&Tok::LShift) {
                let right = self.parse_arith()?;
                left = Expr::Binary(BinOp::LShift, Box::new(left), Box::new(right));
            } else if self.eat(&Tok::RShift) {
                let right = self.parse_arith()?;
                left = Expr::Binary(BinOp::RShift, Box::new(left), Box::new(right));
            } else {
                break;
            }
        }
        Ok(left)
    }

    fn parse_arith(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_term()?;
        loop {
            if self.eat(&Tok::Plus) {
                let right = self.parse_term()?;
                left = Expr::Binary(BinOp::Add, Box::new(left), Box::new(right));
            } else if self.eat(&Tok::Minus) {
                let right = self.parse_term()?;
                left = Expr::Binary(BinOp::Sub, Box::new(left), Box::new(right));
            } else {
                break;
            }
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;
        loop {
            let op = if self.eat(&Tok::Star) {
                BinOp::Mul
            } else if self.eat(&Tok::Slash) {
                BinOp::Div
            } else if self.eat(&Tok::SlashSlash) {
                BinOp::FloorDiv
            } else if self.eat(&Tok::Percent) {
                BinOp::Mod
            } else if self.eat(&Tok::At) {
                BinOp::MatMul
            } else {
                break;
            };
            let right = self.parse_unary()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        if self.eat_kw(Kw::Attendre) {
            let e = self.parse_unary()?;
            return Ok(Expr::Await(Box::new(e)));
        }
        if self.eat(&Tok::Minus) {
            let e = self.parse_unary()?;
            return Ok(Expr::Unary(UnOp::Neg, Box::new(e)));
        }
        if self.eat(&Tok::Plus) {
            let e = self.parse_unary()?;
            return Ok(Expr::Unary(UnOp::Pos, Box::new(e)));
        }
        if self.eat(&Tok::Tilde) {
            let e = self.parse_unary()?;
            return Ok(Expr::Unary(UnOp::Invert, Box::new(e)));
        }
        self.parse_power()
    }

    fn parse_power(&mut self) -> Result<Expr, String> {
        let base = self.parse_postfix()?;
        if self.eat(&Tok::StarStar) {
            let exp = self.parse_unary()?;
            return Ok(Expr::Binary(BinOp::Pow, Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut e = self.parse_primary()?;
        loop {
            if self.eat(&Tok::LParen) {
                let args = self.parse_args()?;
                self.expect(&Tok::RParen, ")")?;
                e = Expr::Call { func: Box::new(e), args };
            } else if self.eat(&Tok::Dot) {
                let name = self.take_name()?;
                e = Expr::Attr(Box::new(e), name);
            } else if self.eat(&Tok::LBracket) {
                e = self.parse_subscript(e)?;
                self.expect(&Tok::RBracket, "]")?;
            } else {
                break;
            }
        }
        Ok(e)
    }

    fn parse_args(&mut self) -> Result<Vec<Arg>, String> {
        let mut args = Vec::new();
        while !self.at(&Tok::RParen) {
            if self.eat(&Tok::StarStar) {
                args.push(Arg::KwStar(self.parse_expr()?));
            } else if self.eat(&Tok::Star) {
                args.push(Arg::Star(self.parse_expr()?));
            } else if self.at_name() && self.at_offset(1, &Tok::Eq) {
                let name = self.take_name()?;
                self.expect(&Tok::Eq, "=")?;
                let value = self.parse_expr()?;
                args.push(Arg::Kw(name, value));
            } else {
                let e = self.parse_expr()?;
                if self.at_kw(Kw::Pour) {
                    let clauses = self.parse_comp_clauses()?;
                    args.push(Arg::Pos(Expr::ListComp(Box::new(e), clauses)));
                } else {
                    args.push(Arg::Pos(e));
                }
            }
            if !self.eat(&Tok::Comma) {
                break;
            }
        }
        Ok(args)
    }

    fn parse_subscript(&mut self, obj: Expr) -> Result<Expr, String> {
        let start = if self.at(&Tok::Colon) {
            None
        } else {
            Some(self.parse_expr()?)
        };
        if self.eat(&Tok::Colon) {
            let stop = if self.at(&Tok::Colon) || self.at(&Tok::RBracket) {
                None
            } else {
                Some(self.parse_expr()?)
            };
            let step = if self.eat(&Tok::Colon) {
                if self.at(&Tok::RBracket) {
                    None
                } else {
                    Some(self.parse_expr()?)
                }
            } else {
                None
            };
            return Ok(Expr::Index(
                Box::new(obj),
                Box::new(Expr::Slice(
                    start.map(Box::new),
                    stop.map(Box::new),
                    step.map(Box::new),
                )),
            ));
        }
        let Some(idx) = start else {
            return Err(syntax_err(self.line(), self.col(), "indice attendu"));
        };
        Ok(Expr::Index(Box::new(obj), Box::new(idx)))
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        let line = self.line();
        let tok = self.cur_tok().clone();
        match tok {
            Tok::Int(n) => {
                self.pos += 1;
                Ok(Expr::Int(n))
            }
            Tok::Float(f) => {
                self.pos += 1;
                Ok(Expr::Float(f))
            }
            Tok::Str(s) => {
                self.pos += 1;
                Ok(Expr::Str(s))
            }
            Tok::FStr(raw) => {
                self.pos += 1;
                let parts = parse_fstring(&raw, line)?;
                Ok(Expr::FString(parts))
            }
            Tok::Ident(s) => {
                self.pos += 1;
                Ok(Expr::Name(s))
            }
            Tok::Kw(Kw::Soi) => {
                self.pos += 1;
                Ok(Expr::Name("soi".to_string()))
            }
            Tok::Kw(Kw::Vrai) => {
                self.pos += 1;
                Ok(Expr::Bool(true))
            }
            Tok::Kw(Kw::Faux) => {
                self.pos += 1;
                Ok(Expr::Bool(false))
            }
            Tok::Kw(Kw::Rien) => {
                self.pos += 1;
                Ok(Expr::None)
            }
            Tok::Ellipsis => {
                self.pos += 1;
                Ok(Expr::Ellipsis)
            }
            Tok::LParen => {
                self.pos += 1;
                if self.eat(&Tok::RParen) {
                    return Ok(Expr::Tuple(Vec::new()));
                }
                let first = self.parse_expr()?;
                if self.at_kw(Kw::Pour) {
                    let clauses = self.parse_comp_clauses()?;
                    self.expect(&Tok::RParen, ")")?;
                    return Ok(Expr::ListComp(Box::new(first), clauses));
                }
                if self.eat(&Tok::Comma) {
                    let mut items = vec![first];
                    while !self.at(&Tok::RParen) {
                        items.push(self.parse_expr()?);
                        if !self.eat(&Tok::Comma) {
                            break;
                        }
                    }
                    self.expect(&Tok::RParen, ")")?;
                    Ok(Expr::Tuple(items))
                } else {
                    self.expect(&Tok::RParen, ")")?;
                    Ok(first)
                }
            }
            Tok::LBracket => {
                self.pos += 1;
                if self.eat(&Tok::RBracket) {
                    return Ok(Expr::List(Vec::new()));
                }
                let first = self.parse_expr()?;
                if self.at_kw(Kw::Pour) {
                    let clauses = self.parse_comp_clauses()?;
                    self.expect(&Tok::RBracket, "]")?;
                    return Ok(Expr::ListComp(Box::new(first), clauses));
                }
                let mut items = vec![first];
                while self.eat(&Tok::Comma) {
                    if self.at(&Tok::RBracket) {
                        break;
                    }
                    items.push(self.parse_expr()?);
                }
                self.expect(&Tok::RBracket, "]")?;
                Ok(Expr::List(items))
            }
            Tok::LBrace => {
                self.pos += 1;
                if self.eat(&Tok::RBrace) {
                    return Ok(Expr::Dict(Vec::new()));
                }
                let first = self.parse_expr()?;
                if self.eat(&Tok::Colon) {
                    let value = self.parse_expr()?;
                    if self.at_kw(Kw::Pour) {
                        let clauses = self.parse_comp_clauses()?;
                        self.expect(&Tok::RBrace, "}")?;
                        return Ok(Expr::DictComp(Box::new(first), Box::new(value), clauses));
                    }
                    let mut pairs = vec![(first, value)];
                    while self.eat(&Tok::Comma) {
                        if self.at(&Tok::RBrace) {
                            break;
                        }
                        let k = self.parse_expr()?;
                        self.expect(&Tok::Colon, ":")?;
                        let v = self.parse_expr()?;
                        pairs.push((k, v));
                    }
                    self.expect(&Tok::RBrace, "}")?;
                    Ok(Expr::Dict(pairs))
                } else if self.at_kw(Kw::Pour) {
                    let clauses = self.parse_comp_clauses()?;
                    self.expect(&Tok::RBrace, "}")?;
                    Ok(Expr::SetComp(Box::new(first), clauses))
                } else {
                    let mut items = vec![first];
                    while self.eat(&Tok::Comma) {
                        if self.at(&Tok::RBrace) {
                            break;
                        }
                        items.push(self.parse_expr()?);
                    }
                    self.expect(&Tok::RBrace, "}")?;
                    Ok(Expr::Set(items))
                }
            }
            other => Err(syntax_err(line, self.col(), &format!("expression attendue, trouvé {}", decrire_tok(&other)))),
        }
    }

    fn parse_comp_clauses(&mut self) -> Result<Vec<Clause>, String> {
        let mut clauses = Vec::new();
        loop {
            if self.eat_kw(Kw::Pour) {
                let target = self.parse_for_target()?;
                self.expect_kw(Kw::Dans, "dans")?;
                let iter = self.parse_or()?;
                clauses.push(Clause::For(target, iter));
            } else if self.eat_kw(Kw::Si) {
                let cond = self.parse_expr()?;
                clauses.push(Clause::If(cond));
            } else {
                break;
            }
        }
        if clauses.is_empty() {
            return Err(syntax_err(self.line(), self.col(), "clause de compréhension attendue"));
        }
        Ok(clauses)
    }
}

fn split_fexpr(inner: &str) -> (String, Option<char>, Option<String>) {
    let chars: Vec<char> = inner.chars().collect();
    let mut depth = 0i32;
    let mut in_str: Option<char> = None;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if let Some(q) = in_str {
            if c == '\\' {
                i += 2;
                continue;
            }
            if c == q {
                in_str = None;
            }
        } else {
            match c {
                '\'' | '"' => in_str = Some(c),
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                '!' if depth == 0 && i + 1 < chars.len() && chars[i + 1] != '=' => {
                    let expr: String = chars[..i].iter().collect();
                    let rest: String = chars[i + 1..].iter().collect();
                    let mut conv = None;
                    let mut spec = None;
                    let mut rchars = rest.chars();
                    if let Some(ch) = rchars.next() {
                        conv = Some(ch);
                        let remaining: String = rchars.as_str().to_string();
                        if let Some(stripped) = remaining.strip_prefix(':') {
                            spec = Some(stripped.to_string());
                        }
                    }
                    return (expr, conv, spec);
                }
                ':' if depth == 0 => {
                    let expr: String = chars[..i].iter().collect();
                    let spec: String = chars[i + 1..].iter().collect();
                    return (expr, None, Some(spec));
                }
                _ => {}
            }
        }
        i += 1;
    }
    (inner.to_string(), None, None)
}

pub fn parse_fstring(raw: &str, line: u32) -> Result<Vec<FPart>, String> {
    let chars: Vec<char> = raw.chars().collect();
    let mut parts = Vec::new();
    let mut lit = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '{' && i + 1 < chars.len() && chars[i + 1] == '{' {
            lit.push('{');
            i += 2;
        } else if c == '}' && i + 1 < chars.len() && chars[i + 1] == '}' {
            lit.push('}');
            i += 2;
        } else if c == '{' {
            if !lit.is_empty() {
                parts.push(FPart::Lit(unescape(&lit)));
                lit.clear();
            }
            let mut depth = 1i32;
            let mut j = i + 1;
            let mut in_str: Option<char> = None;
            let mut end = None;
            while j < chars.len() {
                let ch = chars[j];
                if let Some(q) = in_str {
                    if ch == '\\' {
                        j += 2;
                        continue;
                    }
                    if ch == q {
                        in_str = None;
                    }
                } else if ch == '\'' || ch == '"' {
                    in_str = Some(ch);
                } else if ch == '{' {
                    depth += 1;
                } else if ch == '}' {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(j);
                        break;
                    }
                }
                j += 1;
            }
            let end = end.ok_or_else(|| syntax_err(line, 1, "accolade non fermée dans une f-chaîne"))?;
            let inner: String = chars[i + 1..end].iter().collect();
            let (expr_src, conv, spec) = split_fexpr(&inner);
            let expr_src = expr_src.trim();
            if expr_src.is_empty() {
                return Err(syntax_err(line, 1, "expression vide dans une f-chaîne"));
            }
            let toks = Lexer::new(expr_src)
                .tokenize()
                .map_err(|e| syntax_err(line, 1, &format!("dans une f-chaîne : {}", e.msg)))?;
            let mut p = Parser::new(toks);
            let expr = p
                .parse_expr()
                .map_err(|e| format!("{} (dans une f-chaîne)", e))?;
            while p.eat(&Tok::Newline) {}
            if !p.at(&Tok::Eof) {
                return Err(syntax_err(line, 1, "expression invalide dans une f-chaîne"));
            }
            parts.push(FPart::Val { expr, conv, spec });
            i = end + 1;
        } else if c == '}' {
            return Err(syntax_err(line, 1, "accolade « } » seule dans une f-chaîne"));
        } else {
            lit.push(c);
            i += 1;
        }
    }
    if !lit.is_empty() {
        parts.push(FPart::Lit(unescape(&lit)));
    }
    Ok(parts)
}

#[derive(Clone, Debug)]
enum Pat {
    Wild,
    Capture(String),
    Lit(Expr),
    Tuple(Vec<Pat>),
    List(Vec<Pat>),
    Or(Vec<Pat>),
    As(Box<Pat>, String),
}

pub fn parse_expression_source(source: &str) -> Result<Expr, String> {
    let toks = Lexer::new(source)
        .tokenize()
        .map_err(|e| format!("ErreurSyntaxe: ligne {}, colonne {}: {}", e.line, e.col, e.msg))?;
    let mut p = Parser::new(toks);
    let expr = p.parse_expr()?;
    while p.eat(&Tok::Newline) {}
    if !p.at(&Tok::Eof) {
        return Err(syntax_err(p.line(), p.col(), "texte en trop après l'expression"));
    }
    Ok(expr)
}

pub fn parse_source(source: &str) -> Result<Vec<Stmt>, String> {
    let toks = Lexer::new(source)
        .tokenize()
        .map_err(|e| format!("ErreurSyntaxe: ligne {}, colonne {}: {}", e.line, e.col, e.msg))?;
    let mut p = Parser::new(toks);
    p.program()
}
