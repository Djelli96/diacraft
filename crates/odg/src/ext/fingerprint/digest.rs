
impl Digest {
    /// A digest of the thing called `domain`: the name is the first field.
    pub(crate) fn new(domain: &str) -> Digest {
        let mut d = Digest(OFFSET);
        d.text(domain);
        d
    }

        self.0 ^= u64::from(b);
        self.0 = self.0.wrapping_mul(PRIME);
    }

    /// A field: its length as eight bytes, then its bytes.
    pub(crate) fn field(&mut self, bytes: &[u8]) -> &mut Digest {
        for b in u64::try_from(bytes.len()).unwrap_or(u64::MAX).to_le_bytes() {
            self.byte(b);
        }
        for b in bytes {
            self.byte(*b);
        }
        self
    }

    pub(crate) fn text(&mut self, text: &str) -> &mut Digest {
        self.field(text.as_bytes())
    }

    pub(crate) fn finish(&self) -> Fp {
        Fp(self.0)
    }
}

