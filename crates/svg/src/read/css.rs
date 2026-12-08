//! The style sheets of a drawing: `style` elements and `style` attributes, and which declarations reach an element.
//!
//! **Copied and changed from `storytold/vectorcraft` (MIT or Apache-2.0), commit `690864d4`, `crates/svg/src/import/css.rs`**: the split of
//! declarations at the semicolons outside quotes and brackets, the removal of comments, the walk of rules and at-rules, the selector parser
//! for types, classes, ids and attributes with descendant and child combinators, the memoised match and the index of rules by the compound
//! on the right. Changed here: no `:not()`, the interaction states select nothing, every selector the engine does not support is reported
//! and not silently dropped, every match is charged to a budget, and the rules count against a cap (`docs/provenance.md`).
//!
//! Precedence: `!important`, then the `style` attribute, then the selector's specificity, then the order in the sheet. A presentation
//! attribute applies only when no declaration sets the property.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_container::xml::{El, Node};

use super::error::ReadError;

/// The most rules (a rule per selector) of all style sheets.
const MAX_RULES: usize = 4_096;
/// The most compounds of one selector.
const MAX_COMPOUNDS: usize = 16;
/// The most declarations of one block or `style` attribute.
const MAX_DECLARATIONS: usize = 256;

/// One `name: value` declaration; the name is in lower case.
#[derive(Debug, Clone)]
pub(super) struct Declaration {
    pub name: String,
    pub value: String,
    pub important: bool,
}

/// Splits on the `;`s that are outside quoted strings and brackets (`url(data:…;base64,…)`).
fn split_declarations(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut depth, mut quote, mut escaped) = (0, 0usize, None::<char>, false);
    for (i, c) in s.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if let Some(q) = quote {
            if c == q {
                quote = None;
            }
        } else {
            match c {
                '\'' | '"' => quote = Some(c),
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                ';' if depth == 0 => {
                    parts.push(s.get(start..i).unwrap_or_default());
                    start = i + 1;
                }
                _ => {}
            }
        }
    }
    parts.push(s.get(start..).unwrap_or_default());
    parts
}

/// The declarations of a block or a `style` attribute. `Err` for more than [`MAX_DECLARATIONS`].
pub(super) fn declarations(s: &str) -> Result<Vec<Declaration>, ReadError> {
    let text = without_comments(s);
    let mut out = Vec::new();
    for part in split_declarations(&text) {
        let Some((name, value)) = part.split_once(':') else { continue };
        let value = value.trim();
        let stem = value.len().checked_sub("important".len()).and_then(|i| value.get(..i).zip(value.get(i..)));
        let flagged = stem.filter(|(_, word)| word.eq_ignore_ascii_case("important"));
        let (value, important) = match flagged.map(|(head, _)| head.trim_end()).and_then(|v| v.strip_suffix('!')) {
            Some(v) => (v.trim_end(), true),
            None => (value, false),
        };
        if out.len() >= MAX_DECLARATIONS {
            return Err(ReadError::TooLarge { what: "declarations in one style rule", limit: MAX_DECLARATIONS as u64 });
        }
        out.push(Declaration { name: name.trim().to_ascii_lowercase(), value: value.to_owned(), important });
    }
    Ok(out)
}

/// One compound selector (`path.a.b#c[x=y]`).
#[derive(Debug, Default)]
struct Compound {
    tag: Option<String>,
    ids: Vec<String>,
    classes: Vec<String>,
    attrs: Vec<(String, Option<String>)>,
    /// `:root`: only the outermost element.
    root: bool,
    /// An interaction state (`:hover`): nothing at rest has it.
    never: bool,
}

impl Compound {
    fn matches(&self, el: &El, is_root: bool) -> bool {
        !self.never
            && (!self.root || is_root)
            && self.tag.as_deref().is_none_or(|t| el.local() == t)
            && self.ids.iter().all(|id| el.attr("id") == Some(id.as_str()))
            && (self.classes.is_empty() || el.attr("class").is_some_and(|c| self.classes.iter().all(|k| c.split_ascii_whitespace().any(|x| x == k))))
            && self.attrs.iter().all(|(name, value)| el.attr(name).is_some_and(|x| value.as_deref().is_none_or(|v| x == v)))
    }

    /// What one test of this compound against `el` costs: its parts, each a look through the element's attributes or its classes.
    fn cost(&self, el: &El) -> u64 {
        let parts = self.classes.len() + self.attrs.len() + self.ids.len();
        let looked = 1 + el.attrs.len() / 16 + el.attr("class").map_or(0, str::len) / 64;
        1 + (parts as u64).saturating_mul(looked as u64)
    }
}

