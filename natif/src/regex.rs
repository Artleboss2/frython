//! Moteur d'expressions régulières léger, sans dépendance externe.
//!
//! Syntaxe prise en charge : littéraux, `.`, classes `[a-z]` / `[^...]`,
//! `\d \D \w \W \s \S \b \B`, ancres `^` `$`, groupes `(...)` et `(?:...)`,
//! alternatives `|`, quantificateurs `* + ? {m} {m,} {m,n}` (gourmands ou
//! paresseux avec `?`). Le moteur travaille sur les octets (UTF-8) : les
//! littéraux accentués correspondent à leur séquence UTF-8 complète.

#[derive(Clone, Debug)]
enum ClassItem {
    Range(u8, u8),
    Digit(bool),
    Word(bool),
    Space(bool),
}

#[derive(Clone, Debug)]
enum Node {
    Empty,
    Char(u8),
    Any,
    Class(bool, Vec<ClassItem>),
    Start,
    End,
    WordB(bool),
    Seq(Vec<Node>),
    Alt(Vec<Node>),
    Repeat(Box<Node>, usize, Option<usize>, bool),
    Group(Option<usize>, Box<Node>),
}

#[derive(Clone, Debug)]
enum Inst {
    Char(u8),
    Any,
    Class(bool, Vec<ClassItem>),
    Start,
    End,
    WordB(bool),
    Split(usize, usize),
    Jump(usize),
    Save(usize),
    Match,
}

pub struct Regex {
    source: String,
    prog: Vec<Inst>,
    n_groups: usize,
    n_caps: usize,
    anchored: bool,
}

