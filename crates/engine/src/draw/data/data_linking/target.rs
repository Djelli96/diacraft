        let at = require_shape_indexed(doc, page, shape)?;
        let rows = shapedata::seen_rows(doc, &at)?;
        Ok(Target { shape, row, at, rows })
    }
}

