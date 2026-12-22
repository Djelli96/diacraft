    let base: &Document = bare.as_ref().unwrap_or(doc);
    let without = if left_out.asked.drop_objects {
        across::onto::given(base, diacraft_doc::Format::Odf, left_out.asked).map_err(|why| failed(cmd, why))?.doc
    } else {
        None
    };
    let base: &Document = without.as_ref().unwrap_or(base);
    let carried = if left_out.carried_objects {
        diacraft_odg::without_carried_objects(base).map_err(|e| failed(cmd, refused_words(&e.to_string(), flat_file)))?
    } else {
        None
    };
        Ok(png) => Some(png),
        Err(why) => {
            warnings.push(thumbnail_words(first_save, &why));
            None
        }
    }
    // A drawing started from a built-in template holds the VSDX package data of DiaCraft's own skeleton, which no `.odg` says and which is no person's (`skeleton`): the writer is given the
    // drawing without it. The data a person's VSDX file gave stays, and the writer carries it inside the file.
    let base: &Document = bare.as_ref().unwrap_or(doc);
    // **A save across**: a drawing of a VSDX file is given as it is but for the objects left out when asked (`across::onto`), which the drawing keeps.
    let mut given = across::onto::given(base, diacraft_doc::Format::Odf, choice).map_err(|why| failed(cmd, why))?;
    let without = given.doc.take();
    let base: &Document = without.as_ref().unwrap_or(base);
    // Whether the writer will write a VSDX object as an object frame and take its embedding out of what rides: every save into the file written leaves it out too (`LeftOut`).
    let carried_objects = diacraft_odg::without_carried_objects(base).map_err(|e| failed(cmd, model_refused_words(&e.to_string())))?.is_some();
        Ok(png) => Some(png),
        Err(why) => {
            warnings.push(thumbnail_words(true, &why));
            None
        }
    }
        across::classes::signatures_of(to_write, diacraft_doc::Format::Odf)
            .saturating_add(across::classes::signatures_of(to_write, diacraft_doc::Format::Vsdx))
            .max(1)
    } else {
        0
    };
        .iter()
        .map(|note| match note {
            diacraft_odg::SaveNote::MacroProjectLeftOut { parts } => *parts,
            _ => 0,
        })
        .sum();
    if let crate::check::Outcome::Checked(found) = &mut checked
        && written.work.forms_1_4
    {
        found.as_values = true;
    }
