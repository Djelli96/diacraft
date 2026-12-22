/// What the gallery works on: the shapes selected and what the first one has.
#[derive(Default)]
}

impl Selected {
    /// The method of the Color by Value item of `label` that the first shape selected has, as the commands say it.
        let braced = format!("{{{label}}}");
        let found = self.graphic.as_deref().and_then(|name| listing.graphics.iter().find(|g| g.name.eq_ignore_ascii_case(name)))?;
        let item = found.json["items"].as_array()?.iter().find(|i| i["type"] == "color_by_value" && i["field"] == braced.as_str())?;
        COLOUR_TILES.iter().map(|(method, _)| *method).find(|method| item["coloring_method"] == *method)
    }
}

