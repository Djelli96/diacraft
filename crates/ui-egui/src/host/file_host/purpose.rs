/// What a name card is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Purpose {
    /// Save As (and Save of a drawing with no file).
    Save,
    /// Export a page as a picture.
    Export,
    /// Save what would be printed as a PDF.
    PrintPdf,
}

impl Purpose {
            Purpose::Export => "Export",
            Purpose::PrintPdf => "Save what would be printed as a PDF",
        }
    }
}
