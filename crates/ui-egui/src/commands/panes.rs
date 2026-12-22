            "window.ignoreIssue" => self.ignore_issue_verdict(""),
            "window.showIgnoredIssues" => self.show_ignored_verdict(),
            | "window.paneDock"
            | "window.paneFloat"
            | "window.paneTab"
            | "window.paneMove"
            | "window.explorerBranch"
            | "window.explorerPick"
            | "window.explorerRename"
            | "window.newComment"
            | "window.showComment"
            | "window.stepComment"
            | "window.altText"
            | "window.showFinding"
            | "window.checkDiagram"
            "window.paneFloat" => {
                let ask =
                    FloatAsk { x: points(id, p, "x")?, y: points(id, p, "y")?, width: points(id, p, "width")?, height: points(id, p, "height")? };
                self.pane_float_command(text(id, p, "pane")?, flag(id, p, "floating")?, ask)?;
            }
            "window.paneDock" => {
                let with = match p.get("with") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(w)) => Some(w.as_str()),
                    Some(_) => return Err(bad(id, "`with` must be text")),
                };
                self.pane_dock_command(text(id, p, "pane")?, with)?;
            }
            "window.paneTab" => self.pane_tab_command(text(id, p, "pane")?)?,
            "window.paneMove" => self.pane_move_command(text(id, p, "pane")?, flag(id, p, "up")?.ok_or_else(|| bad(id, "missing `up`"))?)?,
            "window.explorerBranch" => self.explorer_branch_command(
                text(id, p, "branch")?,
                optional_whole(id, p, "page")?,
                optional_whole(id, p, "shape")?,
                flag(id, p, "open")?,
            )?,
            "window.explorerPick" => {
                let shape = optional_whole(id, p, "id")?.ok_or_else(|| bad(id, "missing `id`"))?;
                self.explorer_pick_command(shape, optional_whole(id, p, "page")?)?;
            }
            "window.explorerRename" => {
                let item = optional_whole(id, p, "id")?.ok_or_else(|| bad(id, "missing `id`"))?;
                self.explorer_rename_command(text(id, p, "of")?, item, optional_whole(id, p, "page")?)?;
            }
            "window.newComment" => {
                self.show_comment_command(comment)?;
            }
            "window.stepComment" => self.step_comment_command(flag(id, p, "forward")?.unwrap_or(true))?,
            "window.altText" => {
                let of = optional_text(id, p, "of")?;
                self.alt_text_command(of, optional_whole(id, p, "id")?, optional_whole(id, p, "page")?)?;
            }
            "window.checkDiagram" => self.check_diagram_command()?,
            "window.showIssue" => {
                let issue = optional_whole(id, p, "issue")?.ok_or_else(|| bad(id, "missing `issue`"))?;
                self.show_issue_command(issue)?;
            }
            "window.ignoreIssue" => {
                let rule = flag(id, p, "rule")?.ok_or_else(|| bad(id, "missing `rule`"))?;
                let on = flag(id, p, "on")?.ok_or_else(|| bad(id, "missing `on`"))?;
                self.ignore_issue_command(rule, on)?;
            }
            "window.showIgnoredIssues" => self.show_ignored_command(flag(id, p, "on")?)?,
            "window.showFinding" => {
                let rule = text(id, p, "rule")?;
                let page = optional_whole(id, p, "page")?.ok_or_else(|| bad(id, "missing `page`"))?;
                let row = p.get("row").filter(|v| !v.is_null()).cloned();
                self.show_finding_command(rule, page, optional_whole(id, p, "shape")?, row)?;
            }
