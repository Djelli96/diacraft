//! The equations of an enhanced geometry: each `draw:formula` is read
//! once into a program, translated term by term into the ShapeSheet text of its `User` row, and evaluated once, in dependency order.
//!
//! **Why not WordCraft's evaluator** (`storytold/wordcraft`, `crates/formats/src/odt/geometry.rs`, Apache-2.0 or MIT): it works out a
//! value by recursive descent through the equations a formula names, to a depth of 64, so a chain of 10,000 equations each naming the one
//! before is past it; it keeps no text for a cell and counts nothing. This module is written for what this reader needs: an explicit stack in
//! the parser (a formula of a million opening parentheses is a refusal, not a stack overflow), the translation of R10 made in the same pass,
//! an evaluation by Tarjan's walk of the equations on stacks of its own that looks at each equation and each dependency once (a diamond,
//! each equation naming the two before, is linear, and so is a chain with a back-edge from every entry to its first), a cycle named as
//! `#REF!` on the members of each strongly connected component of more than one equation (or one that names itself), and counters on
//! equations, steps and operations.
//!
//! **Cost.** A formula is read once, in time linear in its length, into at most one operation for each token; what the compiled formula holds
//! ([`Compiled::bytes`]) is charged by the caller before it reads the next, and the tree of the cell it goes into by its nodes
//! (`cells::Forms`). An equation is evaluated once: [`Work::equations`] counts the equations visited and
//! [`Work::ops`] the operations run, and neither depends on how many equations name one.
//!
//! **Errors.** A formula that breaks the syntax, names an equation that is not there, calls a function this module does not know, or nests
//! deeper than [`MOST_NESTING`] is `#NAME?`; a cycle is `#REF!` on each of its members; a division by zero is `#DIV/0!`; any other result
//! that is not a finite number is `#NUM!`. An error reaches every equation that reads the one that has it, as a cell reads an erroring cell.
enum Func {
    Abs,
    Sqrt,
    Sin,
    Cos,
    Tan,
    Atan,
    Min,
    Max,
    Atan2,
}

