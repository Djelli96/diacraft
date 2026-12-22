/// low): the process's resident memory (`RssAnon`) taken page after page, nine pages of 10,000 shapes in one process, the first page's growth of the heap left out
/// (`reads.rs`: `measure_what_a_kept_read_holds`, run with `--ignored --nocapture`). **An object costs 667 to 727 bytes for upright shapes and 1,387 to 1,433 for turned ones** once
/// the first query has made the library's own indexes of its lines (the library holds 122 bytes of it as built, `measure_what_the_library_holds_for_each_part`); the report does not
/// say which are turned, so every object is priced at the dearer, with 12 percent over. A point is 43 bytes as built and a line 65, priced at 160 and 240 (several times the
/// built figure, for the indexes a query makes of them: the adapter gives a page's lines a handful of guides and margins, and points only for a shape whose corners are no
/// rectangle). The adapter makes no path, and a path is priced as it was (a guess); each price is pinned by a test.
pub(super) const BYTES_PER_OBJECT: usize = 1_600;
/// The target set a page last built, and what it was built for.
#[derive(Default)]
        self.builds.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// What the held target set takes in memory, in bytes, **estimated** from the library's count of what it holds (objects, lines, points, paths and their elements) at the
    /// prices below ([`price`]).
impl std::fmt::Debug for TargetsCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TargetsCache")
    }
}

    let n = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    let elements = usize::try_from(report.path_elements).unwrap_or(usize::MAX);
    n(report.objects)
        .saturating_mul(BYTES_PER_OBJECT)
        .saturating_add(n(report.points).saturating_mul(BYTES_PER_POINT))
        .saturating_add(n(report.lines).saturating_mul(BYTES_PER_LINE))
        .saturating_add(n(report.paths).saturating_mul(BYTES_PER_PATH))
        .saturating_add(elements.saturating_mul(BYTES_PER_PATH_ELEMENT))
}

