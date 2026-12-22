//! The markup a file held on the records of a data set, put back on the records a save writes.

use std::collections::{HashMap, VecDeque};

use diacraft_doc::data_sets::{DataRecord, FileRecord, RecordMarkup};
use diacraft_opc::xml::El;

use super::weave;

/// The markup of a data set's records, by the record, in the order the file had them.
#[derive(Default)]
pub(super) struct Markup<'a>(HashMap<&'a DataRecord, VecDeque<&'a RecordMarkup>>);

impl<'a> Markup<'a> {
    pub(super) fn of(record: Option<&'a FileRecord>) -> Markup<'a> {
        let mut out: HashMap<&'a DataRecord, VecDeque<&'a RecordMarkup>> = HashMap::new();
        for markup in record.iter().flat_map(|r| r.records.iter()) {
            out.entry(&markup.record).or_default().push_back(markup);
        }
        Markup(out)
    }

    /// Puts back on `el`, the element written for `record`, what the file held beside what the model says. A number that was none is written while the element still says the value
    /// shown in its place, or says nothing of the attribute. Each of the file's records goes on one element, so that records the model repeats write no more than the file held.
    pub(super) fn put(&mut self, el: &mut El, record: &DataRecord) {
        let Some(markup) = self.0.get_mut(record).and_then(VecDeque::pop_front) else { return };
        for (name, value) in markup.attrs.iter() {
            let shown = markup.unread.iter().find(|(n, _)| &**n == name).map(|(_, shown)| shown);
            match el.attrs.iter_mut().find(|(k, _)| k == name) {
                Some((_, written)) => {
                    if shown.is_some_and(|shown| *written == shown.to_string()) {
                        value.clone_into(written);
                    }
                }
                None => el.attrs.push((name.to_owned(), value.to_owned())),
            }
        }
        if !markup.kept.is_empty() {
            el.children = weave(std::mem::take(&mut el.children), &markup.kept);
        }
    }
}
