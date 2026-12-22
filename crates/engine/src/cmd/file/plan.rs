    /// A template: exactly the stencils its list names, and the stencils a new session has when it has none.
    Template(Option<template::StencilNames>),
    /// A drawing: its list, or with none the stencils a new session has and the ones its masters came from.
    Drawing(template::DrawingStencils),
    /// A stencil, or anything that names none: the stencils a new session has.
    Defaults,
}

impl Plan {
    /// What a file of this kind opens: a template its list, a drawing its list or its masters', and a stencil file the defaults.
        match kind {
            StencilList::Template => Plan::Template(template::stencil_names(doc)),
            StencilList::Drawing => Plan::Drawing(template::stencils_of_drawing(doc)),
            StencilList::Stencil => Plan::Defaults,
        }
    }

    /// Opens them → what the list told. `reading` is given back first, as [`open_template_stencils`] does.
        drop(reading);
        match self {
            Plan::Template(names) => open_template_stencils(s, names, None),
            Plan::Drawing(found) => {
                Told {
                    not_opened,
                    ignored: found.ignored,
                    cut: found.cut,
                    report: found.listed || found.ignored > 0 || found.ids != crate::stencil::default_open_ids(),
                    what: "file",
                }
            }
            Plan::Defaults => {
                s.stencils_mut().reset_builtins();
                Told { what: "file", ..Told::default() }
            }
        }
    }
}

