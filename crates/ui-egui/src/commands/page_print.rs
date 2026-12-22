            // Putting pages in order needs two pages, as `page.move` does, and the dialog puts the pages that are not backgrounds in order (a background has no place among
            // them), so it needs two of those.
        self.command_enabled("page.move")?;
        let pages = self.session().document().map_or(0, |doc| doc.pages.iter().filter(|p| !p.background).count());
        if pages < 2 { Err("the drawing has one page that is not a background".to_owned()) } else { Ok(()) }
    }
            "print.set" => self.print_set(p)?,
            "print.start" => self.print_start(p)?,
            "window.headerFooter" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_print_header_footer();
                } else {
                    self.open_print_header_footer();
                }
            }
            "window.insertPage" => self.insert_page_at_end()?,
            "page.select" => self.select_page(number(id, p, "id")?.ok_or_else(|| bad(id, "missing `id`"))?)?,
            "window.pageSetup" => self.page_setup_command(p)?,
            "window.reorderPages" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.ui.page_setup.reorder = None;
                } else {
                    self.open_reorder_pages();
                }
            }
