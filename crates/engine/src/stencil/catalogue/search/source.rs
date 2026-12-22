    Builtin(&'static StencilSpec, bool),
    /// A bundled stencil that is not open, read from the stencil index.
    Closed(&'static Bundled),
    File(&'a OpenedStencil),
}

impl Source<'_> {
    /// Where the stencil's group stands: the open stencils first and the closed ones after, each by the stencil's name; in one group a stencil
    /// DiaCraft ships before a stencil file of the same name, and two built-in stencils of one name by the folder that tells them apart. Two stencil files of one name stay in the
    /// order they were opened in, as the sort is stable.
            Source::Closed(row) => (true, name_key(row.title), false, String::new()),
            Source::File(stencil) => (false, name_key(stencil.name()), stencil.bundled().is_none(), String::new()),
        }
    }

    /// The group the stencil's matches are listed in. A bundled stencil is listed as a stencil file is (`builtin` false), so its masters are named with the stencil's id, open or not.
            Source::Closed(row) => Group { id: row.id.to_owned(), name: row.title.to_owned(), builtin: false, open: false, masters },
            Source::File(stencil) => Group { id: stencil.id().to_owned(), name: stencil.name().to_owned(), builtin: false, open: true, masters },
        }
    }
}