/// A selector, the compound on the right first; each flag says whether the compound before it must be the child (true) or a descendant of
/// the next one.
#[derive(Debug)]
struct Selector {
    parts: Vec<(Compound, bool)>,
    /// (ids, classes and attributes and states, types).
    specificity: (u32, u32, u32),
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

type Chars<'a> = std::iter::Peekable<std::str::Chars<'a>>;

fn ident(chars: &mut Chars<'_>) -> Option<String> {
    let mut out = String::new();
    while let Some(&c) = chars.peek().filter(|c| is_ident(**c)) {
        out.push(c);
        chars.next();
    }
    (!out.is_empty()).then_some(out)
}

/// Reads one simple selector, `c` first, into `compound`. `None` for one this cascade does not support.
fn simple(chars: &mut Chars<'_>, c: char, compound: &mut Compound) -> Option<()> {
    match c {
        '*' => {
            chars.next();
        }
        '#' => {
            chars.next();
            compound.ids.push(ident(chars)?);
        }
        '.' => {
            chars.next();
            compound.classes.push(ident(chars)?);
        }
        '[' => {
            chars.next();
            let body: String = chars.by_ref().take_while(|c| *c != ']').collect();
            let (name, value) = match body.split_once('=') {
                Some((n, v)) => (n.trim(), Some(v.trim().trim_matches(|c| c == '"' || c == '\'').to_owned())),
                None => (body.trim(), None),
            };
            if name.is_empty() || !name.chars().all(is_ident) {
                return None;
            }
            compound.attrs.push((name.to_owned(), value));
        }
        ':' => {
            chars.next();
            match ident(chars)?.to_ascii_lowercase().as_str() {
                "root" => compound.root = true,
                "hover" | "active" | "focus" | "focus-visible" | "focus-within" | "visited" | "link" => compound.never = true,
                _ => return None,
            }
            // A state with arguments is one this cascade does not know.
            if chars.peek() == Some(&'(') {
                return None;
            }
        }
        c if is_ident(c) => compound.tag = Some(ident(chars)?),
        _ => return None,
    }
    Some(())
}

impl Selector {
    /// `None` for a selector this cascade does not support.
    fn parse(s: &str) -> Option<Selector> {
        // Compounds left to right; `links[i]` joins compounds i and i + 1 (true = child).
        let mut comps: Vec<Compound> = Vec::new();
        let mut links: Vec<bool> = Vec::new();
        let mut current: Option<Compound> = None;
        let mut link: Option<bool> = None;
        let mut chars = s.trim().chars().peekable();
        while let Some(&c) = chars.peek() {
            if c.is_whitespace() || c == '>' {
                chars.next();
                comps.extend(current.take());
                if comps.is_empty() || comps.len() >= MAX_COMPOUNDS {
                    return None;
                }
                link = Some(c == '>' || link == Some(true));
                continue;
            }
            let compound = match &mut current {
                Some(compound) => compound,
                None => {
                    if !comps.is_empty() {
                        links.push(link.take()?);
                    }
                    current.insert(Compound::default())
                }
            };
            simple(&mut chars, c, compound)?;
        }
        // A trailing `>` has nothing to apply to.
        if current.is_none() && link == Some(true) {
            return None;
        }
        comps.extend(current);
        if comps.is_empty() || comps.len() > MAX_COMPOUNDS {
            return None;
        }
        let mut specificity = (0u32, 0u32, 0u32);
        for c in &comps {
            specificity.0 += u32::try_from(c.ids.len()).unwrap_or(u32::MAX);
            specificity.1 += u32::try_from(c.classes.len() + c.attrs.len() + usize::from(c.root || c.never)).unwrap_or(u32::MAX);
            specificity.2 += u32::from(c.tag.is_some());
        }
        // The right one first, each with its link to the compound on its left.
        let parts = comps.into_iter().enumerate().rev().map(|(i, c)| (c, i.checked_sub(1).and_then(|k| links.get(k)).is_some_and(|l| *l))).collect();
        Some(Selector { parts, specificity })
    }

    /// Whether the selector picks the last element of `path` (the outermost first). Each compound tried is charged to `work`, by its cost.
    fn matches(&self, path: &[&El], work: &mut Budget) -> Result<bool, ReadError> {
        let mut memo = HashMap::new();
        self.go(0, path.len(), path, work, &mut memo)
    }

