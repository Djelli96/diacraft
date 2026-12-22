
/// An error from the writer or from the page, in one type for `craft-pdf`'s guard.

impl From<write::WriteError> for Failure {
    fn from(e: write::WriteError) -> Failure {
        Failure(ExportError::Encode(e.to_string()))
    }
}

impl From<ExportError> for Failure {
    fn from(e: ExportError) -> Failure {
        Failure(e)
    }
}

