
/// What `meta.xml` gave: the title, the fields of [`DocProps`] it says, and the nodes kept whole.
#[derive(Default)]
pub(crate) struct Meta {
        let value: Arc<str> = Arc::from(text);
        let p = &mut self.props;
        match field {
            Field::Title => self.title = Some(value),
            Field::Description => p.description = Some(value),
            Field::Subject => p.subject = Some(value),
            Field::Keyword => p.keywords = Some(value),
            Field::InitialCreator => p.creator = Some(value),
            Field::Creator => p.last_modified_by = Some(value),
            Field::CreationDate => p.created = Some(value),
            Field::Date => p.modified = Some(value),
            Field::PrintDate => p.last_printed = Some(value),
            Field::Language => p.language = Some(value),
        }
    }
}

