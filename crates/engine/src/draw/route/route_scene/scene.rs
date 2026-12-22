/// The root's US value of a spacing, in drawing units, for one that is not a number or is below 0.
const DEFAULT_SPACING: f64 = 0.125;
/// The root's US value of the space between shapes (`AvenueSize`), in drawing units, which a scene that has read no page holds.
const DEFAULT_BETWEEN_SHAPES: f64 = 0.375;
const BEND_INCHES: f64 = 0.5;
const CROSS_INCHES: f64 = 0.25;
const NEAR_PER_UNIT: f64 = 1.0;

/// The most changes of obstacles a scene keeps for the end of an edit: past it the landings of the edit are not looked for.
const MAX_PENDING: usize = 4 * MAX_SCENE_SHAPES;

/// An obstacle that came, moved, changed its box, was shown or hidden, or went: the box the scene had settled on (`None` for a shape that was no obstacle) and the box it has
/// now (`None` for one that is none now).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ChangedObstacle {
    pub id: u32,
    pub old: Option<Rect>,
    pub new: Option<Rect>,
}

/// What [`Scene::put_right`] found different, by shape `ID`.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Changed {
    /// The obstacles whose box or placeability changed in the way the cause C counts (see the module's "What it reports"), in the order of their `ID`s.
    pub obstacles: Vec<ChangedObstacle>,
    /// The work ran out before the scene was put right: it is not the drawing's, and the next put right reads the page whole.
    pub incomplete: bool,
}

/// What the scene has read since it was made: the counts the tests hold a cost to (a count does not move with the load on the machine, as a time does).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Reads {
    /// Top-level pointers walked.
    pub walked: u64,
    /// Shapes looked at (a top-level shape, and each member of a group read for its members).
    pub shapes: u64,
    /// Shapes past a cap whose kind was told by the four cells that say a shape is one-dimensional, and no more of them read.
    pub peeks: u64,
    /// Connectors whose route was read.
    pub lines: u64,
    /// `Connect` rows passed over.
    pub connect_rows: u64,
    /// Rows of routes read.
    pub route_rows: u64,
    /// Put rights that read the page whole.
    pub whole: u64,
}

/// How much of a connector's route the scene has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LegsState {
    /// A shape that is no connector (a plain line): its route is not read.
    Unread,
    /// The legs are read.
    Read,
    /// More rows than [`Caps::rows_each`]: no legs.
    Long,
    /// Past [`Caps::route_rows`]: no legs.
    Cut,
}

/// What the scene holds of a connector (a top-level one-dimensional shape).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ConnectorFacts {
    pub id: u32,
    /// DiaCraft made its route (`User.DiaCraftRoute`).
    pub ours: bool,
    /// It is a connector: ours or glued at an end. A plain line is none.
    pub wired: bool,
    /// The rows of its first `Geometry` section, counted over the connector and its master.
    pub rows: usize,
    pub state: LegsState,
    /// `ConFixedCode` read as a setting.
    pub setting: Reroute,
    pub style: PathStyle,
    /// The shapes its begin and its end are glued to.
    pub glue: [Option<u32>; 2],
    /// The legs of its route on the page, in order.
    pub legs: Vec<(Point, Point)>,
}

/// The page's routing cells as the router is given them.
#[derive(Clone, Copy, Debug, PartialEq)]
}

/// Where each connector's ends are glued, from the page's `Connect` rows.
#[derive(Clone, Debug, Default)]
}

/// A shape the scene read: an obstacle when its facts and the glue say so.
#[derive(Clone, Debug)]
}

/// What kind of shape a top-level shape is, for the budget it is counted in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    TwoD,
    OneD,
}

/// What a top-level shape gave.
#[derive(Clone, Debug)]
    /// No obstacle and no connector: a guide, a shape deleted from its master, one with no box.
    Nothing,
    /// A candidate with the shape's own `ID`.
    Own,
    /// The members of a group that holds 8 and not 1, by `ID`.
    Members(Vec<u32>),
    /// A one-dimensional shape.
    Line(Box<Line>),
    /// A shape past the cap of its kind: held with its pointer, so that it costs a compare and no read until the cap leaves room for it.
    Skipped(Class),
}

/// A top-level one-dimensional shape.
#[derive(Clone, Debug)]
}

/// A top-level shape as the scene read it.
#[derive(Clone, Debug)]
}

/// The page's routing scene.
#[derive(Debug)]
pub(crate) struct Scene {
    notified: Cut,
    /// A repeated `ID` was met: the first shape holds it, and every put right reads the page whole, which is always right.
    /// What the put rights reported since [`Scene::take_pending`] was last called: the obstacles an edit moved, for the end of the edit.
    pending: Vec<ChangedObstacle>,
    /// More than [`MAX_PENDING`] were reported, or a put right read the page for the first time: what moved is not all known.
/// The changes of obstacles an edit made, from the box each was settled on before the edit to the box it has after it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Pending {
    pub obstacles: Vec<ChangedObstacle>,
    /// Too many changes were reported to be kept: they are not all here.
    pub cut: bool,
}

impl Scene {
    /// A scene with nothing in it, for `page`.
    pub(crate) fn new(page: u32) -> Scene {
        Scene::with_caps(page, Caps::default())
    }

