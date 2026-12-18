//! The string literals of a Rust source, each with the brackets it sits in, outside comments and test code.
//!
//! The scanner knows just enough of Rust to say where a literal is: the call or macro it is an argument of, which argument it is,
//! and the field it is the value of. It never panics on a text that is not Rust.

/// A bracket the literal is inside: who it belongs to and which argument of it the literal is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// `name` for `name(`, `.name` for a method, `name!` for a macro, the type's name for a struct literal; `None` for a bare bracket.
    pub callee: Option<String>,
    /// The argument the literal is in, from 0.
    pub arg: usize,
    /// A number of its own, the same for every literal of the same bracket.
    pub frame: usize,
}

/// A string literal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Literal {
    /// The text, with escapes read.
    pub text: String,
    /// The line it starts on, from 1.
    pub line: usize,
    /// The brackets around it, the innermost last.
    pub calls: Vec<Call>,
    /// The field it is the value of (`label` for `label: "…"`).
    pub field: Option<String>,
    /// The words of a `// i18n:` comment on the line above.
    pub note: Option<String>,
}

impl Literal {
    /// The innermost bracket.
    pub fn call(&self) -> Option<&Call> {
        self.calls.last()
    }

    /// The name of the innermost bracket (`""` for none).
    pub fn callee(&self) -> &str {
        self.call().and_then(|c| c.callee.as_deref()).unwrap_or_default()
    }
}

/// What the scanner sees of the text.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
    Ident(String),
    Punct(char),
    Text { text: String, line: usize },
}

/// The literals of `source`.
pub fn literals(source: &str) -> Vec<Literal> {
    let (tokens, notes) = tokens(source);
    let mut found = Vec::new();
    let mut calls: Vec<Call> = Vec::new();
    let mut frames = 0usize;
    let mut test = TestItems::default();
    for (at, token) in tokens.iter().enumerate() {
        if test.skips(&tokens, at) {
            continue;
        }
        match token {
            Token::Punct('(' | '[' | '{') => {
                frames += 1;
                calls.push(Call { callee: callee_before(&tokens, at), arg: 0, frame: frames });
            }
            Token::Punct(')' | ']' | '}') => {
                calls.pop();
            }
            Token::Punct(',') => {
                if let Some(call) = calls.last_mut() {
                    call.arg += 1;
                }
            }
            Token::Text { text, line } => found.push(Literal {
                text: text.clone(),
                line: *line,
                calls: calls.clone(),
                field: field_before(&tokens, at),
                note: notes.iter().find(|(l, _)| l + 1 == *line).map(|(_, n)| n.clone()),
            }),
            Token::Punct(_) | Token::Ident(_) => {}
        }
    }
    found
}

/// The token `back` places before `at`.
fn before(tokens: &[Token], at: usize, back: usize) -> Option<&Token> {
    at.checked_sub(back).and_then(|i| tokens.get(i))
}

/// The name the bracket at `at` belongs to.
fn callee_before(tokens: &[Token], at: usize) -> Option<String> {
    match before(tokens, at, 1)? {
        Token::Ident(name) => match before(tokens, at, 2) {
            Some(Token::Punct('.')) => Some(format!(".{name}")),
            _ => Some(name.clone()),
        },
        Token::Punct('!') => match before(tokens, at, 2) {
            Some(Token::Ident(name)) => Some(format!("{name}!")),
            _ => None,
        },
        _ => None,
    }
}

/// The field the literal at `at` is the value of: `name: "…"`, not a path's `::`.
fn field_before(tokens: &[Token], at: usize) -> Option<String> {
    let (Some(Token::Punct(':')), Some(Token::Ident(name))) = (before(tokens, at, 1), before(tokens, at, 2)) else { return None };
    (!matches!(before(tokens, at, 3), Some(Token::Punct(':')))).then(|| name.clone())
}

/// The `#[cfg(test)]` and `#[cfg(kani)]` items, which the scanner reads past.
#[derive(Default)]
struct TestItems {
    /// Whether an item is being skipped, from its attribute to its end.
    skipping: bool,
    /// The braces opened inside the skipped item.
    braces: usize,
    /// The brackets and parentheses opened inside it, so that a `;` inside one does not end it.
    others: usize,
}

