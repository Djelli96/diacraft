/// The most bytes of font files a database holds in memory at once, whole, for faces it draws with. A file that would take it past
/// this is not loaded and the face is skipped; the text it would have drawn falls to another face.
pub(crate) const MAX_HELD_BYTES: u64 = 1 << 30;
/// The most bytes of `cmap` tables read in a database's life, to find which face has a character.
pub(crate) const MAX_INDEX_BYTES: u64 = 512 << 20;
/// The most ranges of code points a database keeps from all the `cmap` tables it has read (32 MiB of them): a hostile `cmap` can make
/// a few bytes into many ranges, and what is kept must be bounded by more than what is read.
pub(crate) const MAX_INDEX_RANGES: u64 = 4 << 20;

/// The two counters that bound what one database keeps, shared by all its entries.
#[derive(Debug)]
pub(crate) struct Budgets {
}

impl Budgets {
    /// Add `n` to `counter` if the total stays within `cap`.
        let mut now = counter.load(Ordering::Relaxed);
        loop {
            let Some(next) = now.checked_add(n).filter(|t| *t <= cap) else { return false };
            match counter.compare_exchange_weak(now, next, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => return true,
                Err(seen) => now = seen,
            }
        }
    }

    /// Keep `n` more ranges, if that stays within [`MAX_INDEX_RANGES`].
        Budgets::take(&self.ranges, self.ranges_cap, n)
    }

    #[cfg(not(target_arch = "wasm32"))]
        let mut now = counter.load(Ordering::Relaxed);
        while let Err(seen) = counter.compare_exchange_weak(now, now.saturating_sub(n), Ordering::Relaxed, Ordering::Relaxed) {
            now = seen;
        }
    }
}

impl Budgets {
    pub fn with_caps(held_cap: u64, index_cap: u64) -> Budgets {
        Budgets { held: AtomicU64::new(0), index: AtomicU64::new(0), ranges: AtomicU64::new(0), ranges_cap: MAX_INDEX_RANGES, held_cap, index_cap }
    }

    /// Bytes of whole font files held so far.
    pub fn held(&self) -> u64 {
        self.held.load(Ordering::Relaxed)
    }

    /// Bytes of `cmap` tables read so far.
    pub fn indexed(&self) -> u64 {
        self.index.load(Ordering::Relaxed)
    }
}

impl Default for Budgets {
    fn default() -> Budgets {
        Budgets::with_caps(MAX_HELD_BYTES, MAX_INDEX_BYTES)
    }
