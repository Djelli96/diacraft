/// The fewest entries a share's cache keeps, however many shares there are.
const MIN_SHARE_CACHE: usize = 64;

pub(crate) struct Caches {
    /// Outlines by face and glyph; `None` for a glyph the face draws as blank.
    outlines: HashMap<(u64, u32), Option<Arc<BezPath>>>,
    /// Laid-out blocks by a hash of everything the layout was given.
    /// How many outlines and layouts are kept before the table is emptied.
    max_outlines: usize,
}

impl Caches {
    /// Caches that keep at most `max_outlines` outlines and `max_layouts` layouts.
    pub(crate) fn with_caps(max_outlines: usize, max_layouts: usize) -> Caches {
        Caches {
            outlines: HashMap::new(),
            layouts: HashMap::new(),
            laid_out: 0,
            max_outlines,
            max_layouts,
        }
    }

    /// One of `parts` caches that together keep what a whole one does (`share.rs`: each share of a parallel walk keeps its own).
    pub(crate) fn one_of(parts: usize) -> Caches {
        let parts = parts.max(1);
        Caches::with_caps((MAX_OUTLINE_CACHE / parts).max(MIN_SHARE_CACHE), (MAX_LAYOUT_CACHE / parts).max(MIN_SHARE_CACHE))
    }

    /// How many blocks have been laid out.
    pub(crate) fn laid_out(&self) -> u64 {
        self.laid_out
    }

    pub(crate) fn clear(&mut self) {
        self.outlines.clear();
        self.layouts.clear();
        self.pictures.clear();
    }

    pub(crate) fn outline(&mut self, face: &Face, gid: u32) -> Option<Arc<BezPath>> {
        let key = (face.id(), gid);
        if let Some(known) = self.outlines.get(&key) {
            return known.clone();
        }
        if self.outlines.len() >= self.max_outlines {
            self.outlines.clear();
        }
        let outline = face.outline(gid).filter(|p| !p.is_empty()).map(Arc::new);
        self.outlines.insert(key, outline.clone());
        outline
    }
}

impl Default for Caches {
    fn default() -> Caches {
        Caches::with_caps(MAX_OUTLINE_CACHE, MAX_LAYOUT_CACHE)
    }
