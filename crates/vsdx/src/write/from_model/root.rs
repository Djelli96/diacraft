
use std::sync::Arc;

use diacraft_doc::root_text::{Scope, complete};
use diacraft_doc::{Document, Style};

    /// The model to write: the caller's with style 0 completed. Nothing else of it is touched, and what it holds is shared with the caller's.
    pub doc: Document,
    /// The root the caller had.
    given: Arc<Style>,
}

        if let Some(at) = read_back.styles.iter().position(|style| style.id == 0) {
            // `at` is a place the list holds, so `set` cannot refuse it.
            let _ = read_back.styles.set(at, Arc::clone(&self.given));
        }
    }
}
/// Whether `doc` was read from a VSDX package, or holds a part of one: the model writer's own definition of a drawing that has a VSDX file behind it (`held::wanted`), apart from the one that
/// is only a drawing with unknown elements of its own. A drawing whose window settings were set and that holds nothing else of a package ([`diacraft_doc::VsdxHeld::holds_windows_alone`]) came from no
    diacraft_doc::root_text::came_from_a_vsdx_package(doc)
}

    let at = doc.styles.iter().position(|style| style.id == 0)?;
    let given = Arc::clone(doc.styles.get(at)?);
    if came_from_a_package(doc) {
        return None;
    }
    let completed = complete(&given, Scope::Reading)?;
    let mut changed = doc.clone();
    changed.styles.set(at, Arc::new(completed)).ok()?;
    Some(Stated { doc: changed, given })
}

