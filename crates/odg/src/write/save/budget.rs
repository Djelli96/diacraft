//!
//! **Two steps, so that an ordinary save pays nothing.** A drawing that is well within a read by a pessimistic count ([`surely_fits`]) is written once, every outline real. Only a drawing above
//! the real outlines all the same, or a limit of the save met in writing them ([`past_what_a_save_may_take`]), gives the rectangles, which is the file the writer made before it wrote `PolylineTo` rows.


use crate::read::{ITEM_BYTES, ITEMS_PER_CELL, cost};
use crate::write::{PAST_A_LIMIT, WALK_BYTES, WriteError, WriteWork};
use crate::{Form, LimitKind, Limits, WriteOptions, index};
pub(crate) const ITEMS_PER_POINT: usize = cost::ROW + 2 * ITEMS_PER_CELL;


/// The room kept for what a read of a real file takes beyond the file of rectangles and its path points: a sixty-fourth of the items a read may take.
const MARGIN_PART: usize = 64;

pub(crate) fn polylines(doc: &Document) -> Vec<Polyline> {
    let mut shapes: Vec<Polyline> = Vec::new();
    for (page_at, page) in doc.pages.iter().enumerate() {
        let mut stack: Vec<&Shape> = page.shapes.iter().rev().map(|s| &**s).collect();
        while let Some(shape) = stack.pop() {
            }
            stack.extend(shape.children.iter().rev().map(|s| &**s));
        }
    }
    shapes
}

/// The cheap, pessimistic count: whether the points of `shapes` and [`SURELY_TIMES`] times the drawing's figures are within the items a read may take, less a sixteenth.
pub(crate) fn surely_fits(doc: &Document, shapes: &[Polyline], limits: &Limits) -> bool {
    need <= limits.max_items.saturating_sub(limits.max_items / 16)
}

}

/// The shapes of `shapes`, by page place and `ID`, whose outlines are past `room` items for their points: in order, one past the room closes it, so that a small shape after a big one does not
/// take what is left and the choice is plain.
pub(crate) fn past(shapes: &[Polyline], mut room: usize) -> HashSet<(usize, u32)> {
    let mut over = HashSet::new();
        if over.is_empty() && need <= room {
            room -= need;
        } else {
            over.insert((page_at, id));
        }
    }
    over
}

/// What a read of `bytes`, the file of rectangles, takes of the items, to find the room for points. The read is held as the other reads of what a save makes are: it is not made when the file is past
/// a fifth of the memory a save may hold (the figure of the model writer's read of its first pass) or the bytes a save may scan are used up; it is charged to those bytes before it starts; and it is
pub(crate) fn items_of_a_read(bytes: &[u8], limits: &Limits, work: &mut WriteWork) -> Option<u64> {
    let len = bytes.len() as u64;
    if len.saturating_mul(5) > limits.max_write_memory {
        return None;
    }
    work.charge_scan(bytes.len(), limits).ok()?;
    work.outline_reads = work.outline_reads.saturating_add(1);
    crate::read::read(bytes, &held).ok().map(|(_, report)| report.work.items)
}

    let (parts, pictures) = if Form::of(bytes) == Form::Flat {
        (bytes.len() as u64, (bytes.len() as u64).min(limits.max_media_bytes))
    } else {
        let opened = crate::package::open(bytes, limits, &mut work.package).ok()?;
        opened.archive.entries().iter().filter(|e| !e.folder).fold((0u64, 0u64), |(parts, pictures), e| {
            if e.name.ends_with(".xml") { (parts.saturating_add(e.size), pictures) } else { (parts, pictures.saturating_add(e.size)) }
        })
    };
    let tree = (limits.max_read_xml_nodes as u64).saturating_mul(index::TREE_NODE_BYTES).min(rest / 2);
    let count = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
    Some(Limits {
        max_items: limits.max_items.min(count((rest - tree) / index::ITEM_BYTES)),
        max_read_xml_nodes: limits.max_read_xml_nodes.min(count(tree / index::TREE_NODE_BYTES)),
        ..limits.clone()
    })
}

/// The options of the write after the measure: the rectangles it made stay held beside it (their bytes, and for each shape what a save holds for a shape element), so it may hold that much less.
pub(crate) fn beside(options: &WriteOptions, bytes: usize, shapes: u64) -> WriteOptions {
    let held = (bytes as u64).saturating_add(shapes.saturating_mul(WALK_BYTES));
    let limits = Limits { max_write_memory: options.limits.max_write_memory.saturating_sub(held), ..options.limits.clone() };
    WriteOptions { limits, ..options.clone() }
}

/// Whether a write with real outlines was refused for what a save may take: one of its limits, also as a check of the bytes made says it, or a file of more items than a read keeps.
pub(crate) fn past_what_a_save_may_take(e: &WriteError) -> bool {
    matches!(e, WriteError::Limit { .. }) || matches!(e, WriteError::SelfCheck(why) if why.contains(PAST_A_LIMIT)) || items_refusal(e)
}

/// Whether a save was refused because the file it made takes more items than a read may: the read back says so in its words, and the model writer's own base in its.
pub(crate) fn items_refusal(e: &WriteError) -> bool {
    let words = LimitKind::Items.what();
    match e {
        WriteError::Limit { what, .. } => *what == words,
        WriteError::SelfCheck(why) => why.contains(words),
        _ => false,
    }
}

}

/// What the model holds, each thing at what the reader charges for it, from the figures the save counts by ([`crate::figures`]).
fn model_items(doc: &Document) -> usize {
    let figures = crate::figures::of(doc);
    let items = |n: u64, each: usize| usize::try_from(n).unwrap_or(usize::MAX).saturating_mul(each);
    let text = usize::try_from(figures.text_bytes).map_or(usize::MAX, cost::text) / ITEM_BYTES;
    items(figures.cells, ITEMS_PER_CELL)
        .saturating_add(items(figures.shapes, cost::SHAPE))
        .saturating_add(items(figures.nodes, cost::ROW))
        .saturating_add(text)
}

#[cfg(test)]
