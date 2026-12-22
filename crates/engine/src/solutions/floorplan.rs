
pub(crate) use dims::typed_length;
pub(crate) use hosted::arrive;
pub(crate) use kinds::Kind;


/// Flip Wall on Reference Line.
pub(crate) const FLIP_WALL: Handler = Handler { key: "flip_wall", word: "flip_wall", run: walls::flip_on_reference_line };
/// Add a Dimension.
pub(crate) const ADD_DIMENSION: Handler = Handler { key: "add_dimension", word: "add_dimension", run: dims::add_dimension };
/// Auto Size.
pub(crate) const AUTO_SIZE: Handler = Handler { key: "auto_size", word: "auto_size", run: spaces::auto_size };
/// Union.
pub(crate) const UNION: Handler = Handler { key: "union", word: "union", run: spaces::union };
/// Subtract.
pub(crate) const SUBTRACT: Handler = Handler { key: "subtract", word: "subtract", run: spaces::subtract };
/// Intersect.
pub(crate) const INTERSECT: Handler = Handler { key: "intersect", word: "intersect", run: spaces::intersect };

    let value = Value::from_number(value).unwrap_or_else(|| Value::from_text(&number_text(0.0)));
    CellEdit::Cell(Cell::with_formula(text, Some(value)).with_unit(unit))
}

/// drawn again, and a shape held by a wall that went lets go. `before` is the drawing as the edit found it. A drawing with no floor-plan master costs
/// one look at its masters.
pub(crate) fn follow(after: &mut Document, before: &Document) -> Result<(), Problem> {
    let masters = kinds::masters_of(after);
    if masters.is_empty() {
        return Ok(());
    }
    let pages: Vec<u32> = after.pages.iter().map(|p| p.id).collect();
    for page in pages {
        if kinds::page_changed(after, before, page, &masters) {
            hosted::let_go_of_gone(after, page, &masters)?;
            walls::redraw(after, page, &masters)?;
            dims::refresh(after, page, &masters)?;
        }
    }
    Ok(())
}
