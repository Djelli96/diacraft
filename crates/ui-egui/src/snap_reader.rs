//! The first snap of a gesture makes what the rest of its moves ask: the index of the page's shapes (a frame and a box round the paths of each, up to
//! `MAX_INDEXED`) and the set of targets the library is given (every line of every shape, sorted). On a page of thousands of shapes that costs tens of
//! milliseconds and more, which a frame of the window must never wait for. So the window asks this reader for it when a drag begins, **on a thread of its own**,
//! and the first frames of the drag go as the pointer made them (nothing is snapped, nothing is sent with `snap`: the preview is the release) until the
//! answer is there. A drag's own work after that is a query.
//!
//! One thread works through the requests in order and keeps only the newest gesture's of those that wait (as the picture's worker does,
//! `render_worker.rs`; a gesture may ask for two kinds of query, and both are made): two requests for one page never build its targets at once, so the set a gesture asks for is the one the thread left. Where a thread
//! cannot be had (the web) or a test wants the order of events fixed, the same work is done on the calling thread, inside [`SnapReader::submit`]: **there a
//! page of thousands of shapes does freeze the window for the time it takes**, as a picture drawn inline does.
//!
//! What the thread does is [`warm`]: one query, of the kind the drag will ask, at a place nothing is near, whose answer is thrown away. The library's index
//! and target set live on the shared [`SnapPage`] and are keyed as a drag's own queries key them (the shapes that move, whether shapes are read, whether the
//! subject has sides of its own), so the queries that come after find them made.
/// The drawing, the revision and the page a reading is of.
pub type PageKey = (u64, u64, u32);

mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    /// **M15 of the re-review**: requests for one page and revision that differ in the shapes that move are requests of different gestures, and the thread makes the newest only, so a
    /// request it skips is never answered. A request that waits takes the place of the older requests of other shapes in the list of what is asked and not answered; if it did not,
    /// the skipped one would wait for ever and the reader would be busy for ever (the window never at rest). The thread holds the first request; the second (shape 2) and third
    /// (shape 3) of one page and revision queue behind it, and only the third is made.
}
