        if layers.is_empty() {
            self.open("mxCell")?;
            self.attr("id", "1")?;
            self.attr("parent", "0")?;
            return self.raw("/>");
        }
        for layer in layers {
            self.open("mxCell")?;
            self.attr("id", &layer.id)?;
            if !layer.name.is_empty() {
                self.attr("value", &layer.name)?;
            }
        if layer.locked {
            self.attr("style", "locked=1;")?;
        }
        self.attr("parent", "0")?;
        if !layer.visible {
            self.attr("visible", "0")?;
        }
        self.raw("/>")?;
