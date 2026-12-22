/// One sheet of paper, and where its page lands on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    /// The page this sheet shows a part of.
    pub page: PageId,
    pub number: usize,
    /// Which sheet of its page, from 0, and the tile: the column and the row.
    pub index: usize,
    pub col: u32,
    pub row: u32,
    /// The sheet in inches as it comes out, across and down.
    pub width: f64,
    pub height: f64,
    pub printable: Rect,
    /// Page paper inches (the page's lower left corner is the origin, y up, [`crate::View::to_px`]'s space) to sheet inches (y down).
    pub to_sheet: Affine,
    /// though the sheet has room for it. `None`: the whole page.
    pub area: Option<Rect>,
    /// **Print Selection**: the top shapes of the page (by `ID`) the sheet draws, each with what is in it. Every other shape of the page and
    /// the background pages behind it are left off. `None`: every shape. A list that names a shape the page does not have draws nothing for
    /// it.
    pub shapes: Option<Arc<[u32]>>,
        let area_scale = self.to_sheet.determinant().abs();
        (area_scale.is_finite() && area_scale > 1.0e-18).then(|| self.to_sheet.inverse())
    }

    pub fn clip_in_page(&self) -> BezPath {
        self.clip_rect_in_page().to_path(0.1)
    }

    pub fn clip_rect_in_page(&self) -> Rect {
        let back = if self.to_sheet.determinant().abs() > 1.0e-18 { self.to_sheet.inverse() } else { Affine::IDENTITY };