struct Parser<'a> {
    p: &'a [u8],
    i: usize,
    groups: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.p.get(self.i).copied()
    }
    fn eat(&mut self, b: u8) -> bool {
        if self.peek() == Some(b) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn parse_alt(&mut self) -> Result<Node, String> {
        let mut parts = vec![self.parse_seq()?];
        while self.eat(b'|') {
            parts.push(self.parse_seq()?);
        }
        if parts.len() == 1 {
            Ok(parts.pop().unwrap())
        } else {
            Ok(Node::Alt(parts))
        }
    }
    fn parse_seq(&mut self) -> Result<Node, String> {
        let mut items = Vec::new();
        while let Some(b) = self.peek() {
            if b == b')' || b == b'|' {
                break;
            }
            let atom = self.parse_atom()?;
            let node = self.parse_quant(atom)?;
            items.push(node);
        }
        if items.is_empty() {
            Ok(Node::Empty)
        } else if items.len() == 1 {
            Ok(items.pop().unwrap())
        } else {
            Ok(Node::Seq(items))
        }
    }
    fn parse_quant(&mut self, atom: Node) -> Result<Node, String> {
        let (min, max) = match self.peek() {
            Some(b'*') => {
                self.i += 1;
                (0, None)
            }
            Some(b'+') => {
                self.i += 1;
                (1, None)
            }
            Some(b'?') => {
                self.i += 1;
                (0, Some(1))
            }
            Some(b'{') => {
                let save = self.i;
                if let Some((lo, hi)) = self.parse_braces() {
                    (lo, hi)
                } else {
                    self.i = save;
                    return Ok(atom);
                }
            }
            _ => return Ok(atom),
        };
        let greedy = !self.eat(b'?');
        Ok(Node::Repeat(Box::new(atom), min, max, greedy))
    }
    fn parse_braces(&mut self) -> Option<(usize, Option<usize>)> {
        self.i += 1; // {
        let lo = self.read_number()?;
        if self.eat(b'}') {
            return Some((lo, Some(lo)));
        }
        if !self.eat(b',') {
            return None;
        }
        if self.eat(b'}') {
            return Some((lo, None));
        }
        let hi = self.read_number()?;
        if !self.eat(b'}') {
            return None;
        }
        if hi < lo {
            return None;
        }
        Some((lo, Some(hi)))
    }
    fn read_number(&mut self) -> Option<usize> {
        let start = self.i;
        let mut n = 0usize;
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                n = n.checked_mul(10)?.checked_add((b - b'0') as usize)?;
                self.i += 1;
            } else {
                break;
            }
        }
        if self.i == start {
            None
        } else {
            Some(n)
        }
    }
    fn parse_atom(&mut self) -> Result<Node, String> {
        let b = self.peek().ok_or_else(|| "motif incomplet".to_string())?;
        match b {
            b'(' => {
                self.i += 1;
                let cap = if self.p.get(self.i) == Some(&b'?') && self.p.get(self.i + 1) == Some(&b':') {
                    self.i += 2;
                    None
                } else {
                    self.groups += 1;
                    Some(self.groups)
                };
                let inner = self.parse_alt()?;
                if !self.eat(b')') {
                    return Err("parenthèse fermante manquante".to_string());
                }
                Ok(Node::Group(cap, Box::new(inner)))
            }
            b'[' => self.parse_class(),
            b'.' => {
                self.i += 1;
                Ok(Node::Any)
            }
            b'^' => {
                self.i += 1;
                Ok(Node::Start)
            }
            b'$' => {
                self.i += 1;
                Ok(Node::End)
            }
            b'\\' => self.parse_escape(),
            b'*' | b'+' | b'?' => Err("quantificateur sans élément avant".to_string()),
            _ => {
                self.i += 1;
                Ok(Node::Char(b))
            }
        }
    }
    fn parse_escape(&mut self) -> Result<Node, String> {
        self.i += 1; // backslash
        let b = self.peek().ok_or_else(|| "échappement incomplet".to_string())?;
        self.i += 1;
        Ok(match b {
            b'd' => Node::Class(false, vec![ClassItem::Digit(false)]),
            b'D' => Node::Class(false, vec![ClassItem::Digit(true)]),
            b'w' => Node::Class(false, vec![ClassItem::Word(false)]),
            b'W' => Node::Class(false, vec![ClassItem::Word(true)]),
            b's' => Node::Class(false, vec![ClassItem::Space(false)]),
            b'S' => Node::Class(false, vec![ClassItem::Space(true)]),
            b'b' => Node::WordB(true),
            b'B' => Node::WordB(false),
            b'n' => Node::Char(b'\n'),
            b't' => Node::Char(b'\t'),
            b'r' => Node::Char(b'\r'),
            other => Node::Char(other),
        })
    }
    fn parse_class(&mut self) -> Result<Node, String> {
        self.i += 1; // [
        let neg = self.eat(b'^');
        let mut items = Vec::new();
        let mut first = true;
        loop {
            let Some(b) = self.peek() else {
                return Err("crochet fermant manquant".to_string());
            };
            if b == b']' && !first {
                self.i += 1;
                break;
            }
            first = false;
            let item = self.parse_class_item()?;
            if let ClassItem::Range(lo, hi) = item {
                if self.peek() == Some(b'-') && self.p.get(self.i + 1).map(|c| *c != b']').unwrap_or(false) {
                    self.i += 1;
                    let item2 = self.parse_class_item()?;
                    if let ClassItem::Range(hi2, _) = item2 {
                        items.push(ClassItem::Range(lo, hi2.max(lo)));
                    } else {
                        items.push(ClassItem::Range(lo, hi));
                        items.push(ClassItem::Range(b'-', b'-'));
                        items.push(item2);
                    }
                } else {
                    items.push(ClassItem::Range(lo, hi));
                }
            } else {
                items.push(item);
            }
        }
        Ok(Node::Class(neg, items))
    }
    fn parse_class_item(&mut self) -> Result<ClassItem, String> {
        let b = self.peek().ok_or_else(|| "classe incomplète".to_string())?;
        self.i += 1;
        if b != b'\\' {
            return Ok(ClassItem::Range(b, b));
        }
        let e = self.peek().ok_or_else(|| "échappement incomplet".to_string())?;
        self.i += 1;
        Ok(match e {
            b'd' => ClassItem::Digit(false),
            b'D' => ClassItem::Digit(true),
            b'w' => ClassItem::Word(false),
            b'W' => ClassItem::Word(true),
            b's' => ClassItem::Space(false),
            b'S' => ClassItem::Space(true),
            b'n' => ClassItem::Range(b'\n', b'\n'),
            b't' => ClassItem::Range(b'\t', b'\t'),
            b'r' => ClassItem::Range(b'\r', b'\r'),
            other => ClassItem::Range(other, other),
        })
    }
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn class_match(neg: bool, items: &[ClassItem], b: u8) -> bool {
    let mut hit = false;
    for it in items {
        let m = match it {
            ClassItem::Range(lo, hi) => b >= *lo && b <= *hi,
            ClassItem::Digit(c) => b.is_ascii_digit() != *c,
            ClassItem::Word(c) => is_word(b) != *c,
            ClassItem::Space(c) => b.is_ascii_whitespace() != *c,
        };
        if m {
            hit = true;
            break;
        }
    }
    hit != neg
}

