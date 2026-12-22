#[derive(Clone, Debug, PartialEq)]
pub enum Last {
    Done(Value),
    Refused(String),
}

impl Last {
        match self {
            Last::Done(answer) => json!({"ok": true, "answer": answer, "error": Value::Null}),
            Last::Refused(words) => json!({"ok": false, "answer": Value::Null, "error": words}),
        }
    }
}

