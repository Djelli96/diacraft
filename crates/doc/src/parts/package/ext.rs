/// What the VSDX reader found on an object that the model has no field for, by the element's local name (and `/<IX>` for a colour entry). Filled by
/// the VSDX reader, written back by the VSDX writer, carried by the `.odg` writer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VsdxRest(pub Vec<(Arc<str>, Kept)>);

/// What the slot of an object holds: its ODF data (`T`, a type of `odf.rs`), the VSDX elements it had no slot for, and unknown `.diacraft` content.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExtData<T> {
    /// The object's ODF data: filled by the `.odg` reader, written by the `.odg` writer.
    pub odf: T,
    /// The VSDX elements the object had no slot for: filled by the VSDX reader, written by the VSDX writer.
    pub vsdx: VsdxRest,
#[derive(Clone, Debug)]
pub struct Ext<T>(Option<Arc<ExtData<T>>>);

impl<T: Default + Clone + PartialEq> Ext<T> {
    /// What the slot holds, or `None` when it holds nothing but defaults (an untidied empty record is nothing). The one place that rule is decided.
    fn live(&self) -> Option<&Arc<ExtData<T>>> {
        self.0.as_ref().filter(|data| ***data != ExtData::default())
    }

    /// What the slot holds, or `None` when it is empty.
    pub fn get(&self) -> Option<&ExtData<T>> {
        self.live().map(|data| &**data)
    }

    /// The data to write to, made if there is none; copied first if a clone of the object shares it. A reader that calls this and adds nothing leaves a
    /// slot that equals an empty one; [`Ext::tidy`] returns it to none.
    pub fn make_mut(&mut self) -> &mut ExtData<T> {
        Arc::make_mut(self.0.get_or_insert_with(|| Arc::new(ExtData::default())))
    }

    /// Back to none when every field is default, so that an object that took the slot for a write and wrote nothing costs 8 bytes again.
    pub fn tidy(&mut self) {
        if self.live().is_none() {
            self.0 = None;
        }
    }

    /// Whether the slot holds nothing (no record, or a record of defaults).
    pub fn is_empty(&self) -> bool {
        self.live().is_none()
    }
}

impl<T: Default + Clone + PartialEq> PartialEq for Ext<T> {
    fn eq(&self, other: &Ext<T>) -> bool {
        match (&self.0, &other.0) {
            (None, None) => true,
            // Two records are the same record, or are equal as data: if they differ, at most one of them is all defaults, so they are not equal.
            (Some(a), Some(b)) => Arc::ptr_eq(a, b) || **a == **b,
            (Some(_), None) => self.live().is_none(),
            (None, Some(_)) => other.live().is_none(),
        }
    }
}

impl<T: Default + Clone + Eq> Eq for Ext<T> {}

