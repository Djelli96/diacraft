impl RunProps {
    /// Marks in `mixed` the properties in which `other` differs from this run. The face is compared in any case (matches faces so), the size to
    /// a millionth of a point (what the reply shows), and the style bit by bit, so that two numbers that differ in another bit agree about this one.
        mixed.font |= match (&self.font, &other.font) {
            (None, None) => false,
            (Some(a), Some(b)) => !a.eq_ignore_ascii_case(b),
            _ => true,
        };
        mixed.size |= (self.size * 1.0e6).round() != (other.size * 1.0e6).round();
        let differing = self.style ^ other.style;
        mixed.bold |= differing & 1 != 0;
        mixed.italic |= differing & 2 != 0;
        mixed.underline |= differing & 4 != 0;
        mixed.strike |= self.strike != other.strike;
        mixed.color |= self.color != other.color;
        mixed.case |= self.case != other.case;
    }
}

