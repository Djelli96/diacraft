
/// One of the six variants: a kind, with or without macros allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Variant {
    pub kind: Kind,
    pub macro_enabled: bool,
}

/// What a package is, by its document part's content type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Drawing,
    Stencil,
    Template,
}
impl Variant {
    /// The variant a document part's content type names, or `None` for any other.
    pub fn from_content_type(content_type: &str) -> Option<Variant> {
    }

    /// The content type of the document part of this variant: the inverse of [`Variant::from_content_type`].
    pub fn content_type(self) -> &'static str {
    }

    /// The file extension of the variant, without its dot: `vsdx`, `vsdm`, `vssx`, `vssm`, `vstx`, `vstm`.
    pub fn extension(self) -> &'static str {
    }

    /// The variant an extension names (any ASCII case, no dot), or `None`.
    pub fn from_extension(extension: &str) -> Option<Variant> {
        let kind_and_macro = match extension.to_ascii_lowercase().as_str() {
            "vsdx" => (Kind::Drawing, false),
            "vsdm" => (Kind::Drawing, true),
            "vssx" => (Kind::Stencil, false),
            "vssm" => (Kind::Stencil, true),
            "vstx" => (Kind::Template, false),
            "vstm" => (Kind::Template, true),
            _ => return None,
        };
        Some(Variant { kind: kind_and_macro.0, macro_enabled: kind_and_macro.1 })
    }

    /// The words for a variant in a sentence: `drawing`, `drawing that allows macros`.
    pub fn kind_word_macros(self) -> String {
        if self.macro_enabled { format!("{} that allows macros", self.kind_word()) } else { self.kind_word().to_owned() }
    }

    /// The words for a kind: `drawing`, `stencil`, `template`.
    pub fn kind_word(self) -> &'static str {
        match self.kind {
            Kind::Drawing => "drawing",
            Kind::Stencil => "stencil",
            Kind::Template => "template",
        }
    }
}

