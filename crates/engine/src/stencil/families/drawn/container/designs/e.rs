
/// How a length's formula is bracketed when it is a part of another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// A number, a name or a call: no brackets anywhere.
    Atom,
    /// A product: brackets under a division, none under a sum.
    Product,
    /// A sum: brackets under a product and after a minus.
    Sum,
}

/// A length: the formula that gives it and its value for the box the design is drawn in. A length that is 0 whatever the box is has no formula.
#[derive(Clone, Debug)]
pub(crate) struct E {
    /// The name of a side of the box and the share of it that the length is, when it is nothing else (a 0 names none): an `.odg` writes such a length, or one a function gives, as an outline other
    /// programs read, and a sum of a side's own shares as a rectangle, so a cell holds the one share.
        E { text: "0".to_owned(), value: 0.0, bracket: Bracket::Atom, share: Some((String::new(), 0.0)) }
    }

        E { text: number_text(value), value, bracket: Bracket::Atom, share: None }
    }

        E { text: name.to_owned(), value, bracket: Bracket::Atom, share: Some((name.to_owned(), 1.0)) }
    }

    /// The share of one side that `self` and `sign` times `other` come to, when both are shares of the same side (or 0).
    fn shared(&self, other: &E, sign: f64) -> Option<(String, f64)> {
        let ((a, p), (b, q)) = (self.share.as_ref()?, other.share.as_ref()?);
        (a == b || a.is_empty() || b.is_empty()).then(|| (if a.is_empty() { b.clone() } else { a.clone() }, p + sign * q))
    }

    fn is_zero(&self) -> bool {
        self.text == "0"
    }

    /// The formula as a part of a product or after a minus.
    fn bracketed(&self) -> String {
        match self.bracket {
            Bracket::Sum => format!("({})", self.text),
            Bracket::Atom | Bracket::Product => self.text.clone(),
        }
    }

        let by = number_text(k);
        if by == "0" || self.is_zero() {
            E::zero()
        } else if by == "1" {
            self.clone()
        } else {
            let share = self.share.as_ref().map(|(side, share)| (side.clone(), share * k));
            E { text: format!("{}*{by}", self.bracketed()), value: self.value * k, bracket: Bracket::Product, share }
        }
    }

        if self.is_zero() {
            other.clone()
        } else if other.is_zero() {
            self.clone()
        } else {
            E {
                text: format!("{}+{}", self.text, other.text),
                value: self.value + other.value,
                bracket: Bracket::Sum,
                share: self.shared(other, 1.0),
            }
        }
    }

        if other.is_zero() {
            self.clone()
        } else {
            E {
                text: format!("{}-{}", self.text, other.bracketed()),
                value: self.value - other.value,
                bracket: Bracket::Sum,
                share: self.shared(other, -1.0),
            }
        }
    }

        E { text: format!("{}*{}", self.bracketed(), other.bracketed()), value: self.value * other.value, bracket: Bracket::Product, share: None }
    }

    fn call(name: &str, args: &[&E], value: f64) -> E {
        let list: Vec<&str> = args.iter().map(|a| a.text.as_str()).collect();
        E { text: format!("{name}({})", list.join(",")), value, bracket: Bracket::Atom, share: None }
    }

        E::call("SQRT", &[self], self.value.max(0.0).sqrt())
    }

    /// The length as a cell: the number 0, a share of one side as `side*k`, or else its formula, with the value.
        if self.is_zero() {
            return length(0.0);
        }
        let Some((side, share)) = &self.share else { return length_formula(&self.text, self.value) };
        match number_text(*share).as_str() {
            "0" => length(0.0),
            "1" => length_formula(side, self.value),
            by => length_formula(&format!("{side}*{by}"), self.value),
        }
    }

    /// The length as a cell that only the group's own formulas may write.
        length_formula(&format!("GUARD({})", self.text), self.value)
    }
}