    /// Whether the compounds from `part` on match the element at `at - 1` of `path` and those above it.
    fn go(&self, part: usize, at: usize, path: &[&El], work: &mut Budget, memo: &mut HashMap<(usize, usize), bool>) -> Result<bool, ReadError> {
        let Some((compound, child)) = self.parts.get(part) else { return Ok(true) };
        let Some(el) = at.checked_sub(1).and_then(|i| path.get(i)) else { return Ok(false) };
        work.take(compound.cost(el))?;
        if !compound.matches(el, at == 1) {
            return Ok(false);
        }
        if part + 1 >= self.parts.len() {
            return Ok(true);
        }
        if let Some(&found) = memo.get(&(part, at)) {
            return Ok(found);
        }
        let mut found = false;
        // A child selector tries the parent only; a descendant one each ancestor.
        let lowest = if *child { at.saturating_sub(1) } else { 1 };
        let mut above = at.saturating_sub(1);
        while above >= lowest && above > 0 {
            if self.go(part + 1, above, path, work, memo)? {
                found = true;
                break;
            }
            above -= 1;
        }
        memo.insert((part, at), found);
        Ok(found)
    }
}

/// What may still be spent on work that a drawing can make repeat: matching selectors, or reading its elements again.
pub(super) struct Budget {
    pub(super) used: u64,
    max: u64,
    /// What a refusal says there was too much of.
    what: &'static str,
}

impl Budget {
    /// The budget of selector tests.
    pub(super) fn new(max: u64) -> Budget {
        Budget { used: 0, max, what: "style rule tests" }
    }

    /// The budget of the bytes read as elements are drawn.
    pub(super) fn bytes(max: u64) -> Budget {
        Budget { used: 0, max, what: "bytes of elements read over" }
    }

    pub(super) fn take(&mut self, n: u64) -> Result<(), ReadError> {
        self.used = self.used.saturating_add(n);
        if self.used > self.max {
            return Err(ReadError::TooLarge { what: self.what, limit: self.max });
        }
        Ok(())
    }
}

struct Rule {
    selector: Selector,
    declarations: Rc<Vec<Declaration>>,
}

/// The rules of every style sheet of a drawing, and what they hold that cannot be applied.
#[derive(Default)]
pub(super) struct Sheet {
    rules: Vec<Rule>,
    ids: HashMap<String, Vec<usize>>,
    classes: HashMap<String, Vec<usize>>,
    tags: HashMap<String, Vec<usize>>,
    any: Vec<usize>,
    /// A rule that says how something looks has a selector this cascade cannot apply.
    pub(super) unsupported_selector: bool,
    /// A sheet imports another.
    pub(super) imports: bool,
    /// A rule applies only sometimes (`@media`, `@supports`).
    pub(super) conditional: bool,
}

/// Whether the declarations say how something looks.
fn visual(declarations: &[Declaration]) -> bool {
    declarations.iter().any(|d| {
        let n = d.name.as_str();
        n.starts_with("fill")
            || n.starts_with("stroke")
            || n.starts_with("font")
            || n.starts_with("marker")
            || matches!(n, "opacity" | "display" | "visibility" | "color" | "clip-path" | "mask" | "filter" | "transform" | "text-anchor")
    })
}

/// `list` split at the commas outside brackets.
fn top_level_commas(list: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0usize;
    list.split(move |c| {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        c == ',' && depth == 0
    })
}

/// `css` with its comments out; one inside a quoted string stays.
fn without_comments(css: &str) -> String {
    let mut text = String::with_capacity(css.len());
    let mut chars = css.chars().peekable();
    let (mut quote, mut escaped) = (None, false);
    while let Some(c) = chars.next() {
        if let Some(q) = quote {
            text.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
        } else if c == '\'' || c == '"' {
            quote = Some(c);
            text.push(c);
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut star = false;
            for c in chars.by_ref() {
                if star && c == '/' {
                    break;
                }
                star = c == '*';
            }
        } else {
            text.push(c);
        }
    }
    text
}

/// Where the block that opens at the start of `s` ends: just past its closing bracket, or the end. A bracket in a quoted string
/// is part of the string.
fn block_end(s: &str) -> usize {
    let (mut depth, mut quote, mut escaped) = (0usize, None::<char>, false);
    for (i, c) in s.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if let Some(q) = quote {
            if c == q {
                quote = None;
            }
        } else {
            match c {
                '\'' | '"' => quote = Some(c),
                '{' => depth += 1,
                '}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return i + 1;
                    }
                }
                _ => {}
            }
        }
    }
    s.len()
}

impl Sheet {
    /// Reads the rules of one style sheet's text.
    pub(super) fn add(&mut self, css: &str) -> Result<(), ReadError> {
        let text = without_comments(css);
        let mut rest = text.as_str();
        loop {
            rest = rest.trim_start();
            if rest.is_empty() {
                return Ok(());
            }
            if rest.starts_with('@') {
                rest = self.at_rule(rest);
                continue;
            }
            let Some(open) = rest.find('{') else { return Ok(()) };
            let head = rest.get(..open).unwrap_or_default().trim();
            let end = rest.get(open..).map_or(rest.len(), |r| open + block_end(r));
            let close = if rest.get(end.saturating_sub(1)..end) == Some("}") { end - 1 } else { end };
            let body = rest.get(open + 1..close).unwrap_or_default();
            let declarations = Rc::new(declarations(body)?);
            for selector in top_level_commas(head) {
                self.rule(selector, &declarations)?;
            }
            rest = rest.get(end..).unwrap_or_default();
        }
    }

