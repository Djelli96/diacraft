
/// A pair of the second page: the column's identity and what it is compared with.
#[derive(Clone, Debug, PartialEq, Eq)]
        match &self.target {
            Target::Text => json!({"column": self.column, "to": "text"}),
            Target::Name => json!({"column": self.column, "to": "name"}),
            Target::Field(label) => json!({"column": self.column, "to": "field", "label": label}),
        }
    }
}

