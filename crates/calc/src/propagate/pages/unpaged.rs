/// Which of the sheets no page holds a formula names: the document's (`TheDoc!`), a style's (`Styles!Name!`) and a master's (`Masters[Name]!`). A change to a cell of one of those is read by the
/// sheets that name it, on every page, so the listing says which sheets do, as it says which name a page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Unpaged {
        Unpaged { doc: self.doc || other.doc, styles: self.styles || other.styles, masters: self.masters || other.masters }
    }

        Unpaged { doc: self.doc && other.doc, styles: self.styles && other.styles, masters: self.masters && other.masters }
    }
}