    /// Passes over one at-rule, noting what it says, and gives what is left.
    fn at_rule<'a>(&mut self, rest: &'a str) -> &'a str {
        let name: String = rest.chars().skip(1).take_while(|c| is_ident(*c)).collect::<String>().to_ascii_lowercase();
        match name.as_str() {
            "import" => self.imports = true,
            "media" | "supports" => self.conditional = true,
            _ => {}
        }
        // The first of the two ends the rule: searching for each apart would read the rest of the sheet for every at-rule.
        let Some(end) = rest.find([';', '{']) else { return "" };
        let tail = rest.get(end..).unwrap_or_default();
        let past = if tail.starts_with('{') { block_end(tail) } else { 1 };
        tail.get(past..).unwrap_or_default()
    }

    fn rule(&mut self, selector: &str, declarations: &Rc<Vec<Declaration>>) -> Result<(), ReadError> {
        let Some(selector) = Selector::parse(selector) else {
            self.unsupported_selector |= visual(declarations);
            return Ok(());
        };
        if self.rules.len() >= MAX_RULES {
            return Err(ReadError::TooLarge { what: "style rules", limit: MAX_RULES as u64 });
        }
        let at = self.rules.len();
        let list = match selector.parts.first() {
            Some((c, _)) => match (c.ids.first(), c.classes.first(), &c.tag) {
                (Some(id), _, _) => self.ids.entry(id.clone()).or_default(),
                (None, Some(class), _) => self.classes.entry(class.clone()).or_default(),
                (None, None, Some(tag)) => self.tags.entry(tag.clone()).or_default(),
                (None, None, None) => &mut self.any,
            },
            None => &mut self.any,
        };
        list.push(at);
        self.rules.push(Rule { selector, declarations: Rc::clone(declarations) });
        Ok(())
    }

    /// The positions of the rules that may pick `el`, each once, in sheet order.
    fn candidates(&self, el: &El) -> Vec<usize> {
        let mut out = self.any.clone();
        let mut add = |list: Option<&Vec<usize>>| out.extend(list.into_iter().flatten());
        add(el.attr("id").and_then(|id| self.ids.get(id)));
        let mut seen = HashSet::new();
        for class in el.attr("class").into_iter().flat_map(str::split_ascii_whitespace).filter(|c| seen.insert(*c)) {
            add(self.classes.get(class));
        }
        add(self.tags.get(el.local()));
        out.sort_unstable();
        out
    }

    /// The value each property has on the last element of `path` after the cascade of the sheets' rules and its `style` attribute.
    pub(super) fn declared<'s>(&'s self, path: &[&El], inline: &'s [Declaration], work: &mut Budget) -> Result<HashMap<&'s str, &'s str>, ReadError> {
        // (important, inline, specificity, order): the highest wins.
        type Key = (bool, bool, (u32, u32, u32), usize);
        let mut best: HashMap<&'s str, (Key, &'s str)> = HashMap::new();
        let mut order = 0usize;
        let mut put = |name: &'s str, value: &'s str, key: Key| {
            if best.get(name).is_none_or(|(k, _)| key >= *k) {
                best.insert(name, (key, value));
            }
        };
        if let Some(el) = path.last() {
            for i in self.candidates(el) {
                let Some(rule) = self.rules.get(i) else { continue };
                if !rule.selector.matches(path, work)? {
                    continue;
                }
                work.take(rule.declarations.len() as u64)?;
                for d in rule.declarations.iter() {
                    order += 1;
                    put(&d.name, &d.value, (d.important, false, rule.selector.specificity, order));
                }
            }
        }
        for d in inline {
            order += 1;
            put(&d.name, &d.value, (d.important, true, (0, 0, 0), order));
        }
        Ok(best.into_iter().map(|(name, (_, value))| (name, value)).collect())
    }
}

/// The text of a `style` element, when it holds CSS.
pub(super) fn sheet_text(el: &El) -> Option<String> {
    if el.attr("type").is_some_and(|t| !t.trim().is_empty() && !t.trim().eq_ignore_ascii_case("text/css")) {
        return None;
    }
    Some(
        el.children
            .iter()
            .filter_map(|n| match n {
                Node::Text(t) | Node::CData(t) => Some(t.as_str()),
                _ => None,
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests;
