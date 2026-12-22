//! Counts of the work the writer does on a package of many parts, and the reader does to hold the parts the model has no field for, for the
//! tests that hold a cost to a count: a count does not move with the load on the machine, as a time does, and a ratio of two timings (a save that keeps a macro
//! project against one that drops it) is a measure of the machine as much as of the code.
//!
//! Compiled only with the `test-support` feature, which this crate's own tests turn on; shipped code carries no counter, and the calls that bump
//! one compile to nothing. The counts are of the calling thread, and the writer works on the thread that calls it.


/// Shipped code never waits for the work ahead: a part no thread has begun is parsed by the read.
/// not parse (a macro project, an object, a part of DiaCraft's) is seen to cost none.
pub(crate) fn parse(bytes: &[u8], limits: &diacraft_container::XmlLimits) -> Result<diacraft_container::xml::El, diacraft_container::XmlError> {
    let mut work = diacraft_container::Work::default();
    let out = diacraft_container::xml::parse_counted(bytes, limits, &mut work);
    xml_events(work.xml_events);
    out
}
