use crate::draw::Problem;
#[derive(Debug)]
struct Live {
    limit: u64,
    current: Document,
    snapshots: Vec<Document>,
    /// A fast upper estimate of the live versions. Only a count of distinct allocations can refuse a charge.
    model: u64,
    exact: bool,
    scratch: u64,
    refused: bool,
    #[cfg(test)]
    measured: Option<Peaks>,
#[cfg(test)]
impl Live {
    fn admitted_scratch(&mut self, additional: u64) -> Option<u64> {
        let (scratch, model_limit) = scratch_room(self.limit, self.scratch, additional)?;
        #[cfg(test)]
        if let Some(peaks) = &mut self.measured {
            let exact = held_bytes_of(self.snapshots.iter().chain([&self.current]), u64::MAX);
            assert!(self.model >= exact, "model estimate {} below the distinct live allocations {exact}", self.model);
            if self.snapshots.is_empty() {
        }
    fn observe(&mut self, doc: &Document) {
            Arc::new(Self(Mutex::new(Live {
                limit,
                current: doc.clone(),
                snapshots: Vec::new(),
                model,
                exact: true,
                scratch: 0,
                refused: false,
                #[cfg(test)]
                measured: None,
            })))

    #[cfg(test)]
    pub(crate) fn measure(doc: &mut Document, report: &diacraft_mxfile::Report) -> (super::Finished, Peaks) {
        let room = Self::new(doc, u64::MAX).unwrap();
        room.lock().measured = Some(Peaks::default());
        let finished = room.enter(|| super::finish(doc, report));
        assert!(room.accepted(doc));
        let live = room.lock();
        assert_eq!(live.scratch, 0);
        (finished, live.measured.unwrap())
    }
/// The route keeps this prior version alive until its guard is dropped. Register its allocations once even when nested routes share them.
pub(crate) struct Snapshot(Arc<Room>);

#[cfg(test)]
mod tests {
}

#[cfg(kani)]
mod kani_proofs {
}
