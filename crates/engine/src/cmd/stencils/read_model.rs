    Whole(Box<diacraft_doc::Document>),
    Lazy(Box<LazyPackage>, Box<stencil::Listing>),
}

impl ReadModel {
        match self {
            ReadModel::Whole(doc) => OpenedStencil::new(id, name, canonical, size, cost, *doc),
            ReadModel::Lazy(file, listing) => OpenedStencil::lazy(id, name, canonical, size, cost, *file, *listing),
        }
    }
}

