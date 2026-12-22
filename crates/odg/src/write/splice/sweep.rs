
/// The deepest a moved unit inside a moved unit is followed: the container's depth cap with room to spare.
const MOST_NESTING: usize = 256;
}

impl Sweep<'_> {
    /// Copies the source from `lo` to `hi` into `out` with the edits made in it: those that start at `lo` or `hi` too, unless `inside`, which
    /// is a unit's payload (its edits are the ones of its own bytes: an insertion at its edges is another place's, and so is the unit's own taking out).
        if depth > MOST_NESTING {
            return Err(WriteError::Mismatch("moved units nest deeper than elements do"));
        }
        let mut pos = lo;
        let mut at = self.edits.partition_point(|e| e.start < lo);
        while let Some(edit) = self.edits.get(at) {
            if if inside { edit.start >= hi } else { edit.start > hi } {
                break;
            }
            if inside && edit.start == lo && (edit.end == edit.start || matches!(edit.what, What::MoveOut) && edit.end >= hi) {
                at += 1;
                continue;
            }
            if edit.start < pos {
                return Err(WriteError::Mismatch("two edits change the same bytes"));
            }
            self.copy(pos, edit.start, out, work)?;
            pos = edit.start;
            at += 1;
            match &edit.what {
                What::Text(text) => {
                    // Whatever the edit puts in is well-formed: a name or a text that is not is refused here, where every edit passes.
                    if has_bad_char(text) {
                        return Err(WriteError::Unsupported(WORDS_XML_CHAR));
                    }
                    work.charge_copy(text.len(), self.limits)?;
                    work.bytes_written = work.bytes_written.saturating_add(text.len() as u64);
                    put(out, text.as_bytes())?;
                    pos = edit.end;
                }
                What::MoveOut => {
                    pos = edit.end;
                }
                What::MoveIn(id) => {
                    let &(from, to) = self.units.get(*id).ok_or(WriteError::Mismatch("an edit names a unit that is not there"))?;
                    self.run(from, to, true, depth + 1, out, work)?;
                }
            }
            // The edits inside a unit that moved are its payload's, and are skipped here; inside any other span an edit replaced they are an
            // overlap, which the head of the loop refuses.
            if matches!(edit.what, What::MoveOut) {
                while self.edits.get(at).is_some_and(|e| e.start < pos) {
                    at += 1;
                }
            }
        }
        self.copy(pos, hi, out, work)
    }

    /// Copies `from..to` of the source, counted and charged first.
    fn copy(&self, from: usize, to: usize, out: &mut Vec<u8>, work: &mut WriteWork) -> Result<(), WriteError> {
        let Some(slice) = self.source.get(from..to) else { return Ok(()) };
        work.charge_copy(slice.len(), self.limits)?;
        put(out, slice)
    }
}

/// Appends `bytes`, an error and not an abort when the memory is not had.
fn put(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), WriteError> {
    out.try_reserve(bytes.len()).map_err(|_| WriteError::Limit { what: "memory for a part", max: bytes.len() as u64 })?;
    out.extend_from_slice(bytes);

/// Whether `text` holds a character XML 1.0 does not allow, by the rule the reader's own parser applies.
pub(crate) fn has_bad_char(text: &str) -> bool {
    diacraft_container::xml::first_bad_char(text).is_some()
}

