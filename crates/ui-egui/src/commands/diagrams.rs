            // controls and the keys ask with their action (`connection_verdict_for`).
            "window.connectionPointsDo" => self.connection_verdict_any(),
            // The swimlanes: the page on view has a structure of lanes (`swimlane_ui.rs`).
            // The Org Chart tab (`org_ui.rs`): where there is a chart.
            "window.orgChartDo" => self.command_enabled("orgchart.relayout"),
            // Change Style's check item: where the gallery is (a drawing open, a page with no position too).
            "window.orgChartAutoLayout" => self.command_enabled("orgchart.change_family"),
        self.command_enabled("swimlane.info")?;
        if self.swimlane_present() { Ok(()) } else { Err("the page has no swimlanes".to_owned()) }
    }
        self.command_enabled("container.info")?;
        if self.ui.edit.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
    }
            "window.containerAdd" | "window.containerDo" => self.container_window_command(id, p)?,
            "window.connectionPointsDo" => self.connection_points_window_command(p)?,
            "window.connectionMinGap" => self.connection_min_gap_command(p)?,
            "window.swimlaneDo" => self.swimlane_window_command(id, p)?,
            "window.orgChartDo" => self.org_window_command(p)?,
            // Change Style's Apply Automatic Layouts to Shape Styles: the window's own mark (`org_ui.rs`).
            "window.orgChartAutoLayout" => self.ui.org_auto_layout = flag(id, p, "on")?.unwrap_or(!self.ui.org_auto_layout),
