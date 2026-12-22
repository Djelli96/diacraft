
/// Most characters of text one reading looks at.
pub(crate) const KINDS_BUDGET: u64 = 1_000_000;
/// Most rows of `Character` and `Paragraph` one reading looks at.
const MAX_ROWS_READ: u64 = 4_000_000;

/// Most language tags the drawing's own list holds.
pub(crate) const MAX_DOC_LANGUAGES: usize = 64;

        self.text(shape);
        if let Some(cell) = shape.sheet.cell("TextDirection") {
            self.found.asian |= away(cell);
        }
        if let Some(cell) = shape.sheet.cell("LangID") {
            self.tag(cell.value.as_ref().map_or("", |v| v.text()));
        }
        for section in shape.sheet.sections.iter() {
            match section.name.as_str() {
                "Character" => self.rows(section, Self::character),
                "Paragraph" => self.rows(section, Self::paragraph),
                _ => {}
            }
        }
    }

    fn rows(&mut self, section: &Section, row: fn(&mut Reading, &Row)) {
        for each in section.rows.iter() {
            if self.rows_read >= MAX_ROWS_READ {
                self.found.cut = true;
                return;
            }
            self.rows_read = self.rows_read.saturating_add(1);
            row(self, each);
        }
    }

    fn character(&mut self, row: &Row) {
        if let Some(cell) = row.cells.get("AsianFont") {
            self.found.asian |= away(cell);
        }
        if let Some(cell) = row.cells.get("ComplexScriptFont") {
            self.found.complex |= away(cell);
        }
        if let Some(cell) = row.cells.get("LangID") {
            self.tag(cell.value.as_ref().map_or("", |v| v.text()));
        }
    }

    fn paragraph(&mut self, row: &Row) {
        if let Some(cell) = row.cells.get("Flags") {
            self.found.rtl |= away(cell);
        }
    }

    /// The letters of the shape's own text, by script, within the budget.
        for part in shape.text.iter().flat_map(|text| text.parts.iter()) {
            let TextPart::Chars(chars) = part else { continue };
            for c in chars.chars() {
                if self.chars >= KINDS_BUDGET {
                    self.found.cut = true;
                    return;
                }
                self.chars = self.chars.saturating_add(1);
                let Some(script) = script_of(c) else { continue };
                match slot_of_script(script) {
                    FontSlot::Asian => self.found.asian = true,
                    FontSlot::Complex => {
                        self.found.complex = true;
                        self.found.rtl |= matches!(&script, b"Arab" | b"Hebr" | b"Syrc" | b"Thaa");
                    }
                    FontSlot::Latin => {}
                }
            }
        }
    }

    /// Notes the language a value says, when it says one and the list has room.
        let Some(tag) = lang::effective(Some(value), &self.document).tag().cloned() else { return };
        if self.tags.len() < MAX_DOC_LANGUAGES {
            self.tags.insert(tag);
        } else if !self.tags.contains(&tag) {
            self.found.more_tags = true;
        }
    }
}

/// Whether a cell holds something other than its default: not empty, not 0, and not the call that hands the face to the theme.
fn away(cell: &Cell) -> bool {
    let themed = matches!(&cell.formula, FormulaSlot::Local(formula) if formula.source.to_ascii_uppercase().contains("THEMEVAL"));
    !themed && cell.value.as_ref().is_some_and(|value| !matches!(value.text().trim(), "" | "0"))
}

