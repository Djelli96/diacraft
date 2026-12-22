        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.as_str())),
        Some(_) => Err(bad(ID, format!("`{key}` must be text"))),
        next.destination = Some(if printer.eq_ignore_ascii_case(PDF_WORD) {
            Destination::Pdf
        } else {
                bad(ID, "the printers are not listed yet: open the Print view and wait for them (`print` in the window state says when)")
            })?;
            let found = list.iter().find(|q| q.name == printer).ok_or_else(|| {
                let names: Vec<String> = list.iter().map(|q| shown(&q.name, 48)).collect();
                bad(ID, format!("no printer `{}`; the printers are: {}, or `pdf`", shown(printer, 48), names.join(", ")))
            })?;
            Destination::Printer(found.name.clone())
        });
    }
    match p.get("copies") {
        None | Some(Value::Null) => {}
        Some(v) => {
            next.copies = v
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| (1..=MAX_COPIES).contains(n))
                .ok_or_else(|| bad(ID, format!("`copies` must be a whole number from 1 to {MAX_COPIES}")))?;
        }
    }
    match p.get("collate") {
        None | Some(Value::Null) => {}
        Some(Value::Bool(b)) => next.collate = *b,
        Some(_) => return Err(bad(ID, "`collate` must be true or false")),
    }
        next.duplex = Duplex::from_word(word).ok_or_else(|| bad(ID, "`two_sided` must be default, off, long or short"))?;
    }
        next.grayscale = match word.to_ascii_lowercase().as_str() {
            "color" | "colour" => false,
            "grayscale" | "greyscale" | "black" => true,
            _ => return Err(bad(ID, "`color` must be color or grayscale")),
        };
    }
    let whole = |key: &str| match p.get(key) {
        None | Some(Value::Null) => Ok(None),
    };
    let (from, to) = (whole("from")?, whole("to")?);
    if from.is_some() || to.is_some() {
        let (f, t) = (from.unwrap_or(next.from), to.unwrap_or(next.to));
        if diacraft_engine::print::custom_range(f, t, count).is_none() {
            return Err(bad(ID, sentence(&PrintError::PagesOutOfRange { from: f, to: t, count }.to_string())));
        }
        (next.from, next.to, next.range) = (f, t, PageRange::Custom);
    }
            return Err(bad(ID, "nothing is selected on the page on view: select the shapes to print, then choose Print Selection"));
        }
    }
    let sheet = match p.get("sheet") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .filter(|n| *n >= 1)
                .and_then(|n| usize::try_from(n - 1).ok())
                .ok_or_else(|| bad(ID, "`sheet` must be a whole number from 1"))?,
        ),
    };
    let zoom = match p.get("zoom") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s.eq_ignore_ascii_case("fit") => Some(None),
        Some(v) => Some(Some(
            v.as_f64()
                .filter(|z| z.is_finite() && (MIN_ZOOM..=MAX_ZOOM).contains(z))
                .ok_or_else(|| bad(ID, format!("`zoom` must be `fit` or a number of percent from {MIN_ZOOM} to {MAX_ZOOM}")))?,
        )),
    };
    // The answer is the window's state, which reads the plan kept: planned again now, it says the sheets of the choices just set. A plan that cannot be made
    // is kept with its words (`plan_error`), so the result is not needed here.
