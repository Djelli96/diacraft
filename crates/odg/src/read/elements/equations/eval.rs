/// The value of an expression: a number, or the error it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Eval {
    pub value: f64,
    pub error: Option<&'static str>,
}

impl Eval {
        if value.is_finite() { Eval { value, error: None } } else { Eval { value: 0.0, error: Some("#NUM!") } }
    }

