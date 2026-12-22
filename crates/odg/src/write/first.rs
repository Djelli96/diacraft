//! The first save of a new drawing: a package DiaCraft made for a drawing that
//! has no file yet (a built-in template, a blank page) holds no thumbnail, and a save that is no edit copies it as it is. R25 lists
//! `Thumbnails/thumbnail.png` among the parts of a new drawing, so a save that [`WriteOptions::first_save`](super::WriteOptions::first_save) says is the
//! first, and that is passed a thumbnail, adds it, and changes **nothing else of the package**:
//!
//! * the picture is a new entry, deflated and put before `META-INF/manifest.xml` when the manifest is the last entry, else at the end;
//! * the manifest gets one row for it, `image/png`, after the last, unless it lists the thumbnail already (a row for a file the package lacks stays as it
//!   is, and is not written twice);
//! * the kind the save is asked to state is stated, in `mimetype` and in the manifest's root row, as for any unedited save ([`media`]);
//! * no part is read or scanned and no `meta.xml` is touched: the generator is the package's own, since the model is not edited.
//!
//! A package that has a thumbnail keeps it, and so does a drawing the save does not call a first one: that is the caller's to say, since only it
//! knows whether the drawing has been saved before. A flat drawing has no thumbnail to write ([`super::flat`]).
use super::archive::{self, Changes};
use super::manifest::Manifest;
use super::media::{self, Retype};
use super::meta::THUMBNAIL;
use super::{SaveNote, WriteError, WriteWork};
/// it is. The caller has checked the picture ([`super::meta::check_thumbnail`]) and that the package has no thumbnail entry.
    let mut changes = Changes::default();
mod tests {
    use super::*;
}
