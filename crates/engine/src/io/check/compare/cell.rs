            && self.unlabelled_here
            && place.section.is_none()
            && LABEL_CELLS.contains(&place.name)
            && (place.name != "TextBkgnd" || before.value.as_ref().is_some_and(|v| v.text().eq_ignore_ascii_case(LABEL_BACKGROUND)))
        let glue_formula = place.section.is_none()
            && match place.name {
                "BeginX" | "BeginY" => self.glued_here.0,
                "EndX" | "EndY" => self.glued_here.1,
                _ => false,
            };
        if let Some(wanted) = own_formula(before).filter(|_| !glue_formula) {
            let local = after.and_then(own_formula);
            let verdict = match local {
                Some(found) if self.reads_odg() && same_formula(wanted, found) == Same::No && near_text(wanted, found) => Same::InAnotherForm,
                Some(found) => same_formula(wanted, found),
                None => {
                    self.step(RESOLVE_STEPS)?;
                    match given.formula {
                        Some(found) => same_formula(wanted, found),
                        // A cell the file does not hold reads its default formula: the drawing's that is that formula comes back as it.
                        None if after.is_none() && self.reads_default_formula(place, before) => Same::InAnotherForm,
                        // A formula that is a colour of fixed numbers and no more, whose colour the file holds, is no loss in an `.odg`, on a splice and on a save from the model alike.
                        None if self.reads_odg() && is_the_colour_held(place, before, given.value) => Same::Exactly,
                        None => Same::No,
                    }
                }
            };
            match verdict {
                Same::Exactly => {}
                Same::InAnotherForm => self.tally.as_values = true,
                // The outline and the connection points of a turned or flipped shape are written as the values their formulas work out to: when the values come back, nothing is lost (an `.odg`).
                Same::No
                    if !differs
                        && ((self.pose_here && matches!(place.section.map(|(name, _)| name), Some("Geometry" | "Connection")))
                            || (self.group_here && place.section.is_none() && matches!(place.name, "LocPinX" | "LocPinY"))) => {}
                Same::No => {
                    self.count(Class::Formulas, 1, || {
                        format!("the formula of {:?}.{} is lost: {}", place.section.map(|(name, _)| cut(name)), cut(place.name), cut(wanted))
                    });
                }
            }
        }
        if let (Some(unit), Some(found)) = (before.unit.as_deref(), after.and_then(|c| c.unit.as_deref()))
            && !unit.eq_ignore_ascii_case(found)
        {
            self.tally.as_values = true;
        }
        if let Some(found) = after
            && (!self.attrs_kept(&before.raw, &found.raw))
        {
            self.count(Class::KeptData, 1, || {
                format!("the attributes of the cell {:?}.{}", place.section.map(|(name, _)| cut(name)), cut(place.name))
            });
        }
