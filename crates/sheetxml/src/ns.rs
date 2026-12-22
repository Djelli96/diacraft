//! `container`'s tree keeps names as written (`x:note`) and resolves no namespace. A reader that matched by local name would take a third
//! party's `<x:Cell xmlns:x="urn:z">` for a cell. So the reader keeps a [`Scope`]: the default namespace and the prefixes in force, each
//! element's own `xmlns` declarations applied when it is entered. Which namespaces an element may be in to be read as the sheet's own is the
//! caller's [`Vocabulary`]: a VSDX part reads two namespaces and no namespace at all, an `.odg` reads its extension namespace and nothing else.
//!
//! **The cost is bounded by the file, whatever the file declares.** A scope is a chain of frames, one for each element that declares
//! anything, and a frame holds only its own declarations (a map) and the default namespace in force. Entering an element costs one scan of
//! its attributes for `xmlns` names, and a reference count when it declares nothing; a prefix is looked up in the frames from the nearest
//! up, and the answer is kept in the frame the question was asked of, so a root that declares ten thousand prefixes and ten thousand
//! shapes that each declare one are twenty thousand map insertions and as many lookups, not a hundred million copies (the first version
//! copied every prefix in force at every element that declared one, and took 47 seconds over a 190 KB file).
//!
//! **A lookup does not walk the frames** (each distinct prefix of a part used to walk the whole chain, and a part of 800,000 names with
//! distinct prefixes under a chain of 200 declaring frames took 25 times what the same part with one prefix did). The scopes made from one root share a
//! table of the frames that are open and declare a prefix, by the prefix: a prefix that no open frame declares is unbound at the price of one lookup in
//! it, and one that some do is found among them, nearest first, by asking whether a candidate is an ancestor, which the frames answer in at most
//! log2 of the depth steps (each keeps pointers to its 1st, 2nd, 4th, 8th ancestor and so on). [`Scope::lookup_steps`] counts those steps.

//! **What the frames cost is charged, and bounded**. A frame is made for each element that declares a namespace, and holds a table
//! of its prefixes, and the table of open frames holds each of them again: 337 bytes for each prefix were built by the first version before any charge, and a
//! part of millions of them was an abort. The decoder charges [`frame_bytes`] before it makes a frame, an element may declare at most
//! [`MAX_PREFIXES_PER_ELEMENT`] prefixes, the first frame to declare a prefix is held in the table's own entry (no vector), and a frame keeps the answers of the
//! first eight prefixes it was asked and no more, so that what a part of frames holds is what [`FRAME_BYTES`] and [`PREFIX_BYTES`] were measured to be.
/// mebibyte long, so that eight of them in each of sixteen frames were 137 MiB of keys that nothing charged. A real prefix is a few bytes; a longer one is looked
/// ([`ASKED_MAX`] of them). Measured (`model_scopes.rs`).
    /// The candidates and the ancestors looked at by prefix lookups: the work, counted.
/// The open frames that declare one prefix, in the order they were made. **The first is held in the table's own entry**, so that a prefix declared once costs
/// no vector (which makes room for four at its first push): a part of millions of prefixes is millions of these.
enum Declarers {
    One(Declarer),
    Many(Vec<Declarer>),
}

impl Declarers {
    fn push(&mut self, declarer: Declarer) {
        match self {
            Declarers::Many(list) => list.push(declarer),
            Declarers::One(_) => {
                let Declarers::One(first) = std::mem::replace(self, Declarers::Many(Vec::new())) else { return };
                *self = Declarers::Many(vec![first, declarer]);
            }
        }
    }

    /// Takes out the latest frame of this `id`; whether none are left.
    fn remove(&mut self, id: u64) -> bool {
                if let Some(at) = list.iter().rposition(|d| d.id == id) {
                    list.remove(at);
                }
                list.is_empty()
            }
        }
    }

    #[cfg(test)]
    fn len(&self) -> usize {

    /// The frames, the latest first.
    fn latest_first(&self) -> Box<dyn Iterator<Item = &Declarer> + '_> {
struct Frame {
    /// How many frames are above this one.
    depth: usize,
    /// The 1st, 2nd, 4th, 8th (and so on) ancestor, as far up as there is one: a level ancestor is found in log2 of the distance.
    up: Vec<Rc<Frame>>,
    id: u64,
    /// The default namespace in force here: this element's own declaration, else the nearest above, else none.
    default: Option<Rc<str>>,
    /// The prefixes this element declares, and nothing it inherits.
    own: HashMap<String, Rc<str>>,
    /// Prefixes already looked up from this frame, with the answer (`None` for one the open frames above and here do not bind).
    asked: RefCell<HashMap<String, Option<Rc<str>>>>,
    shared: Rc<Shared>,
}

impl Drop for Frame {
    /// A frame that is closed is no longer a candidate for the prefixes it declared (usually the last of its prefix's list: frames close in the order they
    /// were opened, last first).
                && list.remove(self.id)
            {
                declared.remove(prefix);
            }
        }
    }
    fn ancestor_at(&self, depth: usize, steps: &Cell<u64>) -> Option<&Frame> {
    /// How many frames the prefix lookups of this scope and every scope made from the same root have visited: the work they did, for a test to hold to a
    /// count (a time moves with the load on the machine).
#[cfg(test)]
mod tests {
        let many = El {
            name: "x:e".to_owned(),
            attrs: (0..ASKED_MAX + 4).map(|i| (format!("xmlns:w{i}"), "urn:w".to_owned())).collect(),
            children: Vec::new(),
        };
}
