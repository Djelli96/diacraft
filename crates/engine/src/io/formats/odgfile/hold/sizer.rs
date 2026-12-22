use std::collections::{HashMap, HashSet};
use std::mem::size_of;
use std::sync::Arc;

/// What a map of cells costs for each cell besides the cell itself: the node's share of the entry.
const MAP_ENTRY: u64 = 24;

#[derive(Default)]
pub(crate) struct Sizer {
    formulas: HashSet<usize>,
    /// The sections whose formulas [`Sizer::share`] has marked, by pointer: a section the copies of a shape share is marked once.
    shared: HashSet<usize>,
    /// The sections the pricing of the versions an edit replaced ([`Sizer::sheet_beside`] with a next version) has priced, by pointer: a section the copies of a shape

impl Sizer {
    /// The bytes a cell holds: itself, its name's entry in its map, its text, and its formula's tree unless that tree is one already priced.
        let formula = match &cell.formula {
            FormulaSlot::Local(f) if self.formulas.insert(Arc::as_ptr(f) as usize) => {
                (f.source.len() as u64).saturating_mul(FORMULA_TREE).saturating_add(NODE_BYTES)
            }
            _ => 0,
        };
        let value = cell.value.as_ref().map_or(0, |v| v.text().len() as u64);
        let unit = cell.unit.as_ref().map_or(0, |u| u.len() as u64);
        (size_of::<CellName>() as u64)
            .saturating_add(size_of::<Cell>() as u64)
            .saturating_add(MAP_ENTRY)
            .saturating_add(name.as_str().len() as u64)
            .saturating_add(formula)
            .saturating_add(value)
            .saturating_add(unit)
    }

    fn row(&mut self, row: &Row) -> u64 {
        let mut bytes = ARC + size_of::<Row>() as u64;
        for t in [&row.name, &row.local_name, &row.row_type] {
            bytes = bytes.saturating_add(t.as_ref().map_or(0, |t| t.len() as u64));
        }
        for (name, cell) in row.cells.iter() {
            bytes = bytes.saturating_add(self.cell(name, cell));
        }
        bytes = bytes.saturating_add(slot_bytes(&row.ext, |o: &OdfRow| kept_nodes(&o.kept) + u64::from(o.held.is_some())));
        bytes.saturating_add((row.raw.iter().count() as u64 + row.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES))
    }

        let mut bytes = ARC + size_of::<Section>() as u64 + section.name.as_str().len() as u64;
        for (name, cell) in section.cells.iter() {
            bytes = bytes.saturating_add(self.cell(name, cell));
        }
        for row in section.rows.iter() {
            bytes = bytes.saturating_add(self.row(row));
        }
        bytes = bytes.saturating_add(slot_bytes(&section.ext, kept_nodes));
        bytes.saturating_add((section.raw.iter().count() as u64 + section.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES))
    }

    /// What a sheet holds: every cell, row and section, and the attributes and nodes it keeps.
    pub(crate) fn sheet(&mut self, sheet: &Sheet) -> u64 {
        self.sheet_beside(sheet, None)
    }

    /// [`Sizer::sheet`] of a version of a shape that the next one replaced, whose sheet is `kept`: less the sections `kept` holds behind the same pointer (the next version
    /// holds those, and dropping this one frees none of them), and less a section this pricing has priced already (the copies of a shape share their sections, and a section
    /// prices a sheet.
    fn sheet_beside(&mut self, sheet: &Sheet, kept: Option<&Sheet>) -> u64 {
        let mut bytes = ARC + size_of::<Sheet>() as u64;
        for (name, cell) in sheet.cells.iter() {
            bytes = bytes.saturating_add(self.cell(name, cell));
        }
        let held: HashSet<usize> = kept.map(|k| k.sections.iter().map(|section| Arc::as_ptr(section) as usize).collect()).unwrap_or_default();
        for section in sheet.sections.iter() {
            let at = Arc::as_ptr(section) as usize;
            if kept.is_some() && (held.contains(&at) || !self.priced.insert(at)) {
                continue;
            }
            bytes = bytes.saturating_add(self.section(section));
        }
        bytes = bytes.saturating_add(slot_bytes(&sheet.ext, kept_nodes));
        bytes.saturating_add((sheet.raw.iter().count() as u64 + sheet.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES))
    }

    /// What one shape holds in memory, **its own and not its members'**: the shape, its sheet with every cell, row and section, its text, its data and the
    /// attributes and nodes it keeps.
    pub(crate) fn shape(&mut self, shape: &Shape) -> u64 {
        self.shape_beside(shape, None)
    }

        let mut bytes = ARC + size_of::<Shape>() as u64;
        for t in [&shape.name, &shape.name_u] {
            bytes = bytes.saturating_add(t.as_ref().map_or(0, |t| t.len() as u64));
        }
        for t in [&shape.data1, &shape.data2, &shape.data3] {
            bytes = bytes.saturating_add(t.as_ref().map_or(0, |t| t.len() as u64));
        }
        // The slot of the shape's `.odg` and VSDX data: the markup the `.odg` reader keeps for the shape is there and not in `raw`.
        bytes = bytes.saturating_add(slot_bytes(&shape.ext, |o: &OdfShape| kept_nodes(&o.kept) + o.held.len() as u64 + o.units.len() as u64));
        bytes.saturating_add((shape.raw.iter().count() as u64 + shape.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES))
    }
            bytes = bytes.saturating_add(t.as_ref().map_or(0, |t| t.len() as u64));
        }
