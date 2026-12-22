}

impl Pen {
    /// Draws `seg` from the pen, starting a run when none is open.
        if seg.points().into_iter().flatten().any(|p| !(p.x.abs() <= MAX_COORD && p.y.abs() <= MAX_COORD)) {
            return Err("path data: a number out of range".to_owned());
        }
        if self.run.is_none() {
            builder.row()?;
            self.run = Some(Run { start: self.at, segs: Vec::new() });
        }
        builder.row()?;
        self.fresh = false;
        if let Some(run) = self.run.as_mut() {
            run.segs.push(seg);
        }
        if let Some(end) = seg.points().into_iter().flatten().last() {
            self.at = end;
        }
        Ok(())
    }

    /// Ends the run being drawn: closed when a `Z` ends it.
        match self.run.take() {
            Some(run) => builder.push(run, closed),
            None => Ok(()),
        }
    }

    /// `Z`: back to the start of the subpath, with a line there when the pen is not there.
        if self.run.is_none() {
            // A second `Z` is nothing. A subpath closed before it draws anything is a dot, which a round cap draws.
            if self.fresh {
                self.add(Seg::Line(self.at), builder)?;
                self.end(builder, true)?;
            }
            return Ok(());
        }
        if !self.at.near(self.start) {
            self.add(Seg::Line(self.start), builder)?;
        }
        self.end(builder, true)?;
        self.at = self.start;
        Ok(())
    }
}

