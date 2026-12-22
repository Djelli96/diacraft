        let styled = user_text(shape, STYLE_ROW).is_some_and(|id| !id.is_empty());
        let mut kept = HashMap::new();
        for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "User") {
            for row in section.rows.iter().filter(|r| !r.del) {
                let Some(name) = row.name.as_deref().filter(|n| n.starts_with(KEPT_PREFIX)) else { continue };
                if let Some(cell) = row.cells.get("Value") {
                    kept.entry(name.to_owned()).or_insert_with(|| cell.clone());
                }
            }
        }
        Reading { id: shape.id, name: format!("shape {}", shape.id), shape, sheet: SheetRef::Shape(at.clone()), styled, kept }
    }

    /// A member of the position `position`: its refusals name the position ((5)).
        Reading { name: format!("shape {} (a member of position {position})", shape.id), ..Reading::of(shape, at) }
    }

    /// The number of a user cell of the shape's own.
        match self.shape.sheet.lookup(&user_addr(row)) {
            Lookup::Found(cell) => cell.value.as_ref().and_then(Value::number),
            _ => None,
        }
    }

    /// The width or height a card had before a family gave it another: the kept cell's number, else the master's.
        let kept = self.kept.get(&kept_name(addr)).and_then(|c| c.value.as_ref().and_then(Value::number));
        kept.or_else(|| master.and_then(|m| m.sheet.cell(addr.cell.as_str())).and_then(|c| c.value.as_ref().and_then(Value::number)))
    }

    /// The cell of the shape's own at `addr` (not one it inherits).
        match self.shape.sheet.lookup(addr) {
            Lookup::Found(cell) if !matches!(cell.formula, FormulaSlot::Inherit) => Some(cell),
            _ => None,
        }
    }
}

