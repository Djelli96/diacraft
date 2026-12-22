
/// The fields of `meta.xml` both formats say, in the order of [`Meta::set`]'s slots.
#[derive(Clone, Copy, PartialEq, Eq)]
    Title,
    Description,
    Subject,
    Keyword,
    InitialCreator,
    Creator,
    CreationDate,
    Date,
    PrintDate,
    Language,
}

impl Field {
        Some(match (ns, local) {
            (Ns::Dc, "title") => Field::Title,
            (Ns::Dc, "description") => Field::Description,
            (Ns::Dc, "subject") => Field::Subject,
            (Ns::Meta, "keyword") => Field::Keyword,
            (Ns::Meta, "initial-creator") => Field::InitialCreator,
            (Ns::Dc, "creator") => Field::Creator,
            (Ns::Meta, "creation-date") => Field::CreationDate,
            (Ns::Dc, "date") => Field::Date,
            (Ns::Meta, "print-date") => Field::PrintDate,
            (Ns::Dc, "language") => Field::Language,
            _ => return None,
        })
    }

