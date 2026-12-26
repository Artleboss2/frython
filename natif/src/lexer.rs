//! Analyse lexicale : indentation, mots-clés français, chaînes, f-chaînes.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kw {
    Si, Sinonsi, Sinon, Tantque, Pour, Dans, Casser, Continuer, Passer,
    Def, Retourner, Classe, Soi, Lambda, Vrai, Faux, Rien,
    Et, Ou, Non, Est, Importer, De, Comme, Essayer, Sauf, Enfin,
    Lever, Affirmer, Global, Nonlocal, Supprimer, Rendement, Asynchrone,
    Attendre, Avec,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Int(i64),
    Float(f64),
    Str(String),
    FStr(String),
    Ident(String),
    Kw(Kw),
    Plus, Minus, Star, StarStar, Slash, SlashSlash, Percent,
    Amp, Pipe, Caret, Tilde, LShift, RShift,
    Eq, EqEq, NotEq, Lt, Le, Gt, Ge,
    PlusEq, MinusEq, StarEq, StarStarEq, SlashEq, SlashSlashEq, PercentEq,
    AmpEq, PipeEq, CaretEq, LShiftEq, RShiftEq, AtEq,
    Walrus, Arrow, Ellipsis,
    LParen, RParen, LBracket, RBracket, LBrace, RBrace,
    Comma, Colon, Dot, Semi, At,
    Newline, Indent, Dedent, Eof,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub line: u32,
    /// Colonne de départ du jeton (1 = premier caractère de la ligne).
    pub col: u32,
}

#[derive(Clone, Debug)]
pub struct LexError {
    pub msg: String,
    pub line: u32,
    pub col: u32,
}

pub fn keyword(s: &str) -> Option<Kw> {
    Some(match s {
        "si" | "if" => Kw::Si,
        "sinonsi" | "elif" => Kw::Sinonsi,
        "sinon" | "else" => Kw::Sinon,
        "tantque" | "while" => Kw::Tantque,
        "pour" | "for" => Kw::Pour,
        "dans" | "in" => Kw::Dans,
        "casser" | "break" => Kw::Casser,
        "continuer" | "continue" => Kw::Continuer,
        "passer" | "pass" => Kw::Passer,
        "déf" | "def" => Kw::Def,
        "retourner" | "return" => Kw::Retourner,
        "classe" | "class" => Kw::Classe,
        "soi" | "self" => Kw::Soi,
        "lambda" => Kw::Lambda,
        "Vrai" | "True" => Kw::Vrai,
        "Faux" | "False" => Kw::Faux,
        "Rien" | "None" => Kw::Rien,
        "et" | "and" => Kw::Et,
        "ou" | "or" => Kw::Ou,
        "non" | "not" => Kw::Non,
        "est" | "is" => Kw::Est,
        "importer" | "import" => Kw::Importer,
        "de" | "depuis" | "from" => Kw::De,
        "comme" | "as" => Kw::Comme,
        "essayer" | "try" => Kw::Essayer,
        "sauf" | "except" => Kw::Sauf,
        "enfin" | "finalement" | "finally" => Kw::Enfin,
        "lever" | "raise" => Kw::Lever,
        "affirmer" | "assert" => Kw::Affirmer,
        "global" => Kw::Global,
        "nonlocal" | "nonlocalise" => Kw::Nonlocal,
        "supprimer" | "del" => Kw::Supprimer,
        "rendement" | "yield" => Kw::Rendement,
        "asynchrone" | "async" => Kw::Asynchrone,
        "attendre" | "await" => Kw::Attendre,
        "avec" | "with" => Kw::Avec,
        _ => return None,
    })
}

