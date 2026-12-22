    let graphic_mark = graphic.map(|el| names.enter(el));
    if let Some(el) = graphic {
        let attrs = names.attrs(el);
        let pick = |wanted: &dyn Fn(&Attr<'_>) -> bool| -> Vec<(&'t str, &'t str)> {
            attrs.iter().filter(|a| wanted(a)).map(|a| (a.name, a.value)).collect()
        };
        let fill = attrs.peek(Ns::Draw, "fill");
        // **A fill names its gradient, hatch or picture in its style, whatever `draw:fill` it says there**: a style that names one and says no `draw:fill` of its own takes the
        // kind from its parent (LibreOffice's `Filled Blue` names its gradient over `Filled`'s `draw:fill="gradient"`), and one that says `solid` keeps the name for when the kind turns back.
        let names_one = ["fill-gradient-name", "fill-hatch-name", "fill-image-name"].iter().any(|local| attrs.peek(Ns::Draw, local).is_some());
        if matches!(fill, Some("gradient" | "hatch" | "bitmap")) || names_one {
            let value = if fill == Some("hatch") { Value::HatchFill } else { Value::FillStyle };
            found.push((value, pick(&is_fill_attr), None));
        }
        let simple = |local: &'static str, value: Value, ns: Ns| {
            (value, attrs.iter().filter(move |a| a.ns == ns && a.local == local).map(|a| (a.name, a.value)).collect::<Vec<_>>())
        };
        for (local, value, ns) in [
            ("opacity-name", Value::FillOpacity, Ns::Draw),
            ("stroke-dash", Value::Dash, Ns::Draw),
            ("stroke-linejoin", Value::LineJoin, Ns::Draw),
            ("padding", Value::TextPadding, Ns::Fo),
            ("writing-mode", Value::TextWriting, Ns::Style),
        ] {
            let (value, pairs) = simple(local, value, ns);
            if !pairs.is_empty() {
                found.push((value, pairs, None));
            }
        }
        // `svg:stroke-linejoin` is the standard's name; LibreOffice writes `draw:stroke-linejoin`: both are held under the one value.
        let svg_join: Vec<(&str, &str)> =
            attrs.iter().filter(|a| a.ns == Ns::Svg && a.local == "stroke-linejoin").map(|a| (a.name, a.value)).collect();
        if !svg_join.is_empty() {
            match found.iter_mut().find(|(v, _, _)| *v == Value::LineJoin) {
                Some((_, pairs, _)) => pairs.extend(svg_join),
                None => found.push((Value::LineJoin, svg_join, None)),
            }
        }
        if attrs.peek(Ns::Draw, "stroke") == Some("dash") {
            found.push((Value::DashStroke, vec![("draw:stroke", "dash")], None));
        }
        if attrs.peek(Ns::Draw, "textarea-vertical-align") == Some("justify") {
            let pairs = attrs.iter().filter(|a| a.ns == Ns::Draw && a.local == "textarea-vertical-align").map(|a| (a.name, a.value)).collect();
            found.push((Value::TextJustify, pairs, None));
        }
        let shadow = pick(&is_shadow_attr);
        if !shadow.is_empty() {
            found.push((Value::Shadow, shadow, None));
        }
        for (end, word) in [(End::Begin, "start"), (End::End, "end")] {
            let (marker, width, centre) = (format!("marker-{word}"), format!("marker-{word}-width"), format!("marker-{word}-center"));
            let ends = pick(&|a: &Attr<'_>| a.ns == Ns::Draw && (a.local == marker || a.local == width || a.local == centre));
            if !ends.is_empty() {
                // Which of the two values it is (a foreign marker's, or the width of one of DiaCraft's own) is known when the style's marker names are looked up: both are kept.
                found.push((Value::ForeignMarker(end), ends, None));
            }
        }
    }
    if let Some(mark) = graphic_mark {
        names.leave(mark);
    }
    if let Some(el) = paragraph {
        let mark = names.enter(el);
        let attrs = names.attrs(el);
        let distance: Vec<(&str, &str)> =
            attrs.iter().filter(|a| a.ns == Ns::Style && a.local == "tab-stop-distance").map(|a| (a.name, a.value)).collect();
        let stops = el.elements().find(|c| names.is(c, Ns::Style, "tab-stops"));
        if !distance.is_empty() || stops.is_some() {
            found.push((Value::TabStops, distance, stops));
        }
        names.leave(mark);
    }
        items = items.saturating_add(1).saturating_add(pairs.len().saturating_mul(2));
        for (name, value) in pairs {
            bytes = bytes.saturating_add(name.len() + value.len());
        }
        if let Some(element) = element {
            items = items.saturating_add(element_cost(element));
        }
    }
    r.take_items(items)?;
    r.take_bytes(bytes)?;
    let mut out = Vec::with_capacity(found.len());
    for (value, pairs, element) in found {
        let mut kept = Passthrough::new();
        if let Some(element) = element {
        }
        out.push(Template { value, attrs: RawAttrs::from_pairs(pairs), kept });
    }
