//! The things a document holds besides its own sheet: pages, masters, styles and themes.


/// A style sheet: cells and sections like any sheet, and three links to the styles it is based on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Style {
    /// `ID`, unique in the list. Style 0, `No Style`, is the root every style reaches.
    pub id: u32,
    pub name: Option<Arc<str>>,
    pub name_u: Option<Arc<str>>,
    /// The style's cells, sections and its three links to other styles.
    pub sheet: Arc<Sheet>,
    /// `IsCustomName`, `IsCustomNameU`, and any other attribute.
    pub raw: RawAttrs,
    pub passthrough: Passthrough,
    /// The style's ODF data (name, display name, parent, family, unmapped properties, units) and the VSDX elements and unknown `.diacraft` content it
        rest.retain(|(key, _)| &**key != "Rel");
        for (key, kept) in rest.iter_mut() {
                let declared = RawAttrs::from_pairs(kept.raw.iter().filter(|(name, _)| name.starts_with("xmlns:")));
                *kept = Kept { raw: declared, kept: Passthrough::new() };
            }
        }