pub struct Lexer {
    src: Vec<char>,
    pos: usize,
    line: u32,
    col: u32,
    indents: Vec<usize>,
    at_line_start: bool,
    depth: i32,
    pub toks: Vec<Token>,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Lexer {
            src: source.chars().collect(),
            pos: 0,
            line: 1,
            col: 0,
            indents: vec![0],
            at_line_start: true,
            depth: 0,
            toks: Vec::new(),
        }
    }

    fn peek(&self) -> Option<char> {
        self.src.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.src.get(self.pos + offset).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.src.get(self.pos).copied()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.col = 0;
        } else if c == '\t' {
            self.col = (self.col / 4 + 1) * 4;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn push(&mut self, tok: Tok, line: u32, col: u32) {
        self.toks.push(Token { tok, line, col: col.max(1) });
    }

    fn last_is_statement_end(&self) -> bool {
        matches!(self.toks.last().map(|t| &t.tok), None | Some(Tok::Newline) | Some(Tok::Indent) | Some(Tok::Dedent) | Some(Tok::Semi))
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>, LexError> {
        loop {
            if self.at_line_start && self.depth == 0 {
                self.handle_indentation()?;
                if self.pos >= self.src.len() {
                    break;
                }
            }
            let Some(c) = self.peek() else { break };
            let line = self.line;
            let col = self.col + 1;
            match c {
                ' ' | '\t' => {
                    self.bump();
                }
                '\r' => {
                    self.bump();
                }
                '\n' => {
                    self.bump();
                    if self.depth == 0 {
                        if !self.last_is_statement_end() {
                            self.push(Tok::Newline, line, col);
                        }
                        self.at_line_start = true;
                    }
                }
                '\\' => {
                    // Continuation de ligne explicite.
                    if matches!(self.peek_at(1), Some('\n') | Some('\r')) {
                        self.bump();
                        if self.peek() == Some('\r') {
                            self.bump();
                        }
                        if self.peek() == Some('\n') {
                            self.bump();
                        }
                    } else {
                        return Err(self.err_at("caractère « \\ » inattendu", line, col));
                    }
                }
                '#' => {
                    while let Some(ch) = self.peek() {
                        if ch == '\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                '"' | '\'' => {
                    let tok = self.read_string(c, false, false)?;
                    self.push(tok, line, col);
                }
                '0'..='9' => {
                    let tok = self.read_number()?;
                    self.push(tok, line, col);
                }
                c if c.is_alphabetic() || c == '_' => {
                    // Préfixe de chaîne : f"...", r"...", fr"...", rf"..."
                    let next = self.peek_at(1);
                    let lower = c.to_ascii_lowercase();
                    if (lower == 'f' || lower == 'r') && matches!(next, Some('"') | Some('\'')) {
                        self.bump();
                        let Some(q) = self.peek() else { break };
                        let tok = self.read_string(q, lower == 'r', lower == 'f')?;
                        self.push(tok, line, col);
                        continue;
                    }
                    if (lower == 'f' || lower == 'r')
                        && matches!(self.peek_at(1).map(|x| x.to_ascii_lowercase()), Some('f') | Some('r'))
                        && matches!(self.peek_at(2), Some('"') | Some('\''))
                    {
                        let raw = lower == 'r' || self.peek_at(1).map(|x| x.to_ascii_lowercase()) == Some('r');
                        let is_f = true;
                        self.bump();
                        self.bump();
                        let Some(q) = self.peek() else { break };
                        let tok = self.read_string(q, raw, is_f)?;
                        self.push(tok, line, col);
                        continue;
                    }
                    let tok = self.read_ident();
                    self.push(tok, line, col);
                }
                _ => {
                    let tok = self.read_operator()?;
                    match tok {
                        Tok::LParen | Tok::LBracket | Tok::LBrace => self.depth += 1,
                        Tok::RParen | Tok::RBracket | Tok::RBrace => {
                            self.depth = (self.depth - 1).max(0)
                        }
                        _ => {}
                    }
                    self.push(tok, line, col);
                }
            }
        }
        if !self.last_is_statement_end() {
            self.push(Tok::Newline, self.line, self.col + 1);
        }
        let line = self.line;
        let col = self.col + 1;
        while self.indents.len() > 1 {
            self.indents.pop();
            self.push(Tok::Dedent, line, col);
        }
        self.push(Tok::Eof, line, col);
        Ok(self.toks)
    }

    fn err_at(&self, msg: &str, line: u32, col: u32) -> LexError {
        LexError { msg: msg.to_string(), line, col: col.max(1) }
    }

    fn handle_indentation(&mut self) -> Result<(), LexError> {
        loop {
            let mut col = 0usize;
            while let Some(c) = self.peek() {
                match c {
                    ' ' => {
                        col += 1;
                        self.bump();
                    }
                    '\t' => {
                        col = (col / 4 + 1) * 4;
                        self.bump();
                    }
                    _ => break,
                }
            }
            match self.peek() {
                None => return Ok(()),
                Some('\n') => {
                    self.bump();
                    continue;
                }
                Some('\r') => {
                    self.bump();
                    continue;
                }
                Some('#') => {
                    while let Some(ch) = self.peek() {
                        if ch == '\n' {
                            break;
                        }
                        self.bump();
                    }
                    continue;
                }
                _ => {}
            }
            let line = self.line;
            let colonne = (self.col + 1) as u32;
            let top = *self.indents.last().unwrap_or(&0);
            if col > top {
                self.indents.push(col);
                self.push(Tok::Indent, line, colonne);
            } else if col < top {
                while *self.indents.last().unwrap_or(&0) > col {
                    self.indents.pop();
                    self.push(Tok::Dedent, line, colonne);
                }
                if *self.indents.last().unwrap_or(&0) != col {
                    return Err(self.err_at("indentation incorrecte", line, colonne));
                }
            }
            self.at_line_start = false;
            return Ok(());
        }
    }

    fn read_ident(&mut self) -> Tok {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' {
                s.push(c);
                self.bump();
            } else {
                break;
            }
        }
        if let Some(k) = keyword(&s) {
            Tok::Kw(k)
        } else {
            Tok::Ident(s)
        }
    }

    fn read_number(&mut self) -> Result<Tok, LexError> {
        let line = self.line;
        let col = self.col + 1;
        let mut s = String::new();
        if self.peek() == Some('0') {
            if let Some(prefix) = self.peek_at(1) {
                let p = prefix.to_ascii_lowercase();
                if p == 'x' || p == 'b' || p == 'o' {
                    self.bump();
                    self.bump();
                    let mut digits = String::new();
                    while let Some(c) = self.peek() {
                        if c.is_ascii_alphanumeric() || c == '_' {
                            digits.push(c);
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    let clean: String = digits.chars().filter(|c| *c != '_').collect();
                    let radix = match p {
                        'x' => 16,
                        'b' => 2,
                        _ => 8,
                    };
                    return i64::from_str_radix(&clean, radix)
                        .map(Tok::Int)
                        .map_err(|_| self.err_at("nombre invalide", line, col));
                }
            }
        }
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '_' {
                if c != '_' {
                    s.push(c);
                }
                self.bump();
            } else {
                break;
            }
        }
        let mut is_float = false;
        if self.peek() == Some('.') && self.peek_at(1).map(|c| c.is_ascii_digit()).unwrap_or(false) {
            is_float = true;
            s.push('.');
            self.bump();
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() || c == '_' {
                    if c != '_' {
                        s.push(c);
                    }
                    self.bump();
                } else {
                    break;
                }
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            let mut look = 1;
            if matches!(self.peek_at(look), Some('+') | Some('-')) {
                look += 1;
            }
            if self.peek_at(look).map(|c| c.is_ascii_digit()).unwrap_or(false) {
                is_float = true;
                s.push(self.bump().unwrap());
                if matches!(self.peek(), Some('+') | Some('-')) {
                    s.push(self.bump().unwrap());
                }
                while let Some(c) = self.peek() {
                    if c.is_ascii_digit() {
                        s.push(c);
                        self.bump();
                    } else {
                        break;
                    }
                }
            }
        }
        if is_float {
            s.parse::<f64>()
                .map(Tok::Float)
                .map_err(|_| self.err_at("nombre décimal invalide", line, col))
        } else {
            match s.parse::<i64>() {
                Ok(v) => Ok(Tok::Int(v)),
                Err(_) => s
                    .parse::<f64>()
                    .map(Tok::Float)
                    .map_err(|_| self.err_at("nombre invalide", line, col)),
            }
        }
    }

    fn read_string(&mut self, quote: char, raw: bool, is_f: bool) -> Result<Tok, LexError> {
        let line = self.line;
        let col = self.col + 1;
        let mut s = String::new();
        let triple = self.peek() == Some(quote) && self.peek_at(1) == Some(quote) && self.peek_at(2) == Some(quote);
        if triple {
            self.bump();
            self.bump();
            self.bump();
        } else {
            self.bump();
        }
        loop {
            let Some(c) = self.bump() else {
                return Err(self.err_at("chaîne de caractères non fermée", line, col));
            };
            if triple {
                if c == quote && self.peek() == Some(quote) && self.peek_at(1) == Some(quote) {
                    self.bump();
                    self.bump();
                    break;
                }
            } else if c == quote {
                break;
            }
            if c == '\n' && !triple {
                return Err(self.err_at("chaîne de caractères non fermée", line, col));
            }
            if c == '\\' && !raw {
                let Some(e) = self.bump() else {
                    return Err(self.err_at("chaîne de caractères non fermée", line, col));
                };
                s.push('\\');
                s.push(e);
            } else {
                s.push(c);
            }
        }
        if is_f {
            Ok(Tok::FStr(s))
        } else if raw {
            Ok(Tok::Str(s))
        } else {
            Ok(Tok::Str(unescape(&s)))
        }
    }

    fn read_operator(&mut self) -> Result<Tok, LexError> {
        let line = self.line;
        let col = self.col + 1;
        let Some(c) = self.peek() else { return Err(self.err_at("caractère inattendu", line, col)); };
        let n = self.peek_at(1);
        let n2 = self.peek_at(2);
        let take = |lexer: &mut Lexer, count: usize| {
            for _ in 0..count {
                lexer.bump();
            }
        };
        let three = |a: char, b: char, d: char| c_match(c, n, n2, a, b, d);
        let two = |a: char, b: char| c == a && n == Some(b);
        let tok = if three('.', '.', '.') { take(self, 3); Tok::Ellipsis }
        else if three('*', '*', '=') { take(self, 3); Tok::StarStarEq }
        else if three('/', '/', '=') { take(self, 3); Tok::SlashSlashEq }
        else if three('<', '<', '=') { take(self, 3); Tok::LShiftEq }
        else if three('>', '>', '=') { take(self, 3); Tok::RShiftEq }
        else if two('*', '*') { take(self, 2); Tok::StarStar }
        else if two('/', '/') { take(self, 2); Tok::SlashSlash }
        else if two('=', '=') { take(self, 2); Tok::EqEq }
        else if two('!', '=') { take(self, 2); Tok::NotEq }
        else if two('<', '=') { take(self, 2); Tok::Le }
        else if two('>', '=') { take(self, 2); Tok::Ge }
        else if two('<', '<') { take(self, 2); Tok::LShift }
        else if two('>', '>') { take(self, 2); Tok::RShift }
        else if two('@', '=') { take(self, 2); Tok::AtEq }
        else if two(':', '=') { take(self, 2); Tok::Walrus }
        else if two('-', '>') { take(self, 2); Tok::Arrow }
        else if two('+', '=') { take(self, 2); Tok::PlusEq }
        else if two('-', '=') { take(self, 2); Tok::MinusEq }
        else if two('*', '=') { take(self, 2); Tok::StarEq }
        else if two('/', '=') { take(self, 2); Tok::SlashEq }
        else if two('%', '=') { take(self, 2); Tok::PercentEq }
        else if two('&', '=') { take(self, 2); Tok::AmpEq }
        else if two('|', '=') { take(self, 2); Tok::PipeEq }
        else if two('^', '=') { take(self, 2); Tok::CaretEq }
        else {
            let t = match c {
                '+' => Tok::Plus,
                '-' => Tok::Minus,
                '*' => Tok::Star,
                '/' => Tok::Slash,
                '%' => Tok::Percent,
                '&' => Tok::Amp,
                '|' => Tok::Pipe,
                '^' => Tok::Caret,
                '~' => Tok::Tilde,
                '=' => Tok::Eq,
                '<' => Tok::Lt,
                '>' => Tok::Gt,
                '(' => Tok::LParen,
                ')' => Tok::RParen,
                '[' => Tok::LBracket,
                ']' => Tok::RBracket,
                '{' => Tok::LBrace,
                '}' => Tok::RBrace,
                ',' => Tok::Comma,
                ':' => Tok::Colon,
                '.' => Tok::Dot,
                ';' => Tok::Semi,
                '@' => Tok::At,
                _ => return Err(self.err_at(&format!("caractère inattendu « {} »", c), line, col)),
            };
            self.bump();
            t
        };
        Ok(tok)
    }
}

fn c_match(c: char, n: Option<char>, n2: Option<char>, a: char, b: char, d: char) -> bool {
    c == a && n == Some(b) && n2 == Some(d)
}

/// Interprète les séquences d'échappement d'une chaîne (hors chaînes brutes).
pub fn unescape(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c != '\\' || i + 1 >= chars.len() {
            out.push(c);
            i += 1;
            continue;
        }
        let e = chars[i + 1];
        i += 2;
        match e {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            '\\' => out.push('\\'),
            '\'' => out.push('\''),
            '"' => out.push('"'),
            '0' => out.push('\0'),
            'a' => out.push('\x07'),
            'b' => out.push('\x08'),
            'f' => out.push('\x0c'),
            'v' => out.push('\x0b'),
            'x' => {
                if i + 1 < chars.len() {
                    let hex: String = chars[i..i + 2].iter().collect();
                    if let Ok(v) = u8::from_str_radix(&hex, 16) {
                        out.push(v as char);
                        i += 2;
                        continue;
                    }
                }
                out.push('\\');
                out.push('x');
            }
            'u' | 'U' => {
                let len = if e == 'u' { 4 } else { 8 };
                if i + len <= chars.len() {
                    let hex: String = chars[i..i + len].iter().collect();
                    if let Ok(v) = u32::from_str_radix(&hex, 16) {
                        if let Some(ch) = char::from_u32(v) {
                            out.push(ch);
                            i += len;
                            continue;
                        }
                    }
                }
                out.push('\\');
                out.push(e);
            }
            '\n' => {}
            other => {
                out.push('\\');
                out.push(other);
            }
        }
    }
    out
}
