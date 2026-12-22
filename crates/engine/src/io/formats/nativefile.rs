use diacraft_native::Decoded;
use diacraft_sheetxml::model::cost::{BASE_BYTES, TREE_ITEM_BYTES};
use diacraft_sheetxml::model::{ADDRESS_SPACE_BYTES, Budget, SECTION_STREAM_BYTES, StampCost, content_stamp_counted, open_limits};

/// What a pass that fingerprints the model holds, beside the model: the tree of one part at the most items the XML reader takes, and the tables of streams the check keeps.
const STAMP_PEAK_BYTES: u64 = diacraft_container::limits::MAX_XML_NODES as u64 * TREE_ITEM_BYTES + SECTION_STREAM_BYTES + BASE_BYTES;

/// What the engine keeps of a drawing read from a `.diacraft` file or saved as one: its kind, and what a later write copies from the package. Cloning it copies a pointer.
#[derive(Clone, Debug)]
pub struct NativeState {
    kind: Kind,
    decoded: Arc<Decoded>,
}

impl NativeState {
    /// The state of a package just read or written.
    pub(crate) fn new(kind: Kind, decoded: Decoded) -> NativeState {
        NativeState { kind, decoded: Arc::new(decoded) }
    }

    /// The kind of the file: a drawing, a stencil or a template.
        self.kind
    }

    /// The extension of the file's type, without its dot: `diacraft`, `diacraft-stencil` or `diacraft-template`.
        variant_word(self.kind)
    }

    /// What the next write copies from.
    pub(crate) fn decoded(&self) -> &Decoded {
        &self.decoded
    }
}

/// The word `file.open`, `file.save` and `file.status` say for a `.diacraft` file of `kind`: its extension without the dot.
pub const fn variant_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Drawing => "diacraft",
        Kind::Stencil => "diacraft-stencil",
        Kind::Template => "diacraft-template",
    }
}

/// The kind whose extension is `extension` (without the dot, in any case), or `None` when it is not one of the three.
    Kind::ALL.into_iter().find(|kind| variant_word(*kind).eq_ignore_ascii_case(extension))
}

/// What a person is told when a `.diacraft` file is called by another type's name: the bytes decide, and the name is wrong. `None` when the name is the kind's.
    if kind_of_extension(extension) == Some(kind) {
        return None;
    }
    Some(format!(
        "the file is called .{} but it is a DiaCraft {}, which is opened as one (its usual extension is {})",
        shown_extension(extension),
        kind.word(),
        kind.extension()
    ))
}

/// An extension as a message may repeat it: short, and with nothing a terminal would act on.
fn shown_extension(extension: &str) -> String {
    crate::shown(extension, 16)
}

/// **The decision a model writer takes** (4.4): whether the content is what it was when it was read from a foreign file. `Some(true)` when the drawing has the stamp of its content as
/// read and the fingerprint of its content now is that stamp: the bookkeeping is written as it was read. `Some(false)` when they differ: an edited save's. `None` when there is nothing to
/// compare, a drawing that never came from a foreign file (the bookkeeping of a new file) or whose content could not be fingerprinted (which is not known to be unchanged).
///
/// It reads the two stamps and **never the dirty flag**.
pub fn content_unchanged(stored: Option<Stamp>, now: Option<Stamp>) -> Option<bool> {
    Some(stored? == now?)
}
/// Whether a pass that fingerprints the model fits the address space beside `held` bytes that the process holds (a twentieth of the address space is spared, as the codec's own arithmetic
/// spares it). A pass that does not fit is not made: the drawing has no stamp, and a model writer then writes a new file's bookkeeping.
pub(crate) fn stamp_fits(held: u64) -> bool {
    held.saturating_add(STAMP_PEAK_BYTES) <= ADDRESS_SPACE_BYTES - ADDRESS_SPACE_BYTES / 20
}

pub(crate) fn stamp_of(doc: &Document, held: u64) -> Option<(Stamp, StampCost)> {
    if !stamp_fits(held) {
        return None;
    }
    let mut budget = Budget::for_open(&open_limits());
    content_stamp_counted(doc, &mut budget).ok()
}

