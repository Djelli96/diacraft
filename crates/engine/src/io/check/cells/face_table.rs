pub(crate) struct FaceTable<'d> {
    doc: &'d Document,
    /// The place of the first face of each `ID`.
    by_id: std::collections::HashMap<&'d str, usize>,
}

impl<'d> FaceTable<'d> {
    pub(crate) fn of(doc: &'d Document) -> FaceTable<'d> {
        let mut by_id = std::collections::HashMap::with_capacity(doc.fonts.len());
        for (at, face) in doc.fonts.iter().enumerate() {
            if let Some(id) = face.raw.get("ID") {
                by_id.entry(id).or_insert(at);
            }
        }
        FaceTable { doc, by_id }
    }

    /// The name in lower case of the face `text` names, or `None`.
    pub(crate) fn face_of(&self, text: &str) -> Option<String> {
        let n = face_number(text)?;
