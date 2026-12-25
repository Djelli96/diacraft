//! The note of the relationships of a VSDX package, carried in DiaCraft's data, that the shapes of a drawing name as its `.odg` is read: by it a save tells an
//! object that a person deleted from one that another program left in the file.

use diacraft_doc::Document;
use diacraft_doc::package::NamedLeads;

use crate::error::OdgError;
use crate::read::Reader;

/// Makes the note of `doc`, which is read whole, charged before it is made. A drawing that carries no such relationship costs nothing.
pub(in crate::read) fn note(r: &mut Reader<'_>, doc: &mut Document) -> Result<(), OdgError> {
    let most = NamedLeads::most_bytes(doc);
    if most > 0 {
        r.take_model_bytes(usize::try_from(most).unwrap_or(usize::MAX))?;
        doc.named_leads = NamedLeads::of(doc);
    }
    Ok(())
}
