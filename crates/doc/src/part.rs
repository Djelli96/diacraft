use std::sync::Arc;

use diacraft_color::{ColorScheme, Rgba};

use crate::odf::{OdfPage, OdfStyle};
use crate::package::{Ext, Kept};
use crate::raw::{Passthrough, RawAttrs};
use crate::shape::ShapeList;
use crate::sheet::Sheet;
use crate::theme_data::ThemeEntries;
/// so a snapshot of a page with a million of them (100 KB deflated) costs one pointer, not 62 MB (the review of the first round).
    /// content it had no slot for. Filled by the `.odg` reader, the VSDX reader.
    /// What is the page's own stays, as for [`Master::leave_package`]: the nodes its `Shapes` and its `Connects` hold beside the shapes, its ODF and unknown `.diacraft`
        if !self.ext.is_empty() {
            let rest = &mut self.ext.make_mut().vsdx.0;
                if &**key == "PageContents" {
            rest.retain(|(key, kept)| &**key != "PageContents" || !kept.raw.is_empty());
            self.ext.tidy();
        }
    }
}
    /// The VSDX elements and unknown `.diacraft` content the master had no slot for (its ODF side is empty). Filled by the VSDX reader.
    pub ext: Ext<Kept>,
    /// The name of the master's part, beside [`Master::rel_id`]: see [`Page::part_name`].
        if !self.ext.is_empty() {
            let rest = &mut self.ext.make_mut().vsdx.0;
            rest.retain(|(key, _)| &**key != "Rel");
            for (key, kept) in rest.iter_mut() {
                if &**key == "MasterContents" {
                    let declared = RawAttrs::from_pairs(kept.raw.iter().filter(|(name, _)| name.starts_with("xmlns:")));
                    *kept = Kept { raw: declared, kept: Passthrough::new() };
                }
            }
            rest.retain(|(key, kept)| &**key != "MasterContents" || !kept.raw.is_empty());
            self.ext.tidy();
        }
    }
}
    /// had no slot for. Filled by the `.odg` reader, the VSDX reader.
    pub ext: Ext<OdfStyle>,
}
