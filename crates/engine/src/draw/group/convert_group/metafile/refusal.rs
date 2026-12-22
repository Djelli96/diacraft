    /// What there is to say of this picture.
    Words(String),
    /// The call is past a budget.
    Budget(Problem),
}

impl From<Problem> for Refusal {
    fn from(problem: Problem) -> Refusal {
        Refusal::Budget(problem)
    }
}
