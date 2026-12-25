//! The note of the relationships that the shapes of a drawing name as it is read.

use diacraft_doc::Document;
use diacraft_doc::package::NamedLeads;
use diacraft_sheetxml::price;

use crate::error::VsdxError;
use crate::read::reader::Reader;

impl Reader<'_> {
    /// Makes the note of `doc`, which is read whole, charged before it is made. The tables of the walk are let go of when it ends, and are no larger than the note.
    pub(in crate::read) fn note_leads(&mut self, doc: &mut Document) -> Result<(), VsdxError> {
        let most = NamedLeads::most_bytes(doc);
        if most == 0 {
            return Ok(());
        }
        self.take_bytes(most.saturating_mul(2))?;
        doc.named_leads = NamedLeads::of(doc);
        self.give_bytes(price::with_margin(most));
        Ok(())
    }
}
