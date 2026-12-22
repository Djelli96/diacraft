    SECTION_PASSES.with(|c| c.set(0));
    ROWS_SET.with(|c| c.set(0));
    RUN_ROWS_READ.with(|c| c.set(0));
    PARA_ROWS_READ.with(|c| c.set(0));
    RUN_PARTS_SCANNED.with(|c| c.set(0));
    PARA_PARTS_SCANNED.with(|c| c.set(0));
    DEFAULTS_LOOKED_UP.with(|c| c.set(0));
}

pub(crate) fn defaults_looked_up() -> usize {
    DEFAULTS_LOOKED_UP.with(Cell::get)
}

/// One default face asked of the font database.
pub(crate) fn default_looked_up() {
    DEFAULTS_LOOKED_UP.with(|c| c.set(c.get() + 1));
}

pub(crate) fn section_passes() -> usize {
    SECTION_PASSES.with(Cell::get)
}

pub(crate) fn rows_set() -> usize {
    ROWS_SET.with(Cell::get)
}

pub(crate) fn run_rows_read() -> usize {
    RUN_ROWS_READ.with(Cell::get)
}

pub(crate) fn para_rows_read() -> usize {
    PARA_ROWS_READ.with(Cell::get)
}

pub(crate) fn run_parts_scanned() -> usize {
    RUN_PARTS_SCANNED.with(Cell::get)
}

/// One part visited by the reading of a range.
pub(crate) fn scanned(kind: Kind) {
    let counter = match kind {
        Kind::Run => &RUN_PARTS_SCANNED,
        Kind::Paragraph => &PARA_PARTS_SCANNED,
    };
    counter.with(|c| c.set(c.get() + 1));
}

/// One row read for a range.
pub(crate) fn row_read(kind: Kind) {
    let counter = match kind {
        Kind::Run => &RUN_ROWS_READ,
        Kind::Paragraph => &PARA_ROWS_READ,
    };
    counter.with(|c| c.set(c.get() + 1));
}
