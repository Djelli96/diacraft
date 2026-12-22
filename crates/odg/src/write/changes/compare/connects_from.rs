/// The connections of a page's model by the shape they are from, indexed when a shape first asks.
#[derive(Default)]
        if self.0.is_none() {
            work.charge_steps(page.connects.len())?;
            let mut from: HashMap<u32, Vec<&Connect>> = HashMap::new();
            for c in page.connects.iter() {
                from.entry(c.from_sheet).or_default().push(c);
            }
            self.0 = Some(from);
        }
        let connects = self.0.as_ref().and_then(|from| from.get(&shape.id)).map_or(&[][..], Vec::as_slice);
        work.charge_steps(connects.len())?;
        let Some(ends) = own::ends(&shape.sheet, outer) else { return Ok(Vec::new()) };
        Ok(connects
            .iter()
            .filter_map(|c| {
                let begin = end_named(c.from_cell.as_deref())?;
                let at = own::place_micro(ends[usize::from(!begin)])?;
                let to_cell = c.to_cell.as_deref().unwrap_or_default().to_owned();
                Some(Glue { begin, to_sheet: c.to_sheet, to_part: c.to_part, from_part: c.from_part, to_cell, at })
            })
            .collect())
    }
}