fn emit(node: &Node, prog: &mut Vec<Inst>) {
    match node {
        Node::Empty => {}
        Node::Char(c) => prog.push(Inst::Char(*c)),
        Node::Any => prog.push(Inst::Any),
        Node::Class(n, items) => prog.push(Inst::Class(*n, items.clone())),
        Node::Start => prog.push(Inst::Start),
        Node::End => prog.push(Inst::End),
        Node::WordB(v) => prog.push(Inst::WordB(*v)),
        Node::Group(cap, inner) => {
            if let Some(g) = cap {
                prog.push(Inst::Save(2 * g));
                emit(inner, prog);
                prog.push(Inst::Save(2 * g + 1));
            } else {
                emit(inner, prog);
            }
        }
        Node::Seq(items) => {
            for it in items {
                emit(it, prog);
            }
        }
        Node::Alt(parts) => {
            let mut jumps = Vec::new();
            for (k, part) in parts.iter().enumerate() {
                if k + 1 < parts.len() {
                    let sp = prog.len();
                    prog.push(Inst::Split(sp + 1, 0));
                    emit(part, prog);
                    let jp = prog.len();
                    prog.push(Inst::Jump(0));
                    jumps.push(jp);
                    let next = prog.len();
                    prog[sp] = Inst::Split(sp + 1, next);
                } else {
                    emit(part, prog);
                }
            }
            let end = prog.len();
            for jp in jumps {
                prog[jp] = Inst::Jump(end);
            }
        }
        Node::Repeat(inner, min, max, greedy) => {
            for _ in 0..*min {
                emit(inner, prog);
            }
            match max {
                None => {
                    let l1 = prog.len();
                    let sp = prog.len();
                    prog.push(if *greedy { Inst::Split(sp + 1, 0) } else { Inst::Split(0, sp + 1) });
                    emit(inner, prog);
                    prog.push(Inst::Jump(l1));
                    let end = prog.len();
                    prog[sp] = if *greedy { Inst::Split(sp + 1, end) } else { Inst::Split(end, sp + 1) };
                }
                Some(hi) => {
                    let extra = hi.saturating_sub(*min);
                    let mut splits = Vec::new();
                    for _ in 0..extra {
                        let sp = prog.len();
                        prog.push(if *greedy { Inst::Split(sp + 1, 0) } else { Inst::Split(0, sp + 1) });
                        emit(inner, prog);
                        splits.push(sp);
                    }
                    let end = prog.len();
                    for sp in splits {
                        let body = sp + 1;
                        prog[sp] = if *greedy { Inst::Split(body, end) } else { Inst::Split(end, body) };
                    }
                }
            }
        }
    }
}

