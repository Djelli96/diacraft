//! **Why it is there.** The check of the bytes made (`self_check`) scans the tags of `content.xml` and `styles.xml`, which sees no attribute at all, and reads back the tags the save
//! wrote *named attributes* on, which skips every `xmlns` declaration; and the engine does not read a splice's file again with the reader (a save into the file a drawing came from
//! is not compared, which keeps the cost of a save down). So a tag that held `xmlns:svg1` twice went out as a file the engine would not open, and the save said it had
//! saved it. The writer now looks at every part it made, before the file is put together: **each start tag names each attribute once, by the name as written**, which is what the XML
//! reader refuses a repeat by (a declaration is an attribute of its tag). A part that fails is a refusal in words that name the part and what is repeated, and no file is made.
//!
//! **What it does not do**: it resolves no namespace. Two attributes under two prefixes bound to one namespace are one name to the reader of ODF, which `check_tag` finds for the
//! attributes the save wrote; that one is no repeat for XML.
//!
//! **What it costs**: one pass over each part the save changed, the scan of its tags, and for each tag a sort of its attribute names. The bytes are counted apart from the scans'
//! ([`WriteWork::checked_name_bytes`]) and held to [`Limits::max_write_bytes`] on their own, so the check never makes a save past the scans' cap that was within it.
use super::{WriteError, WriteWork, too_much_memory};
mod tests {
}
