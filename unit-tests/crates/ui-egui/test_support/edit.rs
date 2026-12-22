thread_local! {
    static HIT_ASKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

    /// The guide selected on the page on view, when exactly one is.
    pub fn selected_guide_id(&self) -> Option<u32> {
        self.ui.edit.guide()
    }

    /// Whether a drag with the pointer is on (a move, a resize, a join, a rubber band, or a tile from the Shapes window).
    pub fn edit_dragging(&self) -> bool {
        self.ui.edit.dragging()
    }

    /// The drawing tool used last, which the Drawing Tools button shows (`None` before one has been).
    pub fn last_drawing_tool(&self) -> Option<PenTool> {
        self.ui.edit.last_pen
    }
    /// Whether the whole shape lies inside the box `lo` to `hi`.
    pub fn inside(&self, lo: P, hi: P) -> bool {
        box_inside(self.bounds, (lo, hi))
    }
    /// The front-most shape that is not a connector at `p`: what a connector can be glued to (a layer whose Glue box is clear lets none glue to its shapes). Geometry first, then text
    /// blocks, as [`Scene::hit`].
    pub fn hit_target(&self, p: P, tol: f64) -> Option<&Item> {
        self.hit_where(p, tol, |item| item.kind != Kind::Connector && !self.standing(item.id).no_glue)
    }

    /// The `ID`s of the shapes wholly inside the box `lo` to `hi`, in the page's order.
    pub fn inside(&self, lo: P, hi: P) -> Vec<u32> {
        self.items.iter().filter(|item| self.selectable(item.id) && item.inside(lo, hi)).map(|item| item.id).collect()
    }
/// Whether the box `inner` lies wholly inside the box `outer`.
pub fn box_inside(inner: (P, P), outer: (P, P)) -> bool {
    inner.0.0 >= outer.0.0 && inner.0.1 >= outer.0.1 && inner.1.0 <= outer.1.0 && inner.1.1 <= outer.1.1
}

