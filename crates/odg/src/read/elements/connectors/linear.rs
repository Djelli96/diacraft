
/// A length on a shape of `w` by `h` (inches) as a sum `Width*a+Height*b+c` (inches): what a glue point's coordinate in the model is, as a formula, so that a resize
/// keeps the point at its share of the shape as LibreOffice's do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Linear {
        self.w * w + self.h * h + self.c
    }

    /// The value at a size, and the formula: each factor rounded to twelve places (what a turn's cosine leaves past them is noise), a term of 0 left out.
        let round = |v: f64| {
            let r = (v * 1.0e12).round() / 1.0e12;
            if r.is_finite() && r != 0.0 { r } else { 0.0 }
        };
        let (a, b, c) = (round(self.w), round(self.h), round(self.c));
        let n = |v: f64| cells::number(v).text().to_owned();
        let mut text = String::new();
        for (name, k) in [("Width", a), ("Height", b)] {
            if k != 0.0 {
                if !text.is_empty() {
                    text.push('+');
                }
                text.push_str(&format!("{name}*{}", n(k)));
            }
        }
        let value = a * size.0 + b * size.1 + c;
        if text.is_empty() {
            return cells::length(c, unit);
        }
        if c != 0.0 {
            text.push_str(&format!("+{} in", n(c)));
        }
        forms.cell(&text, value, unit)
    }
}