impl Func {
    fn of(name: &str) -> Option<(Func, usize)> {
    fn shown(self) -> &'static str {
    ops: Vec<Op>,
    const ZERO: Eval = Eval { value: 0.0, error: None };

    fn number(value: f64) -> Eval {
    fn failed(error: &'static str) -> Eval {
        Eval { value: 0.0, error: Some(error) }
    }
}

enum Pending {
    fn power(self) -> u8 {
    fn op(self) -> Option<Op> {
    let bytes = text.as_bytes();
    let mut out = Compiled::default();
    let mut shown = String::with_capacity(text.len() + text.len() / 4);
    let mut at = 0usize;
    // True where an operand is expected: at the start, after an operator, after `(` and after `,`.
    let mut operand = true;
    let mut stack: Vec<Pending> = Vec::new();
    let mut frames: Vec<Frame> = Vec::new();
    // The last thing written to `shown` was a `/`, so a compound identifier that follows is put in brackets.
    let mut after_slash = false;
    let flush = |stack: &mut Vec<Pending>, ops: &mut Vec<Op>, down_to: u8| {
    };
    while let Some(&b) = bytes.get(at) {
        if b.is_ascii_whitespace() {
            at += 1;
            continue;
        }
        if operand {
            match b {
                b'-' | b'+' => {
                    at += 1;
                    if b == b'-' {
                        stack.push(Pending::Neg);
                        shown.push('-');
                    }
                }
                b'(' => {
                    at += 1;
                    if frames.len() >= MOST_NESTING {
                        return broken();
                    }
                    frames.push(Frame::Bracket);
                    stack.push(Pending::Mark);
                    shown.push('(');
                    after_slash = false;
                }
                b'$' => {
                    let digits = bytes.get(at + 1..).map_or(0, |r| r.iter().take_while(|d| d.is_ascii_digit()).count());
                    let Some(n) = text.get(at + 1..at + 1 + digits).and_then(|d| d.parse::<u32>().ok()) else { return broken() };
                    at += 1 + digits;
                    out.ops.push(Op::Modifier(n));
                    out.mods.push(n);
                    shown.push_str("User.ODFMod");
                    shown.push_str(&n.to_string());
                    operand = false;
                    after_slash = false;
                }
                b'?' => {
                    let len = bytes.get(at + 1..).map_or(0, |r| r.iter().take_while(|c| is_word(**c)).count());
                    let Some(name) = text.get(at + 1..at + 1 + len).filter(|n| !n.is_empty()) else { return broken() };
                    let Some(&index) = names.get(name) else { return broken() };
                    at += 1 + len;
                    out.ops.push(Op::Equation(index));
                    out.deps.push(index);
                    shown.push_str("User.ODFEq");
                    shown.push_str(&index.to_string());
                    operand = false;
                    after_slash = false;
                }
                b'0'..=b'9' | b'.' => {
                    let end = number_end(bytes, at);
                    let Some(literal) = text.get(at..end) else { return broken() };
                    let Some(n) = literal.parse::<f64>().ok().filter(|n| n.is_finite()) else { return broken() };
                    out.ops.push(Op::Num(n));
                        shown.push_str(literal);
                    } else {
                        shown.push_str(&n.to_string());
                    }
                    at = end;
                    operand = false;
                    after_slash = false;
                }
                c if is_word_start(c) => {
                    let len = bytes.get(at..).map_or(0, |r| r.iter().take_while(|c| is_word(**c)).count());
                    let Some(word) = text.get(at..at + len) else { return broken() };
                    at += len;
                    let next = bytes.get(at..).and_then(|r| r.iter().find(|c| !c.is_ascii_whitespace())).copied();
                        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
                            at += 1;
                        }
                        at += 1;
                        if frames.len() >= MOST_NESTING {
                            return broken();
                        }
                        if word == "if" {
                            frames.push(Frame::If { seen: 0, to_else: usize::MAX, to_end: usize::MAX });
                            shown.push_str("IF((");
                        } else {
                            let Some((func, arity)) = Func::of(word) else { return broken() };
                            frames.push(Frame::Call { func, arity, seen: 0 });
                            shown.push_str(func.shown());
                            shown.push('(');
                        }
                        stack.push(Pending::Mark);
                        after_slash = false;
                        continue;
                    }
                    let Some((op, translation, compound)) = variable(word, env) else { return broken() };
                    out.ops.push(op);
                    if compound && after_slash {
                        shown.push('(');
                        shown.push_str(&translation);
                        shown.push(')');
                    } else {
                        shown.push_str(&translation);
                    }
                    operand = false;
                    after_slash = false;
                }
                _ => return broken(),
            }
            continue;
        }
        // After an operand: an operator, a comma, or a closing bracket.
        match b {
            b'+' | b'-' | b'*' | b'/' => {
                at += 1;
                flush(&mut stack, &mut out.ops, incoming.power());
                stack.push(incoming);
                shown.push(b as char);
                after_slash = b == b'/';
                operand = true;
            }
            b',' => {
                at += 1;
                flush(&mut stack, &mut out.ops, 1);
                match frames.last_mut() {
                    Some(Frame::Call { arity, seen, .. }) => {
                        *seen += 1;
                        if *seen >= *arity {
                            return broken();
                                *to_else = out.ops.len();
                                out.ops.push(Op::ElseWhenNotPositive(0));
                                shown.push_str(")>0");
                            }
                            2 => {
                                *to_end = out.ops.len();
                                out.ops.push(Op::Jump(0));
                                // The else-branch starts here.
                                let here = u32::try_from(out.ops.len()).unwrap_or(u32::MAX);
                                if let Some(op) = out.ops.get_mut(*to_else) {
                                    *op = Op::ElseWhenNotPositive(here);
                                }
                            }
                            _ => return broken(),
                        }
                    }
                    _ => return broken(),
                }
                shown.push(',');
                after_slash = false;
                operand = true;
            }
            b')' => {
                at += 1;
                flush(&mut stack, &mut out.ops, 1);
                // The mark of the frame being closed.
                if stack.pop() != Some(Pending::Mark) {
                    return broken();
                }
                match frames.pop() {
                            return broken();
                        }
                        out.ops.push(Op::Call(func));
                    }
                    Some(Frame::If { seen, to_end, .. }) => {
                        if seen != 2 {
                            return broken();
                        }
                        let here = u32::try_from(out.ops.len()).unwrap_or(u32::MAX);
                        if let Some(op) = out.ops.get_mut(to_end) {
                            *op = Op::Jump(here);
                        }
                    }
                    None => return broken(),
                }
                shown.push(')');
                after_slash = false;
            }
            _ => return broken(),
        }
    }
    if operand || !frames.is_empty() {
        return broken();
    }
    flush(&mut stack, &mut out.ops, 1);
    if !stack.is_empty() {
    if nesting(&shown) > MOST_NESTING {
        return broken();
    }
    out.plain = text.trim().parse::<f64>().ok().filter(|n| n.is_finite());
    out.text = shown;
    out
    let n = |v: f64| super::cells::number(v).text().to_owned();
        let mut stack: Vec<f64> = Vec::with_capacity(8);
        let mut at = 0usize;
        // `if` skips the branch not taken, so an operation of it is not run; a jump only goes forward, so every operation runs at most once.
        while let Some(op) = self.ops.get(at).copied() {
            work.ops = work.ops.saturating_add(1);
            at += 1;
            let value = match op {
                Op::Num(n) => n,
                Op::Modifier(n) => env.mods.get(n as usize).copied().unwrap_or(0.0),
                Op::Equation(i) => match values.get(i as usize) {
                    Some(Eval { error: Some(error), .. }) => return Eval::failed(error),
                    Some(Eval { value, .. }) => *value,
                    None => return Eval::failed("#REF!"),
                },
                Op::Var(var) => match var {
                },
                Op::Neg => {
                    let Some(a) = stack.pop() else { return Eval::failed("#NAME?") };
                    -a
                }
                Op::Add | Op::Sub | Op::Mul | Op::Div => {
                    let (Some(b), Some(a)) = (stack.pop(), stack.pop()) else { return Eval::failed("#NAME?") };
                    match op {
                        Op::Add => a + b,
                        Op::Sub => a - b,
                        Op::Mul => a * b,
                        _ => {
                            if b == 0.0 {
                                return Eval::failed("#DIV/0!");
                            }
                            a / b
                        }
                    }
                }
                Op::Call(func) => match func {
                    Func::Abs | Func::Sqrt | Func::Sin | Func::Cos | Func::Tan | Func::Atan => {
                        let Some(a) = stack.pop() else { return Eval::failed("#NAME?") };
                        match func {
                            Func::Abs => a.abs(),
                            Func::Sqrt => {
                                if a < 0.0 {
                                    return Eval::failed("#NUM!");
                                }
                                a.sqrt()
                            }
                            Func::Sin => a.sin(),
                            Func::Cos => a.cos(),
                            Func::Tan => a.tan(),
                            _ => a.atan(),
                        }
                    }
                    Func::Min | Func::Max | Func::Atan2 => {
                        let (Some(b), Some(a)) = (stack.pop(), stack.pop()) else { return Eval::failed("#NAME?") };
                        match func {
                            Func::Min => a.min(b),
                            Func::Max => a.max(b),
                            _ => a.atan2(b),
                        }
                    }
                },
                Op::ElseWhenNotPositive(to) => {
                    let Some(test) = stack.pop() else { return Eval::failed("#NAME?") };
                    if test <= 0.0 {
                        at = to as usize;
                    }
                    continue;
                }
                Op::Jump(to) => {
                    at = to as usize;
            stack.push(value);
        }
        match (stack.pop(), stack.is_empty()) {
mod tests {
    use super::*;

    fn env() -> Env<'static> {
    fn read(source: &str, named: &[(&str, &str)]) -> (String, Eval) {
        let env = env();
        let samples = [
            ("1", 0),
            ("(1)", 1),
            ("((1))", 2),
            ("SIN(1)", 1),
            ("PI()", 1),
            ("IF((1)>0,2,3)", 2),
            ("IF((IF((1)>0,2,3))>0,4,5)", 4),
            ("IF(1>0,IF(1>0,IF(1>0,1,2),3),4)", 3),
            ("-1", 1),
            ("--1", 2),
            ("1+-1", 1),
            ("1--1", 1),
            ("-1+-1", 1),
            ("-1--1", 1),
            ("-1*-1+-1", 1),
            ("1-1", 0),
            ("( -1)", 2),
            ("1 - -1", 1),
            ("SIN( -PI())", 3),
            ("-(-1)", 3),
            ("-SIN(-PI())", 4),
            ("-(1)+2", 2),
            ("2*(1+(2))-3", 2),
            ("1000/(Width/(1 in)*2540)", 2),
            ("MIN(1,MAX(2,-3))", 3),
        ];
        for (text, want) in samples {
    /// equations and the dependencies they name, and every equation of the one big cycle is `#REF!` (the review of this commit: marking the
    /// stack from the target of each back-edge down was quadratic).
        let started = std::time::Instant::now();
        assert!(started.elapsed() < std::time::Duration::from_secs(5), "{:?}", started.elapsed());
    #[test]
    #[test]
}
