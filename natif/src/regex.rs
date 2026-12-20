//! Moteur d'expressions régulières léger, sans dépendance externe.
//!
//! Syntaxe prise en charge : littéraux, `.`, classes `[a-z]` / `[^...]`,
//! `\d \D \w \W \s \S \b \B`, ancres `^` `$`, groupes `(...)` et `(?:...)`,
//! alternatives `|`, quantificateurs `* + ? {m} {m,} {m,n}` (gourmands ou
//! paresseux avec `?`).
//!
//! Le texte ASCII (cas courant, notamment les journaux) est parcouru octet par
//! octet sans allocation. Dès que le texte contient de l'UTF-8 non ASCII, le
//! moteur bascule sur une exécution par caractères : `.`, les classes et les
//! ancres de mot respectent les caractères accentués et aucune position de
//! coupe ne tombe au milieu d'un caractère.

#[derive(Clone, Copy, Debug)]
enum ClassItem {
    Range(char, char),
    Digit(bool),
    Word(bool),
    Space(bool),
}

#[derive(Clone, Debug)]
enum Node {
    Empty,
    Char(char),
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
    Char(char),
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
    p: &'a [char],
    i: usize,
    groups: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<char> {
        self.p.get(self.i).copied()
    }
    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn parse_alt(&mut self) -> Result<Node, String> {
        let mut parts = vec![self.parse_seq()?];
        while self.eat('|') {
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
        while let Some(c) = self.peek() {
            if c == ')' || c == '|' {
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
            Some('*') => {
                self.i += 1;
                (0, None)
            }
            Some('+') => {
                self.i += 1;
                (1, None)
            }
            Some('?') => {
                self.i += 1;
                (0, Some(1))
            }
            Some('{') => {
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
        let greedy = !self.eat('?');
        Ok(Node::Repeat(Box::new(atom), min, max, greedy))
    }
    fn parse_braces(&mut self) -> Option<(usize, Option<usize>)> {
        self.i += 1; // {
        let lo = self.read_number()?;
        if self.eat('}') {
            return Some((lo, Some(lo)));
        }
        if !self.eat(',') {
            return None;
        }
        if self.eat('}') {
            return Some((lo, None));
        }
        let hi = self.read_number()?;
        if !self.eat('}') {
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
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                n = n.checked_mul(10)?.checked_add(c.to_digit(10)? as usize)?;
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
        let c = self.peek().ok_or_else(|| "motif incomplet".to_string())?;
        match c {
            '(' => {
                self.i += 1;
                let cap = if self.p.get(self.i) == Some(&'?') && self.p.get(self.i + 1) == Some(&':') {
                    self.i += 2;
                    None
                } else {
                    self.groups += 1;
                    Some(self.groups)
                };
                let inner = self.parse_alt()?;
                if !self.eat(')') {
                    return Err("parenthèse fermante manquante".to_string());
                }
                Ok(Node::Group(cap, Box::new(inner)))
            }
            '[' => self.parse_class(),
            '.' => {
                self.i += 1;
                Ok(Node::Any)
            }
            '^' => {
                self.i += 1;
                Ok(Node::Start)
            }
            '$' => {
                self.i += 1;
                Ok(Node::End)
            }
            '\\' => self.parse_escape(),
            '*' | '+' | '?' => Err("quantificateur sans élément avant".to_string()),
            _ => {
                self.i += 1;
                Ok(Node::Char(c))
            }
        }
    }
    fn parse_escape(&mut self) -> Result<Node, String> {
        self.i += 1; // backslash
        let c = self.peek().ok_or_else(|| "échappement incomplet".to_string())?;
        self.i += 1;
        Ok(match c {
            'd' => Node::Class(false, vec![ClassItem::Digit(false)]),
            'D' => Node::Class(false, vec![ClassItem::Digit(true)]),
            'w' => Node::Class(false, vec![ClassItem::Word(false)]),
            'W' => Node::Class(false, vec![ClassItem::Word(true)]),
            's' => Node::Class(false, vec![ClassItem::Space(false)]),
            'S' => Node::Class(false, vec![ClassItem::Space(true)]),
            'b' => Node::WordB(true),
            'B' => Node::WordB(false),
            'n' => Node::Char('\n'),
            't' => Node::Char('\t'),
            'r' => Node::Char('\r'),
            other => Node::Char(other),
        })
    }
    fn parse_class(&mut self) -> Result<Node, String> {
        self.i += 1; // [
        let neg = self.eat('^');
        let mut items = Vec::new();
        let mut first = true;
        loop {
            let Some(c) = self.peek() else {
                return Err("crochet fermant manquant".to_string());
            };
            if c == ']' && !first {
                self.i += 1;
                break;
            }
            first = false;
            let item = self.parse_class_item()?;
            if let ClassItem::Range(lo, hi) = item {
                if self.peek() == Some('-') && self.p.get(self.i + 1).map(|c| *c != ']').unwrap_or(false) {
                    self.i += 1;
                    let item2 = self.parse_class_item()?;
                    if let ClassItem::Range(hi2, _) = item2 {
                        items.push(ClassItem::Range(lo, hi2.max(lo)));
                    } else {
                        items.push(ClassItem::Range(lo, hi));
                        items.push(ClassItem::Range('-', '-'));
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
        let c = self.peek().ok_or_else(|| "classe incomplète".to_string())?;
        self.i += 1;
        if c != '\\' {
            return Ok(ClassItem::Range(c, c));
        }
        let e = self.peek().ok_or_else(|| "échappement incomplet".to_string())?;
        self.i += 1;
        Ok(match e {
            'd' => ClassItem::Digit(false),
            'D' => ClassItem::Digit(true),
            'w' => ClassItem::Word(false),
            'W' => ClassItem::Word(true),
            's' => ClassItem::Space(false),
            'S' => ClassItem::Space(true),
            'n' => ClassItem::Range('\n', '\n'),
            't' => ClassItem::Range('\t', '\t'),
            'r' => ClassItem::Range('\r', '\r'),
            other => ClassItem::Range(other, other),
        })
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn class_match(neg: bool, items: &[ClassItem], c: char) -> bool {
    let mut hit = false;
    for it in items {
        let m = match it {
            ClassItem::Range(lo, hi) => c >= *lo && c <= *hi,
            ClassItem::Digit(inv) => c.is_ascii_digit() != *inv,
            ClassItem::Word(inv) => is_word(c) != *inv,
            ClassItem::Space(inv) => c.is_whitespace() != *inv,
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

/// Source de symboles pour la machine virtuelle : octets ASCII ou caractères.
trait TextInput {
    fn len(&self) -> usize;
    fn at(&self, i: usize) -> char;
}

struct AsciiInput<'a>(&'a [u8]);

impl TextInput for AsciiInput<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        self.0.len()
    }
    #[inline(always)]
    fn at(&self, i: usize) -> char {
        self.0[i] as char
    }
}

struct CharInput<'a>(&'a [char]);

impl TextInput for CharInput<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        self.0.len()
    }
    #[inline(always)]
    fn at(&self, i: usize) -> char {
        self.0[i]
    }
}

const UNSET: usize = usize::MAX;

impl Regex {
    pub fn compile(pattern: &str) -> Result<Regex, String> {
        let chars: Vec<char> = pattern.chars().collect();
        let mut p = Parser { p: &chars, i: 0, groups: 0 };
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

    fn exec<I: TextInput>(&self, mut pc: usize, mut pos: usize, input: &I, caps: &mut [usize; 32], steps: &mut u64) -> Option<usize> {
        loop {
            *steps = steps.wrapping_add(1);
            if *steps > 4_000_000 {
                return None;
            }
            match &self.prog[pc] {
                Inst::Char(c) => {
                    if pos < input.len() && input.at(pos) == *c {
                        pos += 1;
                        pc += 1;
                    } else {
                        return None;
                    }
                }
                Inst::Any => {
                    if pos < input.len() && input.at(pos) != '\n' {
                        pos += 1;
                        pc += 1;
                    } else {
                        return None;
                    }
                }
                Inst::Class(neg, items) => {
                    if pos < input.len() && class_match(*neg, items, input.at(pos)) {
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
                    if pos != input.len() {
                        return None;
                    }
                    pc += 1;
                }
                Inst::WordB(positive) => {
                    let left = pos > 0 && is_word(input.at(pos - 1));
                    let right = pos < input.len() && is_word(input.at(pos));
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
                    if let Some(r) = self.exec(*a, pos, input, caps, steps) {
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

    fn search_input<I: TextInput>(&self, input: &I, from: usize) -> Option<(usize, usize, [usize; 32])> {
        let mut caps = [UNSET; 32];
        if self.anchored {
            if from > 0 {
                return None;
            }
            let mut steps = 0u64;
            if let Some(end) = self.exec(0, 0, input, &mut caps, &mut steps) {
                let start = if caps[0] == UNSET { 0 } else { caps[0] };
                return Some((start, end, caps));
            }
            return None;
        }
        for start in from..=input.len() {
            caps[..self.n_caps].fill(UNSET);
            let mut steps = 0u64;
            if let Some(end) = self.exec(0, start, input, &mut caps, &mut steps) {
                let real_start = if caps[0] == UNSET { start } else { caps[0] };
                return Some((real_start, end, caps));
            }
        }
        None
    }

    /// Cherche la première correspondance à partir de `from` (octets).
    /// Retourne (début, fin, captures) où les positions sont des indices d'octets
    /// toujours placés sur une frontière de caractère UTF-8.
    fn find_slots(&self, text: &str, from: usize) -> Option<(usize, usize, [usize; 32])> {
        if from > text.len() {
            return None;
        }
        let mut from = from;
        while from < text.len() && !text.is_char_boundary(from) {
            from += 1;
        }
        if text.is_ascii() {
            let input = AsciiInput(text.as_bytes());
            return self.search_input(&input, from);
        }
        let chars: Vec<char> = text.chars().collect();
        let mut offsets = Vec::with_capacity(chars.len() + 1);
        let mut b = 0usize;
        for &c in &chars {
            offsets.push(b);
            b += c.len_utf8();
        }
        offsets.push(b);
        let from_ch = text[..from].chars().count();
        let input = CharInput(&chars);
        let (start_ch, end_ch, caps_ch) = self.search_input(&input, from_ch)?;
        let mut caps = [UNSET; 32];
        for (k, slot) in caps.iter_mut().enumerate().take(self.n_caps) {
            let v = caps_ch[k];
            if v != UNSET {
                *slot = offsets[v.min(chars.len())];
            }
        }
        Some((
            offsets[start_ch.min(chars.len())],
            offsets[end_ch.min(chars.len())],
            caps,
        ))
    }

    /// Cherche la première correspondance à partir de `from` (octets).
    /// Retourne (début, fin, captures) où les captures sont des positions en octets.
    pub fn find_from(&self, text: &str, from: usize) -> Option<(usize, usize, Vec<Option<usize>>)> {
        let (start, end, caps) = self.find_slots(text, from)?;
        let out = caps[..self.n_caps]
            .iter()
            .map(|&x| if x == UNSET { None } else { Some(x) })
            .collect();
        Some((start, end, out))
    }

    /// Remplit `out` avec les plages d'octets des groupes, sans allouer si la capacité suffit.
    pub fn capture_ranges_into(&self, text: &str, out: &mut Vec<Option<(usize, usize)>>) -> bool {
        let Some((_, _, caps)) = self.find_slots(text, 0) else { return false };
        out.clear();
        for g in 0..=self.n_groups {
            let val = match (
                caps.get(2 * g).copied().filter(|&x| x != UNSET),
                caps.get(2 * g + 1).copied().filter(|&x| x != UNSET),
            ) {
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
            if start < last || !text.is_char_boundary(start) || !text.is_char_boundary(end) {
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
                        let mut g = (rep_bytes[i + 1] - b'0') as usize;
                        let mut consumed = 1usize;
                        if i + 2 < rep_bytes.len() && rep_bytes[i + 2].is_ascii_digit() {
                            let two = g * 10 + (rep_bytes[i + 2] - b'0') as usize;
                            if two >= 10 && two <= 15 && two <= self.n_groups {
                                g = two;
                                consumed = 2;
                            }
                        }
                        if g <= self.n_groups {
                            if let (Some(a), Some(b)) = (
                                caps.get(2 * g).copied().flatten(),
                                caps.get(2 * g + 1).copied().flatten(),
                            ) {
                                if let Some(s) = Self::slice_range(text, a, b) {
                                    out.push_str(s);
                                }
                            }
                        }
                        i += 1 + consumed;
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
        if last <= text.len() && text.is_char_boundary(last) {
            out.push_str(&text[last..]);
        }
        out
    }

    pub fn split(&self, text: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut last = 0usize;
        let mut from = 0usize;
        loop {
            let Some((start, end, _)) = self.find_from(text, from) else { break };
            if start < last || !text.is_char_boundary(start) || !text.is_char_boundary(end) {
                break;
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_et_point() {
        let re = Regex::compile(".").unwrap();
        assert_eq!(re.find("é"), Some("é".to_string()));
        assert_eq!(re.find_all("aé"), vec!["a".to_string(), "é".to_string()]);
        assert_eq!(re.replace("é", "x"), "x");
        assert_eq!(re.replace("aé", "x"), "xx");
        assert_eq!(re.find_all("Été"), vec!["É".to_string(), "t".to_string(), "é".to_string()]);
    }

    #[test]
    fn classes_et_mots_accentues() {
        let re = Regex::compile("[^a]").unwrap();
        assert_eq!(re.find("é"), Some("é".to_string()));
        let re = Regex::compile("[éè]").unwrap();
        assert_eq!(re.find("café"), Some("é".to_string()));
        let re = Regex::compile("\\b\\w+\\b").unwrap();
        assert_eq!(
            re.find_all("café crème"),
            vec!["café".to_string(), "crème".to_string()]
        );
    }

    #[test]
    fn remplacement_multi_chiffres() {
        let re = Regex::compile("(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)").unwrap();
        assert_eq!(re.replace("abcdefghij", "$10-$1"), "j-a");
        let re2 = Regex::compile("(a)").unwrap();
        assert_eq!(re2.replace("a", "$10"), "a0");
        assert_eq!(re2.replace("a", "$$"), "$");
    }

    #[test]
    fn positions_sur_frontieres() {
        let re = Regex::compile("é+").unwrap();
        let text = "aééb";
        let (s, e, _) = re.find_from(text, 0).unwrap();
        assert!(text.is_char_boundary(s) && text.is_char_boundary(e));
        assert_eq!(&text[s..e], "éé");
        assert_eq!(re.capture_ranges_into(text, &mut Vec::new()), true);
        assert_eq!(re.split("aééb"), vec!["a".to_string(), "b".to_string()]);
    }
}
