/// A quantity of the geometry in the view box's units: its value, the expression for it when it is not a plain number, and the error it
/// is when it is one.
#[derive(Clone, Debug)]
        Q { v: if v.is_finite() { v } else { 0.0 }, e: None, err: None }
    }

    /// The text this quantity is written as in a larger expression.
        match &self.e {
            Some(e) => e.clone(),
            None => cells::number(self.v).text().to_owned(),
        }
    }

    fn combine(v: f64, parts: &[&Q], make: impl FnOnce() -> String) -> Q {
        let err = parts.iter().find_map(|p| p.err);
        let formula = parts.iter().any(|p| p.e.is_some());
        let e = if formula && err.is_none() {
            let text = make();
            (text.len() <= MOST_FORMULA).then_some(text)
        } else {
            None
        };
        if v.is_finite() { Q { v, e, err } } else { Q { v: 0.0, e: None, err: err.or(Some("#NUM!")) } }
    }

        Q::combine(self.v.atan2(x.v), &[self, x], || format!("ATAN2({},{})", self.text(), x.text()))
    }

    /// An angle in degrees as radians.
        Q::combine(self.v.to_radians(), &[self], || format!("({}*PI()/180)", self.text()))
    }

    }
}

impl Q {
    /// The quantity's absolute value: itself when it is not negative (its expression is kept as it is, so a half-axis that is an equation
    /// reads through it), and `ABS(...)` of it when it is.
        if self.v >= 0.0 {
            return self.clone();
        }
        Q::combine(-self.v, &[self], || format!("ABS({})", self.text()))
    }
}

