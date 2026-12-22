        Env { vb: self.vb, stretch: self.stretch, log: self.log, has_fill: self.has_fill, has_stroke: self.has_stroke, mods: &self.mods }
    }

    /// The values of the equations `compiled`, each worked out once (`equations::evaluate_all`).
        let env = Env { vb: self.vb, stretch: self.stretch, log: self.log, has_fill: self.has_fill, has_stroke: self.has_stroke, mods: &self.mods };
        self.values = equations::evaluate_all(compiled, &env, &mut self.work);
    }

    /// A parameter of a path: a number, or an expression, and `None` for one that breaks the syntax (the path is drawn as its
    /// frame). The expression is compiled once.
        if let Some(v) = plain_number(token) {
            return Some(Q::num(v));
        }
        let compiled = self.compile(token);
        if compiled.error.is_some() { None } else { Some(self.quantity(compiled)) }
    }

    /// A parameter of a path, a handle or a glue point: a number, or an expression; one that breaks the syntax is the error `#NAME?`.
        if let Some(v) = plain_number(token) {
            return Q::num(v);
        }
        let compiled = self.compile(token);
        self.quantity(compiled)
    }

    /// An expression compiled: counted, and owed to the items by its length ([`Ctx::charge`]).
        self.work.compiled = self.work.compiled.saturating_add(token.len() as u64);
        self.unpaid = self.unpaid.saturating_add(token.len());
        equations::compile(token, &self.by_name, &self.env())
    }

    /// Charges the items the expressions compiled since the last call stand for (one for each 64 bytes of their text), before the next is
    /// read: the work of reading a parameter is made whether or not the geometry it belongs to makes a row (an arc of no sweep makes none).
        r.take_model_bytes(std::mem::take(&mut self.unpaid))
    }

    /// The quantity an expression compiled is, with its value worked out against the equations.
    fn quantity(&mut self, compiled: Compiled) -> Q {
        if let Some(n) = compiled.plain {
            return Q::num(n);
        }
        for n in &compiled.mods {
            self.named_mods.insert(*n);
        }
        let value = {
            let env =
                Env { vb: self.vb, stretch: self.stretch, log: self.log, has_fill: self.has_fill, has_stroke: self.has_stroke, mods: &self.mods };
            equations::evaluate_one(&compiled, &env, &self.values, &mut self.work)
        };
        // An expression past the limit is let go of, as the arithmetic on quantities does it: the value stands, and no cell holds the text
        let keep = compiled.error.is_none() && compiled.text.len() <= MOST_FORMULA;
        Q { v: value.value, e: keep.then_some(compiled.text), err: value.error }
    }
}