impl TestItems {
    /// Whether the token at `at` belongs to a skipped item.
    fn skips(&mut self, tokens: &[Token], at: usize) -> bool {
        if !self.skipping {
            if is_test_attribute(tokens, at) {
                self.skipping = true;
                self.braces = 0;
                self.others = 0;
                return true;
            }
            return false;
        }
        match tokens.get(at) {
            Some(Token::Punct('{')) => self.braces += 1,
            Some(Token::Punct('}')) => {
                self.braces = self.braces.saturating_sub(1);
                if self.braces == 0 {
                    self.skipping = false;
                }
            }
            Some(Token::Punct('(' | '[')) => self.others += 1,
            Some(Token::Punct(')' | ']')) => self.others = self.others.saturating_sub(1),
            Some(Token::Punct(';')) if self.braces == 0 && self.others == 0 => self.skipping = false,
            _ => {}
        }
        true
    }
}

/// The tokens of `#[cfg(test)]`.
const ATTRIBUTE_TOKENS: usize = 7;

/// Whether the tokens from `at` are `#[cfg(test)]` or `#[cfg(kani)]`.
fn is_test_attribute(tokens: &[Token], at: usize) -> bool {
    let word = |i: usize| match tokens.get(at + i) {
        Some(Token::Ident(name)) => name.as_str(),
        _ => "",
    };
    let punct = |i: usize, c: char| tokens.get(at + i) == Some(&Token::Punct(c));
    punct(0, '#') && punct(1, '[') && word(2) == "cfg" && punct(3, '(') && matches!(word(4), "test" | "kani") && punct(5, ')') && punct(6, ']')
}

/// The names of the modules `source` declares behind `#[cfg(test)]` or `#[cfg(kani)]` (`mod name;`): their files are test code.
pub fn test_modules(source: &str) -> Vec<String> {
    let (tokens, _) = tokens(source);
    (0..tokens.len()).filter(|&at| is_test_attribute(&tokens, at)).filter_map(|at| declared_module(&tokens, at + ATTRIBUTE_TOKENS)).collect()
}

/// The name in `mod name;` at `at`, after any `pub` or `pub(crate)`.
fn declared_module(tokens: &[Token], mut at: usize) -> Option<String> {
    if tokens.get(at) == Some(&Token::Ident("pub".to_owned())) {
        at += 1;
        if tokens.get(at) == Some(&Token::Punct('(')) {
            at += tokens.get(at..)?.iter().position(|t| *t == Token::Punct(')'))? + 1;
        }
    }
    match (tokens.get(at), tokens.get(at + 1), tokens.get(at + 2)) {
        (Some(Token::Ident(word)), Some(Token::Ident(name)), Some(Token::Punct(';'))) if word == "mod" => Some(name.clone()),
        _ => None,
    }
}

/// The tokens of `source` with its comments left out, and the `// i18n:` notes with the line each is on.
fn tokens(source: &str) -> (Vec<Token>, Vec<(usize, String)>) {
    let mut reader = Reader { rest: source, line: 1 };
    let mut tokens = Vec::new();
    let mut notes = Vec::new();
    while let Some(next) = reader.peek() {
        if reader.rest.starts_with("//") {
            let line = reader.line;
            let comment = reader.take_while(|c| c != '\n');
            if let Some(note) = comment.strip_prefix("// i18n:") {
                notes.push((line, note.trim().to_owned()));
            }
        } else if reader.rest.starts_with("/*") {
            reader.block_comment();
        } else if next == '"' {
            let line = reader.line;
            tokens.push(Token::Text { text: reader.string(), line });
        } else if next == '\'' {
            reader.character_or_lifetime();
        } else if next.is_alphabetic() || next == '_' {
            let line = reader.line;
            let name = reader.take_while(|c| c.is_alphanumeric() || c == '_');
            match reader.raw_string(name) {
                Some(text) => tokens.push(Token::Text { text, line }),
                None => tokens.push(Token::Ident(name.to_owned())),
            }
        } else {
            reader.advance();
            if !next.is_whitespace() {
                tokens.push(Token::Punct(next));
            }
        }
    }
    (tokens, notes)
}