impl Regex {
    pub fn compile(pattern: &str) -> Result<Regex, String> {
        let mut p = Parser { p: pattern.as_bytes(), i: 0, groups: 0 };
        let root = p.parse_alt()?;
        if p.i < p.p.len() {
            return Err("parenthèse fermante en trop".to_string());
        }
        let n_groups = p.groups;
        if n_groups > 15 {
            return Err("trop de groupes de capture (maximum 15)".to_string());
        }
        let mut prog = Vec::new();
        prog.push(Inst::Save(0));
        emit(&root, &mut prog);
        prog.push(Inst::Save(1));
        prog.push(Inst::Match);
        let anchored = matches!(prog.get(1), Some(Inst::Start));
        Ok(Regex {
            source: pattern.to_string(),
            prog,
            n_groups,
            n_caps: 2 * (n_groups + 1),
            anchored,
        })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn group_count(&self) -> usize {
        self.n_groups
    }

    fn exec(&self, mut pc: usize, mut pos: usize, text: &[u8], caps: &mut [usize; 32], steps: &mut u64) -> Option<usize> {
        loop {
            *steps = steps.wrapping_add(1);
            if *steps > 4_000_000 {
                return None;
            }
            match &self.prog[pc] {
                Inst::Char(c) => {
                    if pos < text.len() && text[pos] == *c {
                        pos += 1;
                        pc += 1;
                    } else {
                        return None;
                    }
                }
                Inst::Any => {
                    if pos < text.len() && text[pos] != b'\n' {
                        pos += 1;
                        pc += 1;
                    } else {
                        return None;
                    }
                }
                Inst::Class(neg, items) => {
                    if pos < text.len() && class_match(*neg, items, text[pos]) {
                        pos += 1;
                        pc += 1;
                    } else {
                        return None;
                    }
                }
                Inst::Start => {
                    if pos != 0 {
                        return None;
                    }
                    pc += 1;
                }
                Inst::End => {
                    if pos != text.len() {
                        return None;
                    }
                    pc += 1;
                }
                Inst::WordB(positive) => {
                    let left = pos > 0 && is_word(text[pos - 1]);
                    let right = pos < text.len() && is_word(text[pos]);
                    if (left != right) != *positive {
                        return None;
                    }
                    pc += 1;
                }
                Inst::Jump(t) => {
                    pc = *t;
                }
                Inst::Split(a, b) => {
                    let saved = *caps;
                    if let Some(r) = self.exec(*a, pos, text, caps, steps) {
                        return Some(r);
                    }
                    *caps = saved;
                    pc = *b;
                }
                Inst::Save(slot) => {
                    caps[*slot] = pos;
                    pc += 1;
                }
                Inst::Match => return Some(pos),
            }
        }
    }

    /// Cherche la première correspondance à partir de `from` (octets), sans allouer.
    fn find_slots(&self, text: &str, from: usize) -> Option<(usize, usize, [usize; 32])> {
        let bytes = text.as_bytes();
        if from > bytes.len() {
            return None;
        }
        const UNSET: usize = usize::MAX;
        let mut caps = [UNSET; 32];
        if self.anchored {
            if from > 0 {
                return None;
            }
            let mut steps = 0u64;
            if let Some(end) = self.exec(0, 0, bytes, &mut caps, &mut steps) {
                let start = if caps[0] == UNSET { 0 } else { caps[0] };
                return Some((start, end, caps));
            }
            return None;
        }
        for start in from..=bytes.len() {
            caps[..self.n_caps].fill(UNSET);
            let mut steps = 0u64;
            if let Some(end) = self.exec(0, start, bytes, &mut caps, &mut steps) {
                let real_start = if caps[0] == UNSET { start } else { caps[0] };
                return Some((real_start, end, caps));
            }
        }
        None
    }

    /// Cherche la première correspondance à partir de `from` (octets).
    /// Retourne (début, fin, captures) où les captures sont des positions en octets.
    pub fn find_from(&self, text: &str, from: usize) -> Option<(usize, usize, Vec<Option<usize>>)> {
        const UNSET: usize = usize::MAX;
        let (start, end, caps) = self.find_slots(text, from)?;
        let out = caps[..self.n_caps]
            .iter()
            .map(|&x| if x == UNSET { None } else { Some(x) })
            .collect();
        Some((start, end, out))
    }

    /// Remplit `out` avec les plages d'octets des groupes, sans allouer si la capacité suffit.
    pub fn capture_ranges_into(&self, text: &str, out: &mut Vec<Option<(usize, usize)>>) -> bool {
        const UNSET: usize = usize::MAX;
        let Some((_, _, caps)) = self.find_slots(text, 0) else { return false };
        out.clear();
        for g in 0..=self.n_groups {
            let val = match (caps.get(2 * g).copied().filter(|&x| x != UNSET), caps.get(2 * g + 1).copied().filter(|&x| x != UNSET)) {
                (Some(a), Some(b)) if Self::slice_range(text, a, b).is_some() => Some((a, b)),
                _ => None,
            };
            out.push(val);
        }
        true
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.find_from(text, 0).is_some()
    }

    fn slice_range(text: &str, a: usize, b: usize) -> Option<&str> {
        if a <= b && b <= text.len() && text.is_char_boundary(a) && text.is_char_boundary(b) {
            Some(&text[a..b])
        } else {
            None
        }
    }

    /// Retourne les groupes capturés (indice 0 = correspondance complète).
    pub fn captures(&self, text: &str) -> Option<Vec<Option<String>>> {
        let (_, _, caps) = self.find_from(text, 0)?;
        let mut out = Vec::with_capacity(self.n_groups + 1);
        for g in 0..=self.n_groups {
            let val = match (caps.get(2 * g).copied().flatten(), caps.get(2 * g + 1).copied().flatten()) {
                (Some(a), Some(b)) => Self::slice_range(text, a, b).map(|s| s.to_string()),
                _ => None,
            };
            out.push(val);
        }
        Some(out)
    }

    /// Retourne les plages d'octets des groupes, sans allouer de chaînes.
    pub fn captures_ranges(&self, text: &str) -> Option<Vec<Option<(usize, usize)>>> {
        let (_, _, caps) = self.find_from(text, 0)?;
        let mut out = Vec::with_capacity(self.n_groups + 1);
        for g in 0..=self.n_groups {
            let val = match (caps.get(2 * g).copied().flatten(), caps.get(2 * g + 1).copied().flatten()) {
                (Some(a), Some(b)) if Self::slice_range(text, a, b).is_some() => Some((a, b)),
                _ => None,
            };
            out.push(val);
        }
        Some(out)
    }

    pub fn find(&self, text: &str) -> Option<String> {
        let (start, end, _) = self.find_from(text, 0)?;
        Self::slice_range(text, start, end).map(|s| s.to_string())
    }

    pub fn find_all(&self, text: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut from = 0usize;
        while from <= text.len() {
            let Some((start, end, _)) = self.find_from(text, from) else { break };
            if let Some(s) = Self::slice_range(text, start, end) {
                out.push(s.to_string());
            }
            if end == start {
                if end >= text.len() {
                    break;
                }
                from = end + 1;
                while from < text.len() && !text.is_char_boundary(from) {
                    from += 1;
                }
            } else {
                from = end;
            }
        }
        out
    }

    pub fn replace(&self, text: &str, replacement: &str) -> String {
        let mut out = String::new();
        let mut last = 0usize;
        let mut from = 0usize;
        loop {
            let Some((start, end, caps)) = self.find_from(text, from) else { break };
            if start < last {
                break;
            }
            out.push_str(&text[last..start]);
            let rep_bytes = replacement.as_bytes();
            let mut i = 0usize;
            while i < rep_bytes.len() {
                if rep_bytes[i] == b'$' && i + 1 < rep_bytes.len() {
                    if rep_bytes[i + 1] == b'$' {
                        out.push('$');
                        i += 2;
                        continue;
                    }
                    if rep_bytes[i + 1].is_ascii_digit() {
                        let g = (rep_bytes[i + 1] - b'0') as usize;
                        if let (Some(a), Some(b)) = (
                            caps.get(2 * g).copied().flatten(),
                            caps.get(2 * g + 1).copied().flatten(),
                        ) {
                            if let Some(s) = Self::slice_range(text, a, b) {
                                out.push_str(s);
                            }
                        }
                        i += 2;
                        continue;
                    }
                }
                let ch = replacement[i..].chars().next().unwrap();
                out.push(ch);
                i += ch.len_utf8();
            }
            last = end;
            if end == start {
                if end >= text.len() {
                    break;
                }
                let ch = text[end..].chars().next().unwrap();
                out.push(ch);
                last = end + ch.len_utf8();
                from = last;
            } else {
                from = end;
            }
        }
        out.push_str(&text[last.min(text.len())..]);
        out
    }

    pub fn split(&self, text: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut last = 0usize;
        let mut from = 0usize;
        loop {
            let Some((start, end, _)) = self.find_from(text, from) else { break };
            out.push(text[last..start].to_string());
            last = end;
            if end == start {
                if end >= text.len() {
                    break;
                }
                from = end + 1;
                while from < text.len() && !text.is_char_boundary(from) {
                    from += 1;
                }
            } else {
                from = end;
            }
        }
        out.push(text[last.min(text.len())..].to_string());
        out
    }
}
