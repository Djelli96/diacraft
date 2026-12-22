            dressed.push(match found {
                Some((old, part)) if old.shapes != p.shapes => self.dress_new_pictures(&part, &old.shapes, &p.shapes)?,
                _ => None,
            });
        }
        let part = self.base_page_parts.get(i).cloned().flatten();
        if let Some(part) = &part {
        }
        // **A part patched is an edit when its patch changes its bytes** (`rewrite_all`): a page whose shapes differ from the file's model only where the two say one thing (a
        // picture the drawing holds by its bytes, which the file names by a row: `patch::shows_the_same`) is patched to the bytes it has, and a save that is no edit stamps no time and no name.
        if background {
            self.edited = true;
        }
        let mut before = masters_used(&old.shapes);
        // A master the page still names by `USE` keeps its row when the last instance of it goes.
        if before.iter().any(|id| !now.contains(id)) {
            before.retain(|id| now.contains(id) || !named.contains(id));
        }
        touched.push((part, before.into_iter().collect(), now.into_iter().collect(), back));
    /// Whether more than one page of the baseline model names this part.
    fn shared_part(&self, part: &str) -> bool {
        self.base_page_parts.iter().flatten().filter(|p| fold(p) == fold(part)).count() > 1
    }
/// Whether two pages are the same row of the pages index: everything but their shapes and the writer's `r:id`.
fn page_row_same(a: &Page, b: &Page) -> bool {
    std::ptr::eq(a, b) || (page_attrs(a) == page_attrs(b) && a.sheet == b.sheet && a.passthrough == b.passthrough)
}

