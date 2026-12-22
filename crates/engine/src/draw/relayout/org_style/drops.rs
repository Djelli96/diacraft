/// **The sizes a position's runs drop with**: its master's own. A row the master holds drops with that row's `Size`; a row it does not (a run
/// split off after a family) with the size of the master's row for the same line, the name's or the title's (the master's text read as a position's is), else the master's
/// row 0. **A shape with no master `Character` size at all** (a position read from a file that keeps no masters, such as an `.odg`) takes [`DROPPED_SIZE`] for both lines, the
/// size the masters drop them at.
#[derive(Clone, Debug, Default)]
}

impl Drops {
    /// The sizes the shape at `at` drops with: its master's `Character` rows and lines.
        let Some(step) = res.master_step(at).ok().flatten() else { return Drops::default() };
        let Some(master) = doc.shape(&step.shape) else { return Drops::default() };
        let rows: HashMap<u32, f64> = master
            .sheet
            .sections
            .iter()
            .filter(|s| s.name.as_str() == "Character" && !s.del)
            .flat_map(|s| s.rows.iter())
            .take(ROWS_MOST)
            .filter_map(|row| Some((row.ix?, row.cells.get("Size")?.value.as_ref()?.number().filter(|n| n.is_finite() && *n > 0.0)?)))
            .collect();
        let sheet = SheetRef::Shape(step.shape.clone());
        let lines = dropped_lines(master.text.as_deref(), |ix| field_role(res, &sheet, ix));
        let line = |want: Role| lines.iter().filter(|(_, l)| **l == want).map(|(row, _)| *row).min().and_then(|row| rows.get(&row).copied());
        Drops { name: line(Role::Name), title: line(Role::Title), rows }
    }

    /// The size the row `row`, which holds the line `line`, drops with.
        let of_line = match line {
            Role::Name => self.name,
            Role::Title => self.title,
        };
        self.rows.get(&row).copied().or(of_line).or_else(|| self.rows.get(&0).copied()).unwrap_or(DROPPED_SIZE)
    }
}

