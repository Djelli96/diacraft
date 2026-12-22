        if let Some(tooltip) = &wrapper.tooltip {
            self.attr("tooltip", tooltip)?;
        }
            self.attr("link", link)?;
            if wrapper.link_new_window {
                self.attr("linkTarget", "_blank")?;
            }
        }
        if wrapper.placeholders {
            self.attr("placeholders", "1")?;
        }