// ---- what an edit leaves in the history -------------------------------------------------------------------------------------------------

impl Sizer {
    /// Marks the formulas of `sheet` as priced: they are shared with a shape that holds them still, so what holds the same trees besides is not charged for them.
        let mut mark = |cell: &Cell| {
            if let FormulaSlot::Local(f) = &cell.formula {
                self.formulas.insert(Arc::as_ptr(f) as usize);
            }
        };
        for cell in sheet.cells.values() {
            mark(cell);
        }
        for section in &sheet.sections {
            // A section met before was marked then: the copies of a shape share their sections, and are marked once.
            if !self.shared.insert(Arc::as_ptr(section) as usize) {
                continue;
            }
            for cell in section.cells.values() {
                mark(cell);
            }
            for row in section.rows.iter() {
                for cell in row.cells.values() {
                    mark(cell);
                }
            }
        }
    }
}

/// The attributes and the nodes a [`Kept`] holds, as the walk counts them (the top level of each, as it counts `raw` and `passthrough`).
fn kept_nodes(kept: &Kept) -> u64 {
    kept.raw.iter().count() as u64 + kept.kept.iter().count() as u64
}

/// What an extension slot holds in memory: none for a slot that holds nothing, and for one that does the allocation behind its pointer and a node for
/// each attribute and element of each side, the VSDX elements and a newer build's content among them. `own` is the nodes the ODF side holds besides its kept markup.
fn slot_bytes<T: Default + Clone + PartialEq>(ext: &Ext<T>, odf_nodes: impl Fn(&T) -> u64) -> u64 {
    ext.get().map_or(0, |d: &ExtData<T>| {
        let vsdx = |rest: &VsdxRest| rest.0.iter().map(|(_, k)| 1 + kept_nodes(k)).fold(0u64, u64::saturating_add);
        let nodes = odf_nodes(&d.odf).saturating_add(vsdx(&d.vsdx)).saturating_add(kept_nodes(&d.native));
        (ARC + size_of::<ExtData<T>>() as u64).saturating_add(nodes.saturating_mul(NODE_BYTES))
    })
}

fn text_bytes(text: &Text) -> u64 {
    text.parts
        .iter()
        .map(|p| {
            (size_of::<TextPart>() as u64).saturating_add(match p {
                TextPart::Chars(c) => ARC + c.len() as u64,
                TextPart::Fld { text, .. } => ARC + text.len() as u64,
                TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => NODE_BYTES,
                _ => 0,
            })
        })
        .fold(ARC, u64::saturating_add)
}

