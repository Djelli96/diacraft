/// What Pages accepts in `_headers` (its documentation, "Headers"): up to 100 rules, and 2,000 characters in a line.
const MAX_RULES: usize = 100;

/// One line under a pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Op {
    Set { name: String, value: String },
    Detach(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Rule {
    pattern: Pattern,
    ops: Vec<Op>,
}

/// The rules of a `_headers` file.
#[derive(Debug, Clone, PartialEq, Eq)]
        let mut rules: Vec<Rule> = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let at = index + 1;
            if line.chars().count() > MAX_LINE {
                return Err(format!("line {at}: more than {MAX_LINE} characters, which Pages does not read"));
            }
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if !line.starts_with([' ', '\t']) {
                if rules.len() >= MAX_RULES {
                    return Err(format!("line {at}: more than {MAX_RULES} rules, which Pages does not read"));
                }
                let pattern = Pattern::compile(trimmed).map_err(|e| format!("line {at}: {e}"))?;
                rules.push(Rule { pattern, ops: Vec::new() });
                continue;
            }
            let Some(rule) = rules.last_mut() else {
                return Err(format!("line {at}: a header before any URL: `{trimmed}`"));
            };
            if let Some(name) = trimmed.strip_prefix('!') {
                let name = name.trim();
                if name.contains(':') {
                    return Err(format!("line {at}: a detach names the header only (`! Name`): `{trimmed}`"));
                }
                if !header_name(name) {
                    return Err(format!("line {at}: `{name}` is not a header name"));
                }
                rule.ops.push(Op::Detach(name.to_ascii_lowercase()));
                continue;
            }
            let (name, value) = trimmed.split_once(':').ok_or_else(|| format!("line {at}: expected a header (`Name: value`): `{trimmed}`"))?;
            let (name, value) = (name.trim(), value.trim());
            if !header_name(name) {
                return Err(format!("line {at}: `{name}` is not a header name"));
            }
            if value.is_empty() {
                return Err(format!("line {at}: the header {name} has no value"));
            }
            if let Some(referred) = rule.pattern.names.iter().find(|n| value.contains(&format!(":{n}"))) {
                return Err(format!("line {at}: the value refers to :{referred}, which this check does not substitute"));
            }
            rule.ops.push(Op::Set { name: name.to_ascii_lowercase(), value: value.to_owned() });
        }
        Ok(Headers { rules })
    }

        let mut sent = Resolved::new();
        for rule in self.rules.iter().filter(|rule| rule.pattern.matches(path)) {
            for op in &rule.ops {
                match op {
                    Op::Detach(name) => {
                        sent.remove(name);
                    }
                    Op::Set { name, value } => sent.entry(name.clone()).or_default().push(value.clone()),
                }
            }
        }
        sent
    }
}

/// A header name: the characters of an HTTP token.
fn header_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c))
}

