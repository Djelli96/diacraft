    /// How many searches of the whole catalogue [`FontDb::covering`] has made: an answer it remembered is not one.
    pub fn cover_searches(&self) -> usize {
        self.searches.load(Ordering::Relaxed)
    }

    /// Bytes of `cmap` tables read so far to find fallback faces. At most 512 MiB.
    pub fn indexed_bytes(&self) -> u64 {
        self.budgets.indexed()
    }
impl GenericClass {
    /// The class a PANOSE number gives, from its first four digits: family kind, serif style, weight and proportion. A number
    /// that isn't Latin text gives `None`. Serif styles 2 to 10 are serifed and 11 to 15 are not; proportion 9 is monospaced.
    /// (OpenType `OS/2` table, PANOSE classification, read 2026-10-31; a `FaceName`'s `Panose` holds the ten digits.)
    pub fn from_panose(panose: &[u8; 10]) -> Option<GenericClass> {
        let [kind, serif, _weight, proportion, ..] = *panose;
        if kind != 2 {
            return None;
        }
        Some(match (proportion, serif) {
            (9, _) => GenericClass::Mono,
            (_, 2..=10) => GenericClass::Serif,
            _ => GenericClass::Sans,
        })
    }
}

    pub fn point_pictures(mut self, chars: &str, advance: u16) -> SynthFont {
        for ch in chars.chars() {
            self.glyphs.retain(|g| g.ch != ch);
            self.glyphs.push(GlyphSpec { ch, advance, outline: false, picture: true });
            self.point_outlines.retain(|c| *c != ch);
            self.point_outlines.push(ch);
        }
        self
    }

    /// Add a glyph for each character of `chars` that has both an outline and a picture in the `sbix` table.
    pub fn outlined_pictures(mut self, chars: &str, advance: u16) -> SynthFont {
        for ch in chars.chars() {
            self.glyphs.retain(|g| g.ch != ch);
            self.point_outlines.retain(|c| *c != ch);
            self.glyphs.push(GlyphSpec { ch, advance, outline: true, picture: true });
        }
        self
    }
pub fn script_ranges() -> &'static [(u32, u32, ScriptTag)] {
    RANGES
}
