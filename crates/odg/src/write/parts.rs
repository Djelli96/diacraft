//! The writer is built on two parts, `content.xml` and `styles.xml`, each scanned and spliced as its own kind ([`super::scan::PartKind`]). A flat drawing holds both

use std::borrow::Cow;

use super::{WriteError, WriteWork};
mod tests {
    use super::*;
}
