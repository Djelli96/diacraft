/// How the page paints the shape whose geometry is read (`diacraft_render`'s `Looks` and `Frame::enter`): what its `LinePattern`, `FillPattern` and `DisplayMode` say, the same cells read the
/// same way.
#[derive(Clone, Copy)]
}

impl Look {
    /// What the page puts on the paths of a section that may be filled (`fill`) and stroked (`stroke`).
        Ink { line: self.shown && stroke && self.line, colour: self.shown && fill && self.colour }
    }
}

