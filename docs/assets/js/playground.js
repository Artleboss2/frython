/* ==========================================================================
   Frython Playground — mini-interpréteur JavaScript (sous-ensemble du langage)
   + interface de l'éditeur en ligne. Aucun code n'est envoyé à un serveur.
   ========================================================================== */
(function (global) {
  "use strict";

  class FError extends Error {
    constructor(kind, message, line) {
      super(message);
      this.kind = kind;
      this.line = line || 0;
    }
  }

  /* ------------------------------------------------------------------------
     Lexeur
     ------------------------------------------------------------------------ */
  const ID_START = /[A-Za-zÀ-ÖØ-öø-ÿ_]/;
  const ID_PART = /[\wÀ-ÖØ-öø-ÿ]/;
  const OPS3 = ["//=", "**=", "==", "!=", "<=", ">=", "//", "**", "+=", "-=", "*=", "/=", "%=", "->"];

  function decodeEscape(c) {
    switch (c) {
      case "n": return "\n";
      case "t": return "\t";
      case "r": return "\r";
      case "0": return "\0";
      case "\\": return "\\";
      case '"': return '"';
      case "'": return "'";
      default: return c;
    }
  }

  function tokenize(src) {
    const tokens = [];
    const lines = String(src).replace(/\r\n?/g, "\n").split("\n");
    const indentStack = [0];
    let bracket = 0;
    const emit = (type, value, line, extra) => tokens.push(Object.assign({ type, value, line }, extra || {}));

    for (let ln = 0; ln < lines.length; ln++) {
      const raw = lines[ln];
      const line = ln + 1;
      let i = 0;
      let indent = 0;
      while (i < raw.length && (raw[i] === " " || raw[i] === "\t")) {
        indent += raw[i] === "\t" ? 4 : 1;
        i++;
      }
      const rest = raw.slice(i);
      if (bracket === 0) {
        if (rest.trim() === "" || rest.trimStart().startsWith("#")) continue;
        const top = indentStack[indentStack.length - 1];
        if (indent > top) {
          indentStack.push(indent);
          emit("INDENT", "", line);
        } else if (indent < top) {
          while (indentStack.length > 1 && indent < indentStack[indentStack.length - 1]) {
            indentStack.pop();
            emit("DEDENT", "", line);
          }
          if (indent !== indentStack[indentStack.length - 1]) {
            throw new FError("ErreurSyntaxe", "indentation incohérente", line);
          }
        }
      }
      let j = i;
      let produced = false;
      while (j < raw.length) {
        const ch = raw[j];
        if (ch === " " || ch === "\t" || ch === "\r") {
          j++;
          continue;
        }
        if (ch === "#") break;
        if ((ch === "f" || ch === "F") && (raw[j + 1] === '"' || raw[j + 1] === "'")) {
          const quote = raw[j + 1];
          let k = j + 2;
          let out = "";
          while (k < raw.length && raw[k] !== quote) {
            if (raw[k] === "\\" && k + 1 < raw.length) {
              const nx = raw[k + 1];
              if (nx === "{") { out += "{{"; k += 2; continue; }
              if (nx === "}") { out += "}}"; k += 2; continue; }
              out += "\\" + nx;
              k += 2;
            } else {
              out += raw[k++];
            }
          }
          if (k >= raw.length) throw new FError("ErreurSyntaxe", "chaîne non fermée", line);
          emit("STRING", out, line, { fstring: true });
          j = k + 1;
          produced = true;
          continue;
        }
        if (ch === '"' || ch === "'") {
          const quote = ch;
          let k = j + 1;
          let out = "";
          while (k < raw.length && raw[k] !== quote) {
            if (raw[k] === "\\" && k + 1 < raw.length) {
              out += decodeEscape(raw[k + 1]);
              k += 2;
            } else {
              out += raw[k++];
            }
          }
          if (k >= raw.length) throw new FError("ErreurSyntaxe", "chaîne non fermée", line);
          emit("STRING", out, line);
          j = k + 1;
          produced = true;
          continue;
        }
        if (/[0-9]/.test(ch) || (ch === "." && /[0-9]/.test(raw[j + 1] || ""))) {
          let k = j;
          while (k < raw.length && /[0-9]/.test(raw[k])) k++;
          if (raw[k] === "." && /[0-9]/.test(raw[k + 1] || "")) {
            k++;
            while (k < raw.length && /[0-9]/.test(raw[k])) k++;
          }
          const val = raw.slice(j, k);
          emit("NUMBER", Number(val), line, { raw: val });
          j = k;
          produced = true;
          continue;
        }
        if (ID_START.test(ch)) {
          let k = j + 1;
          while (k < raw.length && ID_PART.test(raw[k])) k++;
          emit("NAME", raw.slice(j, k), line);
          j = k;
          produced = true;
          continue;
        }
        const three = raw.slice(j, j + 3);
        const two = raw.slice(j, j + 2);
        if (three === "//=" || three === "**=") {
          emit("OP", three, line);
          j += 3;
          produced = true;
          continue;
        }
        if (OPS3.includes(two) && two !== "//=" && two !== "**=") {
          emit("OP", two, line);
          j += 2;
          produced = true;
          continue;
        }
        if ("+-*/%()[]{}.,:;=<>".includes(ch)) {
          if (ch === "(" || ch === "[" || ch === "{") bracket++;
          if (ch === ")" || ch === "]" || ch === "}") bracket = Math.max(0, bracket - 1);
          emit("OP", ch, line);
          j++;
          produced = true;
          continue;
        }
        throw new FError("ErreurSyntaxe", "caractère inattendu « " + ch + " »", line);
      }
      if (produced && bracket === 0) emit("NEWLINE", "\n", line);
    }
    if (bracket > 0) throw new FError("ErreurSyntaxe", "parenthèse ou crochet non fermé", lines.length);
    while (indentStack.length > 1) {
      indentStack.pop();
      emit("DEDENT", "", lines.length);
    }
    emit("EOF", "", lines.length);
    return tokens;
  }

  /* ------------------------------------------------------------------------
     Parseur
     ------------------------------------------------------------------------ */
  const KW_ALIASES = {
    si: "if", if: "if",
    sinonsi: "elif", elif: "elif",
    sinon: "else", else: "else",
    tantque: "while", while: "while",
    pour: "for", for: "for",
    dans: "in", in: "in",
    def: "def", "déf": "def",
    retourner: "return", return: "return",
    casser: "break", break: "break",
    continuer: "continue", continue: "continue",
    passer: "pass", pass: "pass",
    importer: "import", import: "import",
    de: "from", from: "from",
    comme: "as", as: "as",
    et: "and", and: "and",
    ou: "or", or: "or",
    non: "not", not: "not",
    est: "is", is: "is",
    vrai: "true", Vrai: "true", True: "true", true: "true",
    faux: "false", Faux: "false", False: "false", false: "false",
    rien: "none", Rien: "none", None: "none", none: "none"
  };
  const kw = (name) => KW_ALIASES[name] || name;

  class Parser {
    constructor(tokens) {
      this.t = tokens;
      this.i = 0;
      this.inlineCache = new Map();
    }
    peek(offset = 0) {
      return this.t[Math.min(this.i + offset, this.t.length - 1)];
    }
    at(type, value) {
      const tk = this.peek();
      if (tk.type !== type) return false;
      return value === undefined || tk.value === value;
    }
    atKw(name) {
      return this.peek().type === "NAME" && kw(this.peek().value) === name;
    }
    match(type, value) {
      if (this.at(type, value)) {
        return this.t[this.i++];
      }
      return null;
    }
    matchKw(name) {
      if (this.atKw(name)) {
        return this.t[this.i++];
      }
      return null;
    }
    expect(type, value, msg) {
      if (this.at(type, value)) return this.t[this.i++];
      const tk = this.peek();
      throw new FError("ErreurSyntaxe", msg || "attendu « " + (value || type) + " », trouvé « " + tk.value + " »", tk.line);
    }
    skipNewlines() {
      while (this.at("NEWLINE")) this.i++;
    }
    parseProgram() {
      const body = [];
      this.skipNewlines();
      while (!this.at("EOF")) {
        body.push(this.parseStmt());
        this.skipNewlines();
      }
      return body;
    }
    parseSuite() {
      this.expect("OP", ":", "attendu « : »");
      if (this.match("NEWLINE")) {
        this.skipNewlines();
        this.expect("INDENT", undefined, "bloc indenté attendu");
        const body = [];
        this.skipNewlines();
        while (!this.at("DEDENT") && !this.at("EOF")) {
          body.push(this.parseStmt());
          this.skipNewlines();
        }
        this.match("DEDENT");
        if (!body.length) throw new FError("ErreurSyntaxe", "bloc vide", this.peek().line);
        return body;
      }
      const body = [this.parseStmt()];
      while (this.match("OP", ";")) {
        if (this.at("NEWLINE") || this.at("EOF")) break;
        body.push(this.parseStmt());
      }
      this.match("NEWLINE");
      return body;
    }
    parseParams() {
      this.expect("OP", "(");
      const params = [];
      while (!this.at("OP", ")")) {
        const nameTok = this.expect("NAME", undefined, "nom de paramètre attendu");
        let def = null;
        if (this.match("OP", "=")) def = this.parseExpr();
        params.push({ name: nameTok.value, default: def });
        if (!this.match("OP", ",")) break;
      }
      this.expect("OP", ")", "attendu « ) »");
      return params;
    }
    parseStmt() {
      const tk = this.peek();
      if (tk.type === "NAME") {
        const k = kw(tk.value);
        if (k === "def") {
          this.i++;
          const nameTok = this.expect("NAME", undefined, "nom de fonction attendu");
          const params = this.parseParams();
          const body = this.parseSuite();
          return { type: "Def", name: nameTok.value, params, body, line: tk.line };
        }
        if (k === "if") {
          this.i++;
          const branches = [];
          const cond = this.parseExpr();
          const body = this.parseSuite();
          branches.push({ cond, body });
          while (this.atKw("elif")) {
            this.i++;
            const c = this.parseExpr();
            const b = this.parseSuite();
            branches.push({ cond: c, body: b });
          }
          let elseBody = null;
          if (this.atKw("else")) {
            this.i++;
            elseBody = this.parseSuite();
          }
          return { type: "If", branches, elseBody, line: tk.line };
        }
        if (k === "while") {
          this.i++;
          const cond = this.parseExpr();
          const body = this.parseSuite();
          return { type: "While", cond, body, line: tk.line };
        }
        if (k === "for") {
          this.i++;
          const varTok = this.expect("NAME", undefined, "variable de boucle attendue");
          if (!this.matchKw("in")) throw new FError("ErreurSyntaxe", "attendu « dans »", this.peek().line);
          const iter = this.parseExpr();
          const body = this.parseSuite();
          return { type: "For", varName: varTok.value, iter, body, line: tk.line };
        }
        if (k === "return") {
          this.i++;
          let expr = null;
          if (!this.at("NEWLINE") && !this.at("DEDENT") && !this.at("EOF") && !this.at("OP", ";")) expr = this.parseExpr();
          return { type: "Return", expr, line: tk.line };
        }
        if (k === "break") {
          this.i++;
          return { type: "Break", line: tk.line };
        }
        if (k === "continue") {
          this.i++;
          return { type: "Continue", line: tk.line };
        }
        if (k === "pass") {
          this.i++;
          return { type: "Pass", line: tk.line };
        }
        if (k === "import") {
          this.i++;
          const names = [];
          do {
            const mod = this.expect("NAME", undefined, "nom de module attendu").value;
            let alias = null;
            if (this.matchKw("as")) alias = this.expect("NAME", undefined, "alias attendu").value;
            names.push({ module: mod, alias });
          } while (this.match("OP", ","));
          return { type: "Import", names, line: tk.line };
        }
        if (k === "from") {
          this.i++;
          const mod = this.expect("NAME", undefined, "nom de module attendu").value;
          if (!this.matchKw("import")) throw new FError("ErreurSyntaxe", "attendu « importer »", this.peek().line);
          const names = [];
          do {
            const name = this.expect("NAME", undefined, "nom attendu").value;
            let alias = null;
            if (this.matchKw("as")) alias = this.expect("NAME", undefined, "alias attendu").value;
            names.push({ name, alias });
          } while (this.match("OP", ","));
          return { type: "FromImport", module: mod, names, line: tk.line };
        }
      }
      const expr = this.parseExpr();
      if (this.match("OP", "=")) {
        const value = this.parseExpr();
        return { type: "Assign", target: expr, value, line: tk.line };
      }
      if (this.at("OP") && ["+=", "-=", "*=", "/=", "//=", "%=", "**="].includes(this.peek().value)) {
        const op = this.t[this.i++].value;
        const value = this.parseExpr();
        return { type: "AugAssign", target: expr, op, value, line: tk.line };
      }
      return { type: "ExprStmt", expr, line: tk.line };
    }
    parseExpr() {
      return this.parseOr();
    }
    parseOr() {
      let left = this.parseAnd();
      while (this.matchKw("or")) {
        const right = this.parseAnd();
        left = { type: "BoolOp", op: "or", left, right, line: left.line };
      }
      return left;
    }
    parseAnd() {
      let left = this.parseNot();
      while (this.matchKw("and")) {
        const right = this.parseNot();
        left = { type: "BoolOp", op: "and", left, right, line: left.line };
      }
      return left;
    }
    parseNot() {
      const tk = this.matchKw("not");
      if (tk) {
        const expr = this.parseNot();
        return { type: "Unary", op: "not", expr, line: tk.line };
      }
      return this.parseCompare();
    }
    parseCompare() {
      const first = this.parseAdd();
      const ops = [];
      for (;;) {
        const tk = this.peek();
        let op = null;
        if (tk.type === "OP" && ["==", "!=", "<", "<=", ">", ">="].includes(tk.value)) {
          op = tk.value;
          this.i++;
        } else if (tk.type === "NAME") {
          const k = kw(tk.value);
          if (k === "in") {
            op = "in";
            this.i++;
          } else if (k === "is") {
            op = "is";
            this.i++;
            if (this.matchKw("not")) op = "is not";
          } else if (k === "not") {
            this.i++;
            if (!this.matchKw("in")) throw new FError("ErreurSyntaxe", "attendu « dans » après « non »", this.peek().line);
            op = "not in";
          }
        }
        if (!op) break;
        ops.push({ op, expr: this.parseAdd() });
      }
      return ops.length ? { type: "Compare", first, ops, line: first.line } : first;
    }
    parseAdd() {
      let left = this.parseMul();
      while (this.at("OP", "+") || this.at("OP", "-")) {
        const tk = this.t[this.i++];
        const right = this.parseMul();
        left = { type: "Binary", op: tk.value, left, right, line: tk.line };
      }
      return left;
    }
    parseMul() {
      let left = this.parseUnary();
      while (this.at("OP", "*") || this.at("OP", "/") || this.at("OP", "//") || this.at("OP", "%")) {
        const tk = this.t[this.i++];
        const right = this.parseUnary();
        left = { type: "Binary", op: tk.value, left, right, line: tk.line };
      }
      return left;
    }
    parseUnary() {
      if (this.at("OP", "-") || this.at("OP", "+")) {
        const tk = this.t[this.i++];
        const expr = this.parseUnary();
        return { type: "Unary", op: tk.value, expr, line: tk.line };
      }
      return this.parsePower();
    }
    parsePower() {
      const base = this.parsePostfix();
      if (this.at("OP", "**")) {
        const tk = this.t[this.i++];
        const right = this.parseUnary();
        return { type: "Binary", op: "**", left: base, right, line: tk.line };
      }
      return base;
    }
    parsePostfix() {
      let node = this.parsePrimary();
      for (;;) {
        if (this.at("OP", "(")) {
          const tk = this.t[this.i++];
          const args = [];
          while (!this.at("OP", ")")) {
            args.push(this.parseExpr());
            if (!this.match("OP", ",")) break;
          }
          this.expect("OP", ")", "attendu « ) »");
          node = { type: "Call", callee: node, args, line: tk.line };
        } else if (this.at("OP", "[")) {
          const tk = this.t[this.i++];
          const index = this.parseExpr();
          this.expect("OP", "]", "attendu « ] »");
          node = { type: "Index", obj: node, index, line: tk.line };
        } else if (this.at("OP", ".")) {
          const tk = this.t[this.i++];
          const nameTok = this.expect("NAME", undefined, "nom d'attribut attendu");
          node = { type: "Member", obj: node, name: nameTok.value, line: tk.line };
        } else {
          break;
        }
      }
      return node;
    }
    parsePrimary() {
      const tk = this.peek();
      if (tk.type === "NUMBER") {
        this.i++;
        return { type: "Literal", value: tk.value, line: tk.line };
      }
      if (tk.type === "STRING") {
        this.i++;
        return tk.fstring ? { type: "FString", value: tk.value, line: tk.line } : { type: "Literal", value: tk.value, line: tk.line };
      }
      if (tk.type === "NAME") {
        this.i++;
        const k = kw(tk.value);
        if (k === "true") return { type: "Literal", value: true, line: tk.line };
        if (k === "false") return { type: "Literal", value: false, line: tk.line };
        if (k === "none") return { type: "Literal", value: null, line: tk.line };
        return { type: "Name", name: tk.value, line: tk.line };
      }
      if (this.match("OP", "(")) {
        if (this.match("OP", ")")) return { type: "List", items: [], line: tk.line };
        const first = this.parseExpr();
        if (this.match("OP", ",")) {
          const items = [first];
          while (!this.at("OP", ")")) {
            items.push(this.parseExpr());
            if (!this.match("OP", ",")) break;
          }
          this.expect("OP", ")", "attendu « ) »");
          return { type: "List", items, line: tk.line };
        }
        this.expect("OP", ")", "attendu « ) »");
        return first;
      }
      if (this.match("OP", "[")) {
        const items = [];
        while (!this.at("OP", "]")) {
          items.push(this.parseExpr());
          if (!this.match("OP", ",")) break;
        }
        this.expect("OP", "]", "attendu « ] »");
        return { type: "List", items, line: tk.line };
      }
      throw new FError("ErreurSyntaxe", "expression attendue, trouvé « " + (tk.value || tk.type) + " »", tk.line);
    }
  }

  function parseInlineExpr(source) {
    const toks = tokenize(source);
    const cleaned = toks.filter((t) => t.type !== "NEWLINE" && t.type !== "INDENT" && t.type !== "DEDENT");
    const p = new Parser(cleaned);
    const e = p.parseExpr();
    if (!p.at("EOF")) throw new FError("ErreurSyntaxe", "expression invalide dans l'interpolation", p.peek().line);
    return e;
  }

  /* ------------------------------------------------------------------------
     Environnement, valeurs et exécution
     ------------------------------------------------------------------------ */
  class Env {
    constructor(parent) {
      this.vars = Object.create(null);
      this.parent = parent || null;
    }
    get(name) {
      let e = this;
      while (e) {
        if (Object.prototype.hasOwnProperty.call(e.vars, name)) return e.vars[name];
        e = e.parent;
      }
      return undefined;
    }
    has(name) {
      let e = this;
      while (e) {
        if (Object.prototype.hasOwnProperty.call(e.vars, name)) return true;
        e = e.parent;
      }
      return false;
    }
    set(name, value) {
      this.vars[name] = value;
    }
  }

  class ReturnSignal { constructor(value) { this.value = value; } }
  class BreakSignal {}
  class ContinueSignal {}

  const truthy = (v) => {
    if (v === null || v === undefined || v === false || v === 0 || v === "") return false;
    if (Array.isArray(v)) return v.length > 0;
    return true;
  };

  function formatNumber(n) {
    if (!Number.isFinite(n)) return String(n);
    if (Number.isInteger(n)) return String(n);
    const s = parseFloat(n.toPrecision(12));
    return String(s);
  }

  function repr(v) {
    if (v === null || v === undefined) return "Rien";
    if (v === true) return "Vrai";
    if (v === false) return "Faux";
    if (typeof v === "number") return formatNumber(v);
    if (typeof v === "string") return "'" + v.replace(/\\/g, "\\\\").replace(/'/g, "\\'").replace(/\n/g, "\\n") + "'";
    if (Array.isArray(v)) return "[" + v.map(repr).join(", ") + "]";
    if (typeof v === "function") return "<fonction>";
    if (v && v.__fn) return "<fonction " + v.name + ">";
    if (v && v.__module) return "<module " + v.__module + ">";
    if (v && v.__regex) return "<regex " + v.source + ">";
    return String(v);
  }

  function display(v) {
    if (typeof v === "string") return v;
    if (v === null || v === undefined) return "Rien";
    if (v === true) return "Vrai";
    if (v === false) return "Faux";
    if (typeof v === "number") return formatNumber(v);
    return repr(v);
  }

  /* SHA-256 pur JavaScript (synchrone, pour la démo navigateur). */
  function sha256Hex(text) {
    const K = [
      0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
      0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
      0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
      0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
      0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
      0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
      0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
      0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2
    ];
    const H = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    const bytes = new TextEncoder().encode(text);
    const bitLen = bytes.length * 8;
    const total = ((bytes.length + 9 + 63) >> 6) << 6;
    const data = new Uint8Array(total);
    data.set(bytes);
    data[bytes.length] = 0x80;
    const dv = new DataView(data.buffer);
    dv.setUint32(total - 4, bitLen >>> 0);
    dv.setUint32(total - 8, Math.floor(bitLen / 0x100000000));
    const w = new Uint32Array(64);
    const rotr = (x, n) => (x >>> n) | (x << (32 - n));
    for (let off = 0; off < total; off += 64) {
      for (let i = 0; i < 16; i++) w[i] = dv.getUint32(off + i * 4);
      for (let i = 16; i < 64; i++) {
        const s0 = rotr(w[i - 15], 7) ^ rotr(w[i - 15], 18) ^ (w[i - 15] >>> 3);
        const s1 = rotr(w[i - 2], 17) ^ rotr(w[i - 2], 19) ^ (w[i - 2] >>> 10);
        w[i] = (w[i - 16] + s0 + w[i - 7] + s1) >>> 0;
      }
      let [a, b, c, d, e, f, g, h] = H;
      for (let i = 0; i < 64; i++) {
        const S1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
        const ch = (e & f) ^ (~e & g);
        const t1 = (h + S1 + ch + K[i] + w[i]) >>> 0;
        const S0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
        const maj = (a & b) ^ (a & c) ^ (b & c);
        const t2 = (S0 + maj) >>> 0;
        h = g; g = f; f = e; e = (d + t1) >>> 0;
        d = c; c = b; b = a; a = (t1 + t2) >>> 0;
      }
      H[0] = (H[0] + a) >>> 0; H[1] = (H[1] + b) >>> 0; H[2] = (H[2] + c) >>> 0; H[3] = (H[3] + d) >>> 0;
      H[4] = (H[4] + e) >>> 0; H[5] = (H[5] + f) >>> 0; H[6] = (H[6] + g) >>> 0; H[7] = (H[7] + h) >>> 0;
    }
    return H.map((x) => x.toString(16).padStart(8, "0")).join("");
  }

  function makeRegex(pattern) {
    try {
      new RegExp(pattern);
    } catch (e) {
      throw new FError("ErreurValeur", "expression régulière invalide « " + pattern + " »", 0);
    }
    const groups = new RegExp("(?:" + pattern + ")|").exec("").length - 1;
    return { __regex: true, source: pattern, groups };
  }

  function asRegex(pattern) {
    if (pattern && pattern.__regex) return pattern;
    if (typeof pattern === "string") return makeRegex(pattern);
    throw new FError("ErreurType", "motif regex attendu", 0);
  }

  function regexFind(pattern, text, all, full) {
    const re = asRegex(pattern);
    let flags = "";
    let src = re.source;
    if (full) {
      const m = new RegExp("^(?:" + src + ")$").exec(text);
      return m ? m[0] : null;
    }
    if (all) {
      const m = text.match(new RegExp(src, "g"));
      return m || [];
    }
    const m = new RegExp(src).exec(text);
    return m ? m[0] : null;
  }

  function regexReplace(pattern, text, replacement) {
    const re = asRegex(pattern);
    const rep = String(replacement).replace(/\$0/g, "$&");
    return text.replace(new RegExp(re.source, "g"), rep);
  }

  function makeModules() {
    const regex = {
      __module: "regex",
      compiler: (p) => makeRegex(String(p)),
      chercher: (p, t) => regexFind(p, String(t), false, false),
      correspond: (p, t) => regexFind(p, String(t), false, true) !== null,
      trouver_tous: (p, t) => regexFind(p, String(t), true, false),
      remplacer: (p, t, r) => regexReplace(p, String(t), r),
      diviser: (p, t) => String(t).split(new RegExp(asRegex(p).source))
    };
    const empreintes = {
      __module: "empreintes",
      sha256: (t) => sha256Hex(String(t))
    };
    const parallelisme = {
      __module: "parallelisme",
      nb_coeurs: () => (typeof navigator !== "undefined" && navigator.hardwareConcurrency) || 4
    };
    const math = {
      __module: "mathématiques",
      pi: Math.PI,
      racine_carree: (x) => {
        if (x < 0) throw new FError("ErreurValeur", "racine carrée d'un nombre négatif", 0);
        return Math.sqrt(x);
      },
      cos: Math.cos, sin: Math.sin, tan: Math.tan, log: Math.log,
      plafond: Math.ceil, plancher: Math.floor
    };
    const indispo = (nom) => ({
      __module: nom,
      __indispo: true
    });
    return {
      regex, re: regex, expressions: regex,
      empreintes, hashlib: empreintes, sha: empreintes, crypto: empreintes,
      parallelisme, threading: parallelisme, threads: parallelisme,
      mathematiques: math, math: math,
      fichiers: indispo("fichiers"), image: indispo("image"), temps: indispo("temps"), aleatoire: indispo("aléatoire")
    };
  }

  const MODULES = makeModules();

  function getModule(name) {
    if (Object.prototype.hasOwnProperty.call(MODULES, name)) return MODULES[name];
    throw new FError("ErreurImport", "module « " + name + " » introuvable dans la démo navigateur", 0);
  }

  function makeBuiltins(ctx) {
    const numberArg = (v, what) => {
      if (typeof v !== "number") throw new FError("ErreurType", what + " attend un nombre", 0);
      return v;
    };
    return {
      afficher: (...args) => {
        ctx.out.push(args.map(display).join(" "));
        return null;
      },
      print: (...args) => {
        ctx.out.push(args.map(display).join(" "));
        return null;
      },
      longueur: (x) => {
        if (typeof x === "string" || Array.isArray(x)) return x.length;
        throw new FError("ErreurType", "longueur attend une liste ou une chaîne", 0);
      },
      len: (x) => {
        if (typeof x === "string" || Array.isArray(x)) return x.length;
        throw new FError("ErreurType", "len attend une liste ou une chaîne", 0);
      },
      intervalle: (a, b, step) => {
        let start = 0, stop = 0, pas = 1;
        if (b === undefined) stop = numberArg(a, "intervalle");
        else {
          start = numberArg(a, "intervalle");
          stop = numberArg(b, "intervalle");
          if (step !== undefined) pas = numberArg(step, "intervalle");
        }
        if (pas === 0) throw new FError("ErreurValeur", "le pas ne peut pas être nul", 0);
        const out = [];
        if (pas > 0) for (let i = start; i < stop && out.length < 200000; i += pas) out.push(i);
        else for (let i = start; i > stop && out.length < 200000; i += pas) out.push(i);
        return out;
      },
      range: (...a) => makeBuiltins(ctx).intervalle(...a),
      chaine: (x) => display(x),
      str: (x) => display(x),
      entier: (x) => {
        const n = parseInt(x, 10);
        if (Number.isNaN(n)) throw new FError("ErreurValeur", "conversion en entier impossible", 0);
        return n;
      },
      int: (x) => makeBuiltins(ctx).entier(x),
      decimal: (x) => Number(x),
      float: (x) => Number(x),
      liste: (x) => (Array.isArray(x) ? x.slice() : String(x).split("")),
      list: (x) => (Array.isArray(x) ? x.slice() : Array.from(String(x))),
      somme: (arr) => {
        if (!Array.isArray(arr)) throw new FError("ErreurType", "somme attend une liste", 0);
        return arr.reduce((a, b) => a + numberArg(b, "somme"), 0);
      },
      sum: (arr) => makeBuiltins(ctx).somme(arr),
      minimum: (...args) => {
        const arr = args.length === 1 && Array.isArray(args[0]) ? args[0] : args;
        if (!arr.length) throw new FError("ErreurValeur", "minimum d'une liste vide", 0);
        return arr.reduce((a, b) => (b < a ? b : a));
      },
      maximum: (...args) => {
        const arr = args.length === 1 && Array.isArray(args[0]) ? args[0] : args;
        if (!arr.length) throw new FError("ErreurValeur", "maximum d'une liste vide", 0);
        return arr.reduce((a, b) => (b > a ? b : a));
      },
      min: (...a) => makeBuiltins(ctx).minimum(...a),
      max: (...a) => makeBuiltins(ctx).maximum(...a),
      absolu: (x) => Math.abs(numberArg(x, "absolu")),
      abs: (x) => Math.abs(numberArg(x, "abs")),
      arrondir: (x, d) => {
        const f = Math.pow(10, d || 0);
        return Math.round(numberArg(x, "arrondir") * f) / f;
      },
      round: (x, d) => makeBuiltins(ctx).arrondir(x, d),
      trier: (arr) => {
        if (!Array.isArray(arr)) throw new FError("ErreurType", "trier attend une liste", 0);
        return arr.slice().sort((a, b) => (typeof a === "string" && typeof b === "string" ? a.localeCompare(b) : a - b));
      },
      sorted: (arr) => makeBuiltins(ctx).trier(arr)
    };
  }

  function membership(item, container) {
    if (typeof container === "string") return container.includes(String(item));
    if (Array.isArray(container)) return container.some((x) => x === item);
    return false;
  }

  function compareValues(op, a, b) {
    switch (op) {
      case "==": return a === b;
      case "!=": return a !== b;
      case "<": return a < b;
      case "<=": return a <= b;
      case ">": return a > b;
      case ">=": return a >= b;
      case "in": return membership(a, b);
      case "not in": return !membership(a, b);
      case "is": return a === b;
      case "is not": return a !== b;
      default: return false;
    }
  }

  function applyBinary(op, a, b, line) {
    if (op === "+") {
      if (typeof a === "number" && typeof b === "number") return a + b;
      if (typeof a === "string" && typeof b === "string") return a + b;
      if (Array.isArray(a) && Array.isArray(b)) return a.concat(b);
      throw new FError("ErreurType", "addition impossible entre " + repr(a) + " et " + repr(b), line);
    }
    if (op === "-") return a - b;
    if (op === "*") {
      if (typeof a === "string" && typeof b === "number") return b > 0 ? a.repeat(Math.min(Math.floor(b), 10000)) : "";
      if (Array.isArray(a) && typeof b === "number") {
        const out = [];
        for (let i = 0; i < Math.min(Math.floor(b), 10000); i++) out.push(...a);
        return out;
      }
      return a * b;
    }
    if (op === "/") {
      if (b === 0) throw new FError("ErreurDivisionZero", "division par zéro", line);
      return a / b;
    }
    if (op === "//") {
      if (b === 0) throw new FError("ErreurDivisionZero", "division entière par zéro", line);
      return Math.floor(a / b);
    }
    if (op === "%") {
      if (b === 0) throw new FError("ErreurDivisionZero", "modulo par zéro", line);
      return ((a % b) + b) % b;
    }
    if (op === "**") return Math.pow(a, b);
    throw new FError("ErreurType", "opérateur inconnu " + op, line);
  }

  function getIndex(obj, idx, line) {
    if (typeof obj === "string") {
      let i = idx < 0 ? obj.length + idx : idx;
      if (i < 0 || i >= obj.length) throw new FError("ErreurIndex", "indice hors limites", line);
      return obj[i];
    }
    if (Array.isArray(obj)) {
      let i = idx < 0 ? obj.length + idx : idx;
      if (i < 0 || i >= obj.length) throw new FError("ErreurIndex", "indice hors limites", line);
      return obj[i];
    }
    throw new FError("ErreurType", "objet non indexable", line);
  }

  function setIndex(obj, idx, value, line) {
    if (Array.isArray(obj)) {
      let i = idx < 0 ? obj.length + idx : idx;
      if (i < 0 || i >= obj.length) throw new FError("ErreurIndex", "indice hors limites", line);
      obj[i] = value;
      return;
    }
    throw new FError("ErreurType", "objet non modifiable par indice", line);
  }

  function callMethod(obj, name, args, ctx, line) {
    if (obj && obj.__indispo) {
      throw new FError("ErreurRuntime", "le module « " + obj.__module + " » n'est pas disponible dans la démo navigateur", line);
    }
    if (obj && obj.__module) {
      if (Object.prototype.hasOwnProperty.call(obj, name) && typeof obj[name] === "function") return obj[name](...args);
      if (obj[name] !== undefined) return obj[name];
      throw new FError("ErreurAttribut", "le module « " + obj.__module + " » n'a pas d'attribut « " + name + " »", line);
    }
    if (obj && obj.__regex) {
      const text = args[0];
      switch (name) {
        case "chercher": case "search": return regexFind(obj, String(text), false, false);
        case "correspond": case "match": return regexFind(obj, String(text), false, true) !== null;
        case "trouver_tous": case "findall": return regexFind(obj, String(text), true, false);
        case "remplacer": case "sub": return regexReplace(obj, String(text), args[1]);
        case "diviser": case "split": return String(text).split(new RegExp(obj.source));
        default: throw new FError("ErreurAttribut", "la regex n'a pas de méthode « " + name + " »", line);
      }
    }
    if (Array.isArray(obj)) {
      switch (name) {
        case "ajouter": case "append": obj.push(args[0]); return null;
        case "etendre": case "extend": if (Array.isArray(args[0])) obj.push(...args[0]); return null;
        case "extraire": case "pop": {
          if (!obj.length) throw new FError("ErreurIndex", "extraire sur une liste vide", line);
          return args.length ? obj.splice(args[0], 1)[0] : obj.pop();
        }
        case "retirer": case "remove": {
          const i = obj.indexOf(args[0]);
          if (i < 0) throw new FError("ErreurValeur", "élément absent de la liste", line);
          obj.splice(i, 1);
          return null;
        }
        case "trier": case "sort": obj.sort((a, b) => (typeof a === "string" && typeof b === "string" ? a.localeCompare(b) : a - b)); return null;
        case "inverser": case "reverse": obj.reverse(); return null;
        case "compter": case "count": return obj.filter((x) => x === args[0]).length;
        case "indice": case "index": {
          const i = obj.indexOf(args[0]);
          if (i < 0) throw new FError("ErreurValeur", "élément absent de la liste", line);
          return i;
        }
        case "copier": case "copy": return obj.slice();
        case "vider": case "clear": obj.length = 0; return null;
        default: throw new FError("ErreurAttribut", "la liste n'a pas de méthode « " + name + " »", line);
      }
    }
    if (typeof obj === "string") {
      switch (name) {
        case "majuscule": case "upper": return obj.toUpperCase();
        case "minuscule": case "lower": return obj.toLowerCase();
        case "supprimer_espaces": case "nettoyer": case "strip": return obj.trim();
        case "diviser": case "split": return args.length ? obj.split(String(args[0])) : obj.trim().split(/\s+/).filter(Boolean);
        case "joindre": case "join": return Array.isArray(args[0]) ? args[0].map(display).join(obj) : "";
        case "remplacer": case "replace": return obj.split(String(args[0])).join(String(args[1]));
        case "commencer_par": case "startswith": return obj.startsWith(String(args[0]));
        case "finir_par": case "endswith": return obj.endsWith(String(args[0]));
        case "trouver": case "find": return obj.indexOf(String(args[0]));
        case "titre": case "title": return obj.replace(/\b\w/g, (c) => c.toUpperCase());
        default: throw new FError("ErreurAttribut", "la chaîne n'a pas de méthode « " + name + " »", line);
      }
    }
    throw new FError("ErreurAttribut", "attribut « " + name + " » introuvable", line);
  }

  function getMember(obj, name, line) {
    if (obj && obj.__regex) {
      if (name === "motif" || name === "pattern" || name === "source") return obj.source;
      if (name === "groupes" || name === "groups") return obj.groups;
      return callMethod.bind(null, obj, name);
    }
    if (obj && obj.__module) {
      if (Object.prototype.hasOwnProperty.call(obj, name)) return obj[name];
      throw new FError("ErreurAttribut", "le module « " + obj.__module + " » n'a pas d'attribut « " + name + " »", line);
    }
    return { __bound: true, obj, name };
  }

  function callFunction(fn, args, ctx, line) {
    if (typeof fn !== "function") throw new FError("ErreurType", "objet non appelable : " + repr(fn), line);
    return fn(...args);
  }

  function makeEval() {
    function evalNode(node, env, ctx) {
      ctx.steps++;
      if (ctx.steps > ctx.maxSteps) throw new FError("ErreurRuntime", "limite d'exécution dépassée (boucle infinie ?)", node.line);
      switch (node.type) {
        case "Literal": return node.value;
        case "FString": {
          const raw = node.value;
          let out = "";
          let i = 0;
          while (i < raw.length) {
            if (raw[i] === "{" && raw[i + 1] === "{") { out += "{"; i += 2; continue; }
            if (raw[i] === "}" && raw[i + 1] === "}") { out += "}"; i += 2; continue; }
            if (raw[i] === "{") {
              let depth = 1;
              let j = i + 1;
              while (j < raw.length && depth > 0) {
                if (raw[j] === "{") depth++;
                else if (raw[j] === "}") depth--;
                if (depth > 0) j++;
              }
              if (depth !== 0) throw new FError("ErreurSyntaxe", "accolade non fermée dans la f-string", node.line);
              const src = raw.slice(i + 1, j).trim();
              let ast = ctx.inlineCache.get(src);
              if (!ast) {
                try {
                  ast = parseInlineExpr(src);
                } catch (e) {
                  if (e instanceof FError) e.line = e.line || node.line;
                  throw e;
                }
                ctx.inlineCache.set(src, ast);
              }
              const val = evalNode(ast, env, ctx);
              out += typeof val === "string" ? val : display(val);
              i = j + 1;
            } else {
              out += raw[i++];
            }
          }
          return out;
        }
        case "List": return node.items.map((x) => evalNode(x, env, ctx));
        case "Name": {
          if (env.has(node.name)) return env.get(node.name);
          if (ctx.builtins && Object.prototype.hasOwnProperty.call(ctx.builtins, node.name)) return ctx.builtins[node.name];
          throw new FError("ErreurNom", "le nom « " + node.name + " » n'est pas défini", node.line);
        }
        case "Unary": {
          const v = evalNode(node.expr, env, ctx);
          if (node.op === "-") return -v;
          if (node.op === "+") return +v;
          if (node.op === "not") return !truthy(v);
          throw new FError("ErreurType", "opérateur unaire inconnu", node.line);
        }
        case "Binary": {
          const a = evalNode(node.left, env, ctx);
          const b = evalNode(node.right, env, ctx);
          try {
            return applyBinary(node.op, a, b, node.line);
          } catch (e) {
            if (e instanceof FError && !e.line) e.line = node.line;
            throw e;
          }
        }
        case "BoolOp": {
          const a = evalNode(node.left, env, ctx);
          if (node.op === "and") return truthy(a) ? evalNode(node.right, env, ctx) : a;
          return truthy(a) ? a : evalNode(node.right, env, ctx);
        }
        case "Compare": {
          let left = evalNode(node.first, env, ctx);
          for (const step of node.ops) {
            const right = evalNode(step.expr, env, ctx);
            if (!compareValues(step.op, left, right)) return false;
            left = right;
          }
          return true;
        }
        case "Index": {
          const obj = evalNode(node.obj, env, ctx);
          const idx = evalNode(node.index, env, ctx);
          try {
            return getIndex(obj, idx, node.line);
          } catch (e) {
            if (e instanceof FError && !e.line) e.line = node.line;
            throw e;
          }
        }
        case "Member": {
          const obj = evalNode(node.obj, env, ctx);
          try {
            return getMember(obj, node.name, node.line);
          } catch (e) {
            if (e instanceof FError && !e.line) e.line = node.line;
            throw e;
          }
        }
        case "Call": {
          const args = node.args.map((a) => evalNode(a, env, ctx));
          if (node.callee.type === "Member") {
            const obj = evalNode(node.callee.obj, env, ctx);
            try {
              return callMethod(obj, node.callee.name, args, ctx, node.line);
            } catch (e) {
              if (e instanceof FError && !e.line) e.line = node.line;
              throw e;
            }
          }
          const fn = evalNode(node.callee, env, ctx);
          if (typeof fn === "function") {
            try {
              return fn(...args);
            } catch (e) {
              if (e instanceof FError && !e.line) e.line = node.line;
              throw e;
            }
          }
          if (fn && fn.__fn) return callUserFn(fn, args, ctx, node.line);
          throw new FError("ErreurType", "objet non appelable : " + repr(fn), node.line);
        }
        default:
          throw new FError("ErreurRuntime", "expression inconnue", node.line);
      }
    }

    function assignTarget(target, value, env, ctx) {
      if (target.type === "Name") {
        env.set(target.name, value);
        return;
      }
      if (target.type === "Index") {
        const obj = evalNode(target.obj, env, ctx);
        const idx = evalNode(target.index, env, ctx);
        setIndex(obj, idx, value, target.line);
        return;
      }
      if (target.type === "List") {
        if (!Array.isArray(value) || value.length !== target.items.length) {
          throw new FError("ErreurValeur", "déballage impossible", target.line);
        }
        target.items.forEach((t, i) => assignTarget(t, value[i], env, ctx));
        return;
      }
      throw new FError("ErreurSyntaxe", "cible d'affectation invalide", target.line);
    }

    function callUserFn(fn, args, ctx, line) {
      if (args.length > fn.params.length) {
        throw new FError("ErreurType", "la fonction « " + fn.name + " » accepte au plus " + fn.params.length + " argument(s), " + args.length + " reçu(s)", line);
      }
      if (ctx.depth >= ctx.maxDepth) throw new FError("ErreurRecursion", "profondeur maximale d'appels dépassée", line);
      const local = new Env(fn.env);
      fn.params.forEach((p, i) => {
        if (i < args.length) local.set(p.name, args[i]);
        else if (p.default) local.set(p.name, evalNode(p.default, fn.env, ctx));
        else throw new FError("ErreurType", "argument manquant « " + p.name + " » pour « " + fn.name + " »", line);
      });
      ctx.depth++;
      try {
        execBlock(fn.body, local, ctx);
        return null;
      } catch (e) {
        if (e instanceof ReturnSignal) return e.value;
        throw e;
      } finally {
        ctx.depth--;
      }
    }

    function execBlock(body, env, ctx) {
      for (const stmt of body) {
        try {
          execStmt(stmt, env, ctx);
        } catch (e) {
          if (e instanceof FError && !e.line) e.line = stmt.line || 0;
          if (!(e instanceof FError) && !(e instanceof ReturnSignal) && !(e instanceof BreakSignal) && !(e instanceof ContinueSignal)) {
            throw e;
          }
          throw e;
        }
      }
    }

    function execStmt(stmt, env, ctx) {
      ctx.steps++;
      if (ctx.steps > ctx.maxSteps) throw new FError("ErreurRuntime", "limite d'exécution dépassée (boucle infinie ?)", stmt.line);
      switch (stmt.type) {
        case "ExprStmt":
          evalNode(stmt.expr, env, ctx);
          return;
        case "Assign": {
          const value = evalNode(stmt.value, env, ctx);
          assignTarget(stmt.target, value, env, ctx);
          return;
        }
        case "AugAssign": {
          let current;
          if (stmt.target.type === "Name") {
            if (!env.has(stmt.target.name) && ctx.builtins && Object.prototype.hasOwnProperty.call(ctx.builtins, stmt.target.name)) current = ctx.builtins[stmt.target.name];
            else {
              if (!env.has(stmt.target.name)) throw new FError("ErreurNom", "le nom « " + stmt.target.name + " » n'est pas défini", stmt.line);
              current = env.get(stmt.target.name);
            }
          } else if (stmt.target.type === "Index") {
            current = getIndex(evalNode(stmt.target.obj, env, ctx), evalNode(stmt.target.index, env, ctx), stmt.line);
          } else {
            throw new FError("ErreurSyntaxe", "cible d'affectation invalide", stmt.line);
          }
          const rhs = evalNode(stmt.value, env, ctx);
          const op = stmt.op.slice(0, -1);
          const value = applyBinary(op, current, rhs, stmt.line);
          assignTarget(stmt.target, value, env, ctx);
          return;
        }
        case "Def": {
          const fn = { __fn: true, name: stmt.name, params: stmt.params, body: stmt.body, env };
          env.set(stmt.name, fn);
          return;
        }
        case "If": {
          for (const br of stmt.branches) {
            if (truthy(evalNode(br.cond, env, ctx))) {
              execBlock(br.body, env, ctx);
              return;
            }
          }
          if (stmt.elseBody) execBlock(stmt.elseBody, env, ctx);
          return;
        }
        case "While": {
          while (truthy(evalNode(stmt.cond, env, ctx))) {
            ctx.steps++;
            if (ctx.steps > ctx.maxSteps) throw new FError("ErreurRuntime", "limite d'exécution dépassée (boucle infinie ?)", stmt.line);
            try {
              execBlock(stmt.body, env, ctx);
            } catch (e) {
              if (e instanceof BreakSignal) break;
              if (e instanceof ContinueSignal) continue;
              throw e;
            }
          }
          return;
        }
        case "For": {
          const iterable = evalNode(stmt.iter, env, ctx);
          if (!Array.isArray(iterable) && typeof iterable !== "string") {
            throw new FError("ErreurType", "objet non itérable dans la boucle pour", stmt.line);
          }
          for (const item of iterable) {
            ctx.steps++;
            if (ctx.steps > ctx.maxSteps) throw new FError("ErreurRuntime", "limite d'exécution dépassée (boucle infinie ?)", stmt.line);
            env.set(stmt.varName, item);
            try {
              execBlock(stmt.body, env, ctx);
            } catch (e) {
              if (e instanceof BreakSignal) break;
              if (e instanceof ContinueSignal) continue;
              throw e;
            }
          }
          return;
        }
        case "Return":
          throw new ReturnSignal(stmt.expr ? evalNode(stmt.expr, env, ctx) : null);
        case "Break":
          throw new BreakSignal();
        case "Continue":
          throw new ContinueSignal();
        case "Pass":
          return;
        case "Import": {
          for (const it of stmt.names) {
            const mod = getModule(it.module);
            env.set(it.alias || it.module, mod);
          }
          return;
        }
        case "FromImport": {
          const mod = getModule(stmt.module);
          for (const it of stmt.names) {
            if (Object.prototype.hasOwnProperty.call(mod, it.name)) env.set(it.alias || it.name, mod[it.name]);
            else throw new FError("ErreurImport", "le module « " + stmt.module + " » n'a pas d'attribut « " + it.name + " »", stmt.line);
          }
          return;
        }
        default:
          throw new FError("ErreurRuntime", "instruction inconnue", stmt.line);
      }
    }

    return { evalNode, execBlock, execStmt };
  }

  function escapeHtml(value) {
    return String(value == null ? "" : value).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  }

  function findWarnings(source) {
    const out = [];
    const declared = new Map();
    const stripStringsAndComment = (line) => {
      let out = "";
      let i = 0;
      const n = line.length;
      while (i < n) {
        const c = line[i];
        if (c === "#") break;
        if ((c === "f" || c === "F") && (line[i + 1] === '"' || line[i + 1] === "'")) {
          const quote = line[i + 1];
          let j = i + 2;
          let expr = "";
          while (j < n && line[j] !== quote) {
            if (line[j] === "\\" && j + 1 < n) { j += 2; continue; }
            if (line[j] === "{" && line[j + 1] === "{") { j += 2; continue; }
            if (line[j] === "}" && line[j + 1] === "}") { j += 2; continue; }
            if (line[j] === "{") {
              let depth = 1;
              let k = j + 1;
              let innerQuote = null;
              while (k < n && depth > 0) {
                const d = line[k];
                if (innerQuote) {
                  if (d === "\\" && k + 1 < n) { k += 2; continue; }
                  if (d === innerQuote) innerQuote = null;
                  k++;
                  continue;
                }
                if (d === '"' || d === "'") { innerQuote = d; k++; continue; }
                if (d === "{") depth++;
                else if (d === "}") { depth--; if (depth === 0) break; }
                k++;
              }
              expr += " " + line.slice(j + 1, k) + " ";
              j = k < n ? k + 1 : k;
              continue;
            }
            j++;
          }
          out += " " + stripStringsAndComment(expr) + " ";
          i = j < n ? j + 1 : j;
          continue;
        }
        if (c === '"' || c === "'") {
          const quote = c;
          i++;
          while (i < n && line[i] !== quote) {
            i += line[i] === "\\" && i + 1 < n ? 2 : 1;
          }
          if (i < n) i++;
          out += '""';
          continue;
        }
        out += c;
        i++;
      }
      return out;
    };
    const codeLines = String(source || "").split("\n").map(stripStringsAndComment);
    const assignRe = /^\s*([A-Za-zÀ-ÿ_][A-Za-zÀ-ÿ0-9_]*)\s*=(?!=)/;
    codeLines.forEach((line, i) => {
      const m = line.match(assignRe);
      if (m && !m[1].startsWith("_")) {
        if (!declared.has(m[1])) declared.set(m[1], { count: 0, line: i + 1 });
        declared.get(m[1]).count += 1;
      }
    });
    declared.forEach((info, name) => {
      if (info.count > 1) return;
      const re = new RegExp("(^|[^A-Za-zÀ-ÿ0-9_])" + name + "(?![A-Za-zÀ-ÿ0-9_])", "g");
      let uses = 0;
      codeLines.forEach((line) => {
        uses += (line.match(re) || []).length;
      });
      if (uses <= 1) out.push("Avertissement : la variable « " + name + " » est définie mais jamais utilisée (ligne " + info.line + ").");
    });
    return out;
  }

  function runFrython(source, options) {
    const started = typeof performance !== "undefined" && performance.now ? performance.now() : Date.now();
    const ctx = { out: [], steps: 0, maxSteps: options && options.maxSteps ? options.maxSteps : 600000, depth: 0, maxDepth: 260, inlineCache: new Map() };
    const warnings = findWarnings(source);
    ctx.builtins = null;
    try {
      const tokens = tokenize(source);
      const parser = new Parser(tokens);
      const ast = parser.parseProgram();
      if (options && options.parseOnly) {
        const elapsed = (typeof performance !== "undefined" && performance.now ? performance.now() : Date.now()) - started;
        return { ok: true, output: "", error: null, timeMs: elapsed, warnings };
      }
      const env = new Env(null);
      ctx.builtins = makeBuiltins(ctx);
      const engine = makeEval();
      engine.execBlock(ast, env, ctx);
      const elapsed = (typeof performance !== "undefined" && performance.now ? performance.now() : Date.now()) - started;
      return { ok: true, output: ctx.out.join("\n"), error: null, timeMs: elapsed, warnings };
    } catch (e) {
      const elapsed = (typeof performance !== "undefined" && performance.now ? performance.now() : Date.now()) - started;
      if (e instanceof FError) {
        return { ok: false, output: ctx.out.join("\n"), error: { kind: e.kind, message: e.message, line: e.line || 0 }, timeMs: elapsed, warnings };
      }
      if (e instanceof ReturnSignal) {
        return { ok: false, output: ctx.out.join("\n"), error: { kind: "ErreurSyntaxe", message: "« retourner » en dehors d'une fonction", line: 0 }, timeMs: elapsed, warnings };
      }
      return { ok: false, output: ctx.out.join("\n"), error: { kind: "ErreurRuntime", message: String(e && e.message ? e.message : e), line: 0 }, timeMs: elapsed, warnings };
    }
  }

  /* ------------------------------------------------------------------------
     Formateur simple
     ------------------------------------------------------------------------ */
  const DEDENT_KW = /^(sinon|sinonsi|elif|else|sauf|except|enfin|finally)\b/;
  function formatFrython(source) {
    const lines = String(source).replace(/\r\n?/g, "\n").split("\n");
    let level = 0;
    const out = [];
    for (const raw of lines) {
      const trimmed = raw.replace(/\t/g, "    ").trim().replace(/\s+$/, "");
      if (!trimmed) {
        if (out.length && out[out.length - 1] !== "") out.push("");
        continue;
      }
      if (DEDENT_KW.test(trimmed) && level > 0) level--;
      out.push("    ".repeat(level) + trimmed);
      const codeOnly = trimmed.replace(/#.*$/, "").trim();
      if (codeOnly.endsWith(":")) level++;
    }
    while (out.length && out[out.length - 1] === "") out.pop();
    return out.join("\n") + "\n";
  }

  const api = { runFrython, formatFrython, tokenize };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  global.FrythonMini = api;

  /* ------------------------------------------------------------------------
     Interface navigateur
     ------------------------------------------------------------------------ */
  if (typeof document === "undefined") return;

  const EXAMPLES = {
    hello: {
      label: "Bonjour",
      code: `# Bonjour depuis le navigateur
prenom = "Frython"
age = 3

afficher(f"Bonjour {prenom} !")
afficher("Langage natif en Rust, sans Python à l'exécution.")

si age >= 2:
    afficher("Modules natifs et paquets disponibles.")
`
    },
    fibonacci: {
      label: "Fibonacci",
      code: `# Fibonacci récursif : le palier entier de Frython
déf fibonacci(n):
    si n <= 1:
        retourner n
    retourner fibonacci(n - 1) + fibonacci(n - 2)

pour i dans intervalle(12):
    afficher(f"F({i}) = {fibonacci(i)}")
`
    },
    crible: {
      label: "Crible d'Ératosthène",
      code: `# Nombres premiers jusqu'à 50
déf crible(n):
    drapeaux = [Vrai] * (n + 1)
    drapeaux[0] = Faux
    drapeaux[1] = Faux
    p = 2
    tantque p * p <= n:
        si drapeaux[p]:
            j = p * p
            tantque j <= n:
                drapeaux[j] = Faux
                j += p
        p += 1
    premiers = []
    pour i dans intervalle(2, n + 1):
        si drapeaux[i]:
            premiers.ajouter(i)
    retourner premiers

afficher(crible(50))
`
    },
    natifs: {
      label: "Modules natifs",
      code: `# Aperçu des modules natifs (version navigateur)
importer empreintes
importer regex
importer parallelisme

afficher("SHA-256 de 'abc' :")
afficher(empreintes.sha256("abc"))

afficher("Nombres trouvés :")
afficher(regex.trouver_tous("\\\\d+", "1, 22, 333"))

afficher("Cœurs détectés :", parallelisme.nb_coeurs())
`
    }
  };

  function initPlayground() {
    const editor = document.querySelector("#pg-editor");
    if (!editor) return;
    const gutter = document.querySelector("#pg-gutter");
    const consoleOut = document.querySelector("#pg-output");
    const timeEl = document.querySelector("#pg-time");
    const statusEl = document.querySelector("#pg-status-text");
    const posEl = document.querySelector("#pg-pos");
    const exampleSelect = document.querySelector("#pg-example");
    const versionSelect = document.querySelector("#pg-version");
    const runBtn = document.querySelector("#pg-run");
    const formatBtn = document.querySelector("#pg-format");
    const shareBtn = document.querySelector("#pg-share");
    const clearBtn = document.querySelector("#pg-clear");
    const ide = document.querySelector("#pg-ide");
    const resizer = document.querySelector("#pg-resizer");
    let errorLine = 0;
    let lintTimer = null;
    let lintFailed = false;
    let lastRunStatus = { text: "Prêt", cls: "" };
    const COMPLETIONS = [
      "afficher", "si", "sinonsi", "sinon", "tantque", "pour", "dans", "déf", "retourner", "casser", "continuer", "passer",
      "classe", "soi", "essayer", "sauf", "enfin", "lever", "affirmer", "importer", "de", "comme", "Vrai", "Faux", "Rien",
      "intervalle", "longueur", "texte", "entier", "decimal", "liste", "ouvrir", "lire_lignes", "lire_texte", "ecrire_texte",
      "regex", "empreintes", "sha256", "trouver_tous", "chercher", "remplacer", "diviser", "compiler", "parallelisme", "nb_coeurs",
      "statistiques", "moyenne", "maximum", "minimum", "etendue", "normaliser", "fichiers", "image", "arrondi", "plafond", "plancher",
    ];
    const completionBox = document.createElement("div");
    completionBox.className = "pg-completion";
    completionBox.id = "pg-completion";
    completionBox.setAttribute("role", "listbox");
    completionBox.setAttribute("aria-label", "Suggestions de code");
    completionBox.hidden = true;
    document.body.appendChild(completionBox);
    let completionState = { items: [], index: 0, start: 0, end: 0, word: "" };

    const notify = (msg) => (typeof global.frythonToast === "function" ? global.frythonToast(msg) : null);
    const prefsAllowed = () => {
      try {
        const p = JSON.parse(localStorage.getItem("frython_prefs") || "null");
        return !(p && p.preferences === false);
      } catch (e) {
        return true;
      }
    };

    function setGutter() {
      const count = editor.value.split("\n").length;
      let html = "";
      for (let i = 1; i <= count; i++) html += (i === errorLine ? '<span class="line-err">' + i + "</span>" : String(i)) + "\n";
      gutter.innerHTML = html;
    }
    function updatePos() {
      const before = editor.value.slice(0, editor.selectionStart);
      const lines = before.split("\n");
      if (posEl) posEl.textContent = "Ln " + lines.length + ", Col " + (lines[lines.length - 1].length + 1);
    }
    function saveCode() {
      if (!prefsAllowed()) return;
      try {
        localStorage.setItem("frython_playground_code", editor.value);
      } catch (e) {}
    }
    function loadCode(code) {
      editor.value = code;
      errorLine = 0;
      hideCompletion();
      setGutter();
      updatePos();
      saveCode();
    }
    function encodeCode(text) {
      const bytes = new TextEncoder().encode(text);
      let bin = "";
      bytes.forEach((b) => (bin += String.fromCharCode(b)));
      return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
    }
    function decodeCode(text) {
      try {
        const b64 = text.replace(/-/g, "+").replace(/_/g, "/");
        const bin = atob(b64 + "===".slice((b64.length + 3) % 4));
        const bytes = Uint8Array.from(bin, (c) => c.charCodeAt(0));
        return new TextDecoder().decode(bytes);
      } catch (e) {
        return null;
      }
    }

    function hideCompletion() {
      completionBox.hidden = true;
      completionState = { items: [], index: 0, start: 0, end: 0, word: "" };
    }
    function positionCompletion() {
      const rect = editor.getBoundingClientRect();
      const cs = getComputedStyle(editor);
      const lineHeight = parseFloat(cs.lineHeight) || 21;
      const padTop = parseFloat(cs.paddingTop) || 16;
      const padLeft = parseFloat(cs.paddingLeft) || 14;
      const before = editor.value.slice(0, editor.selectionStart);
      const lines = before.split("\n");
      const col = lines[lines.length - 1].length;
      let charW = 8;
      try {
        const canvas = document.createElement("canvas");
        const g = canvas.getContext("2d");
        g.font = cs.font || cs.fontSize + " " + cs.fontFamily;
        charW = g.measureText("M").width || 8;
      } catch (e) {}
      const top = Math.max(8, Math.min(window.innerHeight - 160, rect.top + padTop + lines.length * lineHeight - editor.scrollTop));
      const left = Math.max(8, Math.min(window.innerWidth - 210, rect.left + padLeft + col * charW - editor.scrollLeft));
      completionBox.style.top = top + "px";
      completionBox.style.left = left + "px";
    }
    function renderCompletion() {
      completionBox.innerHTML = "";
      completionState.items.forEach((item, i) => {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.tabIndex = -1;
        btn.setAttribute("role", "option");
        btn.setAttribute("aria-selected", String(i === completionState.index));
        btn.className = i === completionState.index ? "is-active" : "";
        btn.textContent = item;
        btn.addEventListener("mousedown", (e) => {
          e.preventDefault();
          acceptCompletion(i);
        });
        completionBox.appendChild(btn);
      });
      completionBox.hidden = false;
      positionCompletion();
    }
    function updateCompletions() {
      const pos = editor.selectionStart;
      if (pos !== editor.selectionEnd) {
        hideCompletion();
        return;
      }
      const m = editor.value.slice(0, pos).match(/([A-Za-zÀ-ÿ_][\wÀ-ÿ]*)$/);
      if (!m) {
        hideCompletion();
        return;
      }
      const right = editor.value.slice(pos).match(/^[\wÀ-ÿ]*/);
      const tail = right ? right[0] : "";
      const word = m[1] + tail;
      if (m[1].length < 2) {
        hideCompletion();
        return;
      }
      const q = word.toLowerCase();
      const items = COMPLETIONS.filter((w) => w.toLowerCase().startsWith(q) && w.toLowerCase() !== q).slice(0, 8);
      if (!items.length) {
        hideCompletion();
        return;
      }
      completionState = { items: items, index: 0, start: pos - m[1].length, end: pos + tail.length, word: word };
      renderCompletion();
    }
    function acceptCompletion(i) {
      if (!completionState.items.length) return;
      const item = completionState.items[i == null ? completionState.index : i];
      if (!item) return;
      const start = completionState.start;
      const end = completionState.end;
      editor.value = editor.value.slice(0, start) + item + editor.value.slice(end);
      const caret = start + item.length;
      editor.setSelectionRange(caret, caret);
      hideCompletion();
      errorLine = 0;
      setGutter();
      updatePos();
      saveCode();
      scheduleLint();
    }
    function applyStatus(text, cls) {
      if (!statusEl) return;
      statusEl.textContent = text;
      statusEl.className = cls;
    }
    function scheduleLint() {
      clearTimeout(lintTimer);
      lintTimer = setTimeout(() => {
        const res = api.runFrython(editor.value, { parseOnly: true });
        errorLine = res.error && res.error.line ? res.error.line : 0;
        setGutter();
        if (res.error) {
          lintFailed = true;
          applyStatus("Erreur de syntaxe", "err");
        } else if (lintFailed) {
          lintFailed = false;
          applyStatus(lastRunStatus.text, lastRunStatus.cls);
        }
      }, 320);
    }

    function clearConsole() {
      consoleOut.innerHTML = "";
      if (timeEl) timeEl.textContent = "";
    }

    function run() {
      clearConsole();
      hideCompletion();
      const res = api.runFrython(editor.value);
      errorLine = 0;
      let html = "";
      if (res.output) html += escapeHtml(res.output);
      if (res.error) {
        errorLine = res.error.line || 0;
        const prefix = res.output ? "\n" : "";
        html += '<span class="out-err">' + escapeHtml(prefix + res.error.kind + ": " + res.error.message + (res.error.line ? " (ligne " + res.error.line + ")" : "")) + "</span>";
      }
      (res.warnings || []).forEach((w) => {
        html += (html ? "\n" : "") + '<span class="out-warn">' + escapeHtml(w) + "</span>";
      });
      if (!html) html = '<span class="out-muted">(aucune sortie)</span>';
      consoleOut.innerHTML = html;
      if (timeEl) timeEl.textContent = "⏱ " + res.timeMs.toFixed(2).replace(".", ",") + " ms";
      const syntaxError = res.error && res.error.kind === "ErreurSyntaxe";
      lastRunStatus = { text: res.ok ? "Exécution réussie" : syntaxError ? "Erreur de syntaxe" : "Erreur", cls: res.ok ? "ok" : "err" };
      lintFailed = false;
      applyStatus(lastRunStatus.text, lastRunStatus.cls);
      setGutter();
      consoleOut.scrollTop = 0;
    }

    // Code initial : hash #code=, sinon sauvegarde locale, sinon exemple.
    let initial = null;
    if (location.hash.startsWith("#code=")) initial = decodeCode(location.hash.slice(6));
    if (!initial && prefsAllowed()) {
      try {
        initial = localStorage.getItem("frython_playground_code");
      } catch (e) {}
    }
    if (!initial) initial = EXAMPLES.hello.code;
    editor.value = initial;
    setGutter();
    updatePos();

    if (exampleSelect) {
      Object.entries(EXAMPLES).forEach(([id, ex]) => {
        const opt = document.createElement("option");
        opt.value = id;
        opt.textContent = ex.label;
        exampleSelect.appendChild(opt);
      });
      exampleSelect.addEventListener("change", () => {
        const ex = EXAMPLES[exampleSelect.value];
        if (ex) {
          loadCode(ex.code);
          run();
        }
      });
    }
    if (runBtn) runBtn.addEventListener("click", run);
    if (formatBtn) {
      formatBtn.addEventListener("click", () => {
        loadCode(api.formatFrython(editor.value));
        notify("Code formaté");
      });
    }
    if (shareBtn) {
      shareBtn.addEventListener("click", async () => {
        const url = location.origin + location.pathname + "#code=" + encodeCode(editor.value);
        history.replaceState(null, "", "#code=" + encodeCode(editor.value));
        try {
          await navigator.clipboard.writeText(url);
          notify("Lien partageable copié");
        } catch (e) {
          notify("Lien ajouté à la barre d'adresse");
        }
      });
    }
    if (clearBtn) clearBtn.addEventListener("click", () => {
      clearConsole();
      errorLine = 0;
      setGutter();
      lastRunStatus = { text: "Prêt", cls: "" };
      lintFailed = false;
      applyStatus("Prêt", "");
      editor.focus();
    });
    if (versionSelect) versionSelect.addEventListener("change", () => {
      if (versionSelect.value !== "stable") {
        versionSelect.value = "stable";
        notify("La version Nightly n'est pas encore publiée");
      }
    });

    editor.addEventListener("input", () => {
      errorLine = 0;
      setGutter();
      updatePos();
      saveCode();
      updateCompletions();
      scheduleLint();
    });
    editor.addEventListener("blur", () => setTimeout(hideCompletion, 120));
    editor.addEventListener("scroll", () => {
      gutter.scrollTop = editor.scrollTop;
      hideCompletion();
    });
    editor.addEventListener("keyup", updatePos);
    editor.addEventListener("click", () => {
      updatePos();
      hideCompletion();
    });
    editor.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
        e.preventDefault();
        run();
        return;
      }
      if (!completionBox.hidden && completionState.items.length) {
        if (e.key === "ArrowDown" || e.key === "ArrowUp") {
          e.preventDefault();
          const step = e.key === "ArrowDown" ? 1 : -1;
          completionState.index = (completionState.index + step + completionState.items.length) % completionState.items.length;
          renderCompletion();
          return;
        }
        if (e.key === "Escape") {
          e.preventDefault();
          hideCompletion();
          return;
        }
        if (e.key === "Tab" || (e.key === "Enter" && !e.shiftKey)) {
          e.preventDefault();
          acceptCompletion();
          return;
        }
      }
      if (e.key === "Tab") {
        e.preventDefault();
        const start = editor.selectionStart;
        const end = editor.selectionEnd;
        editor.setRangeText("    ", start, end, "end");
        updatePos();
        setGutter();
        saveCode();
        return;
      }
      if (e.key === "Enter" && !e.shiftKey) {
        const start = editor.selectionStart;
        const before = editor.value.slice(0, start);
        const lineStart = before.lastIndexOf("\n") + 1;
        const line = before.slice(lineStart);
        const indentMatch = line.match(/^[ \t]*/);
        let indent = indentMatch ? indentMatch[0] : "";
        const codePart = line.replace(/#.*$/, "").trimEnd();
        if (codePart.endsWith(":")) indent += "    ";
        e.preventDefault();
        editor.setRangeText("\n" + indent, start, editor.selectionEnd, "end");
        updatePos();
        setGutter();
        saveCode();
      }
    });

    // Panneau console redimensionnable (bureau uniquement).
    if (resizer && ide) {
      const isCompactLayout = () =>
        window.matchMedia ? window.matchMedia("(max-width: 980px)").matches : window.innerWidth <= 980;
      const syncResizerAria = () => {
        if (isCompactLayout()) {
          resizer.setAttribute("aria-hidden", "true");
          ["role", "tabindex", "title", "aria-label", "aria-orientation", "aria-valuenow", "aria-valuemin", "aria-valuemax"].forEach((a) => resizer.removeAttribute(a));
          return;
        }
        const cur = Math.max(32, Math.min(72, parseFloat(ide.style.getPropertyValue("--split")) || parseFloat(getComputedStyle(ide).getPropertyValue("--split")) || 58));
        resizer.removeAttribute("aria-hidden");
        resizer.setAttribute("role", "separator");
        resizer.setAttribute("tabindex", "0");
        resizer.setAttribute("title", "Glisser ou utiliser les flèches pour redimensionner");
        resizer.setAttribute("aria-label", "Redimensionner l'éditeur et la console");
        resizer.setAttribute("aria-orientation", "vertical");
        resizer.setAttribute("aria-valuemin", "32");
        resizer.setAttribute("aria-valuemax", "72");
        resizer.setAttribute("aria-valuenow", String(Math.round(cur)));
      };
      syncResizerAria();
      window.addEventListener("resize", syncResizerAria);
      if (typeof ResizeObserver !== "undefined") {
        new ResizeObserver(syncResizerAria).observe(ide);
      }
      let dragging = false;
      const setSplit = (pct) => {
        const next = Math.max(32, Math.min(72, pct));
        ide.style.setProperty("--split", next + "%");
        resizer.setAttribute("aria-valuenow", String(Math.round(next)));
      };
      const onMove = (e) => {
        if (!dragging) return;
        const r = ide.getBoundingClientRect();
        setSplit(((e.clientX - r.left) / r.width) * 100);
      };
      resizer.addEventListener("pointerdown", (e) => {
        if (isCompactLayout()) return;
        dragging = true;
        resizer.setPointerCapture(e.pointerId);
        document.body.style.cursor = "col-resize";
      });
      resizer.addEventListener("pointermove", onMove);
      const stop = () => {
        dragging = false;
        document.body.style.cursor = "";
      };
      resizer.addEventListener("pointerup", stop);
      resizer.addEventListener("pointercancel", stop);
      resizer.addEventListener("keydown", (e) => {
        if (isCompactLayout()) return;
        if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
        e.preventDefault();
        const cur = parseFloat(ide.style.getPropertyValue("--split")) || parseFloat(getComputedStyle(ide).getPropertyValue("--split")) || 58;
        setSplit(cur + (e.key === "ArrowRight" ? 4 : -4));
      });
    }

    window.addEventListener("hashchange", () => {
      if (location.hash.startsWith("#code=")) {
        const code = decodeCode(location.hash.slice(6));
        if (code !== null) loadCode(code);
      }
    });

    // Premier exemple (ou code partagé / sauvegardé) exécuté automatiquement.
    run();
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", initPlayground);
  else initPlayground();
})(typeof window !== "undefined" ? window : globalThis);