/// The text still to read, and the line it starts on.
struct Reader<'a> {
    rest: &'a str,
    line: usize,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> Option<char> {
        self.rest.chars().next()
    }

    fn advance(&mut self) -> Option<char> {
        let next = self.rest.chars().next()?;
        self.rest = self.rest.get(next.len_utf8()..).unwrap_or_default();
        if next == '\n' {
            self.line += 1;
        }
        Some(next)
    }

    /// Reads while `keep` says so, and gives what was read.
    fn take_while(&mut self, keep: impl Fn(char) -> bool) -> &'a str {
        let start = self.rest;
        while self.peek().is_some_and(&keep) {
            self.advance();
        }
        start.get(..start.len() - self.rest.len()).unwrap_or_default()
    }

    fn block_comment(&mut self) {
        let mut depth = 0usize;
        while self.peek().is_some() {
            if self.rest.starts_with("/*") {
                depth += 1;
                self.advance();
                self.advance();
            } else if self.rest.starts_with("*/") {
                depth = depth.saturating_sub(1);
                self.advance();
                self.advance();
                if depth == 0 {
                    break;
                }
            } else {
                self.advance();
            }
        }
    }

    /// The body of a `"…"` literal, with its escapes read; the opening quote is next.
    fn string(&mut self) -> String {
        self.advance();
        let mut text = String::new();
        while let Some(c) = self.advance() {
            match c {
                '"' => break,
                '\\' => self.escape(&mut text),
                other => text.push(other),
            }
        }
        text
    }

    /// One escape after its `\`.
    fn escape(&mut self, text: &mut String) {
        match self.advance() {
            Some('n') => text.push('\n'),
            Some('t') => text.push('\t'),
            Some('r') => text.push('\r'),
            Some('0') => text.push('\0'),
            Some('x') => {
                let digits: String = [self.advance(), self.advance()].into_iter().flatten().collect();
                text.extend(u32::from_str_radix(&digits, 16).ok().and_then(char::from_u32));
            }
            Some('u') => {
                self.advance();
                let digits = self.take_while(|c| c != '}' && c != '"').replace('_', "");
                if self.peek() == Some('}') {
                    self.advance();
                }
                text.extend(u32::from_str_radix(&digits, 16).ok().and_then(char::from_u32));
            }
            // A line continuation: the line break and the blanks that start the next line are not part of the text.
            Some('\n') => {
                self.take_while(char::is_whitespace);
            }
            Some(other) => text.push(other),
            None => {}
        }
    }

    /// The body of a raw literal when `name` is its prefix (`r`, `br`, `cr`) and its hashes and quote follow.
    fn raw_string(&mut self, name: &str) -> Option<String> {
        if !matches!(name, "r" | "br" | "cr") {
            return None;
        }
        let hashes = self.rest.chars().take_while(|&c| c == '#').count();
        if !self.rest.get(hashes..)?.starts_with('"') {
            return None;
        }
        for _ in 0..=hashes {
            self.advance();
        }
        let close = format!("\"{}", "#".repeat(hashes));
        let start = self.rest;
        while self.peek().is_some() && !self.rest.starts_with(&close) {
            self.advance();
        }
        let text = start.get(..start.len() - self.rest.len()).unwrap_or_default().to_owned();
        for _ in 0..=hashes {
            self.advance();
        }
        Some(text)
    }

    /// A character literal (`'x'`, `'\n'`, `'\u{…}'`), or just the quote of a lifetime or a label.
    fn character_or_lifetime(&mut self) {
        self.advance();
        let mut ahead = self.rest.chars();
        match (ahead.next(), ahead.next()) {
            (Some('\\'), _) => {
                self.advance();
                self.advance();
                self.take_while(|c| c != '\'' && c != '\n');
                if self.peek() == Some('\'') {
                    self.advance();
                }
            }
            (Some(_), Some('\'')) => {
                self.advance();
                self.advance();
            }
            _ => {}
        }
    }
}