    /// [`Scene::new`] with the caps of a test.
    pub(crate) fn with_caps(page: u32, caps: Caps) -> Scene {
        Scene {
            page,
            caps,
            inputs: None,
            shapes: Mark(None),
            connects: Mark(None),
            connects_cut: false,
            cells: PageCells {
                clearance: (DEFAULT_BETWEEN_SHAPES / 2.0, DEFAULT_BETWEEN_SHAPES / 2.0),
                stub: (DEFAULT_SPACING, DEFAULT_SPACING),
                spacing: (DEFAULT_SPACING, DEFAULT_SPACING),
                separate: Separate::Unrelated,
                overlap: Overlap::Related,
                per_inch: 1.0,
            },
            glue: Glue::default(),
            tops: HashMap::new(),
            cands: HashMap::new(),
            obstacles: Obstacles::new(Vec::new()),
            wires: Wires::new(Vec::new()),
            epoch: 0,
            cut: Cut::default(),
            notified: Cut::default(),
            collided: false,
            broken: false,
            reads: Reads::default(),
            pending: Vec::new(),
            pending_cut: false,
        }
    }

    /// A scene of page `page` of `doc`, read whole: what a scene put right must equal.
    pub(crate) fn read(doc: &Document, page: u32, work: &mut Work) -> Scene {
        let mut scene = Scene::new(page);
        scene.put_right(doc, page, work);
        scene
    }

    /// The obstacles a route goes round, as the router takes them.
    pub(crate) fn obstacles(&self) -> &Obstacles {
        &self.obstacles
    }

    /// The legs of the page's connectors, as the router takes them.
    pub(crate) fn wires(&self) -> &Wires {
        &self.wires
    }

    /// Makes the scene the drawing's (see the module's "How it stays right"): what differs from what the scene read, by pointer, is read again, and what is gone is taken out. Every
    /// pointer walked, shape looked at, `Connect` row passed and route row read is a step of `work`. → the obstacles that changed (see "What it reports"); work that ran out says so.
    pub(crate) fn put_right(&mut self, doc: &Document, page: u32, work: &mut Work) -> Changed {
        // A first reading says what is there, and nothing of what moved.
        let first = self.inputs.is_none();
        let changed = self.put_right_in(doc, page, work);
        if first || self.pending.len().saturating_add(changed.obstacles.len()) > MAX_PENDING {
            self.pending_cut = true;
        } else {
            self.pending.extend(changed.obstacles.iter().copied());
        }
        changed
    }

    /// What the put rights reported since this was last asked, each obstacle once, from the box it was first reported from to the one it was last: taken, so that it is said once.
    pub(crate) fn take_pending(&mut self) -> Pending {
        let mut merged: Vec<ChangedObstacle> = Vec::with_capacity(self.pending.len());
        let mut at: HashMap<u32, usize> = HashMap::new();
        for change in std::mem::take(&mut self.pending) {
            match at.get(&change.id).and_then(|&i| merged.get_mut(i)) {
                Some(held) => held.new = change.new,
                None => {
                    at.insert(change.id, merged.len());
                    merged.push(change);
                }
            }
        }
        merged.retain(|change| change.old != change.new);
        merged.sort_by_key(|change| change.id);
        Pending { obstacles: merged, cut: std::mem::take(&mut self.pending_cut) }
    }

    pub(crate) fn settings(&self) -> Settings {
        let k = self.cells.per_inch;
        Settings {
            clearance: self.cells.clearance,
            stub: self.cells.stub,
            spacing: self.cells.spacing,
            bend: BEND_INCHES * k,
            cross: CROSS_INCHES * k,
            near: NEAR_PER_UNIT,
            lean: None,
            separate: self.cells.separate,
            overlap: self.cells.overlap,
            margin: k,
        }
    }

    /// What the scene holds of connector `id` (a one-dimensional top-level shape, a connector or a plain line).
    pub(crate) fn connector(&self, id: u32) -> Option<ConnectorFacts> {
        let Some(Top { body: Body::Line(line), .. }) = self.tops.get(&id) else { return None };
        Some(ConnectorFacts {
            id,
            ours: line.ours,
            wired: line.wired,
            rows: line.held,
            state: line.state,
            setting: line.setting,
            style: line.style,
            glue: line.glue,
            legs: line.legs.clone(),
        })
    }

    /// What could not be read in full, the first time it is asked after it arose (and again after it was put right and arose again, or grew): `None` for nothing, and for what was said.
    pub(crate) fn take_notice(&mut self) -> Option<Cut> {
        if !self.cut.any() {
            self.notified = Cut::default();
            return None;
        }
        if self.cut == self.notified {
            return None;
        }
        self.notified = self.cut;
        Some(self.cut)
    }

    /// What the scene holds, as accounted: the counts of what it keeps at the prices of `price.rs`.
    pub(crate) fn held_bytes(&self) -> u64 {
        price::price(&self.parts())
    }

    /// What the scene read of shape `id`, an obstacle or not (a candidate).
    pub(crate) fn candidate(&self, id: u32) -> Option<&ObstacleFacts> {
        self.cands.get(&id).map(|c| &c.facts)
    }

    /// What could not be read in full now.
    pub(crate) fn cut(&self) -> Cut {
        self.cut
    }

    /// Whether the scene is the drawing's as of the last put right (the work did not run out in it).
    pub(crate) fn is_complete(&self) -> bool {
        !self.broken
    }

    /// What the scene has read since it was made.
    pub(crate) fn reads(&self) -> Reads {
        self.reads
    }

    /// The page the scene is of.
/// A spacing as the router is given it: a number that is not one or is below 0 is the root's 0.125, and one over one paper inch is one paper inch. `per_inch` is how many
/// drawing units one paper inch is (`DrawingScale` over `PageScale`), more than 0 and finite, or 1 for one that is not.
pub(crate) fn clamp_spacing(value: f64, per_inch: f64) -> f64 {
    let cap = if per_inch.is_finite() && per_inch > 0.0 { per_inch } else { 1.0 };
    if value.is_nan() || value < 0.0 { DEFAULT_SPACING.min(cap) } else { value.min(cap) }
}

