        self.last = self.last.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        Ok(self.last)
    }
}

/// A new container of a design, empty: the group `parts.group`, its members drawn with `ID`s from `ids`, and `heading` on its title member.
    let names = designs::part_names(parts.design);
    let mut taken = Vec::with_capacity(names.len());
    for _ in &names {
        taken.push(ids.next()?);
    }
    let mut members = designs::members(&Parts { ids: &taken, ..*parts });
    if !heading.is_empty()
        && let Some(title) = members.last_mut()
    {
        title.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(heading))], ..Default::default() }));
    }
    let sheet = designs::group_sheet(parts.design, parts.side, parts.size, centre, margin, resize);
    let children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    Ok(Shape { kind: ShapeType::Group, sheet: Arc::new(sheet), children, ..Shape::new(parts.group) })
}

