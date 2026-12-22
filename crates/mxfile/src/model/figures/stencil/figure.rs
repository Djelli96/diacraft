/// A figure of the stencil language.
#[derive(Debug, Clone, PartialEq)]
    Path(Vec<Command>),
    Rect { x: f64, y: f64, w: f64, h: f64 },
    Round { x: f64, y: f64, w: f64, h: f64, share: f64 },
    Ellipse { x: f64, y: f64, w: f64, h: f64 },
}

impl Figure {
    /// The most rows the figure can make.
        match self {
            Figure::Path(commands) => commands.iter().fold(0usize, |n, c| {
                n.saturating_add(match c {
                    Command::Arc { .. } => ARC_ROWS as usize,
                    Command::Move(_) | Command::Line(_) | Command::Quad(..) | Command::Curve(..) | Command::Close => 1,
                })
            }),
            Figure::Rect { .. } => 5,
            Figure::Round { .. } => 9,
            Figure::Ellipse { .. } => 1,
        }
    }

    /// The rows the figure surely makes: no more than [`Figure::rows`], for the check of the model's budget before they are made.
        let Figure::Path(commands) = self else { return self.rows() };
        // The pen and the start of the subpath, as `path_rows` keeps them: before the first `move` nothing is drawn.
        let mut pen: Option<(P, P)> = None;
        commands.iter().fold(0usize, |n, command| {
            if let Command::Move(p) = *command {
                pen = Some((p, p));
                return n.saturating_add(1);
            }
            let Some((at, start)) = pen else { return n };
            let (to, rows) = match *command {
                Command::Move(p) | Command::Line(p) | Command::Quad(_, p) | Command::Curve(_, _, p) => (p, 1),
                // An arc to where the pen is draws nothing; any other is one row at least.
                Command::Arc { to, .. } => (to, usize::from(to != at)),
                Command::Close => (start, 1),
            };
            pen = Some((to, start));
            n.saturating_add(rows)
        })
    }

    /// The commands the figure holds, for what is kept of a page.
        match self {
            Figure::Path(commands) => commands.len().saturating_add(1),
            _ => 1,
        }
    }
}

