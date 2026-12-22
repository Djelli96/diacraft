/// Which of the two effects a control is for.
#[derive(Clone, Copy, PartialEq, Eq)]
    Bevel,
    Rotation,
}

impl Of {
    /// The window's command for the shapes selected.
        match self {
            Of::Bevel => "format.bevel",
            Of::Rotation => "format.rotation3d",
        }
    }

    /// The engine's command, for a value typed for the shapes a field showed.
        match self {
            Of::Bevel => "shape.bevel",
            Of::Rotation => "shape.rotation_3d",
        }
    }

        match self {
            Of::Bevel => "pane.format.bevel.reset",
            Of::Rotation => "pane.format.rotation.reset",
        }
    }
}

