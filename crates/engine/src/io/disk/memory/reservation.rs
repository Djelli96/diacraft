/// ([`diacraft_vsdx::cost::GROWTH_BYTES`], 64 MiB) and 128 MiB for the file, the package and the model.
pub const SLICE_BYTES: u64 = diacraft_vsdx::cost::GROWTH_BYTES + (128 << 20);

impl Reservation {
    fn taken(ledger: Handle, taken: Taken) -> Reservation {
        Reservation { hold: Hold { ledger, kind: taken.kind, bytes: Mutex::new(taken.bytes) }, beside: taken.beside, beside_reads: taken.reads }
    }

        let ledger = ledger.into();
        let taken = ledger.reserve(budget, wait, 0);
        Reservation::taken(ledger, taken)
    }

        let ledger = ledger.into();
        let taken = ledger.reserve(budget, Duration::ZERO, SLICE_BYTES);
        Reservation::taken(ledger, taken)
    }

    /// What was reserved: the memory the read may use, the file it holds included.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.hold.bytes()
    }

    /// What the process held, beside this reservation, when it was made.
    #[must_use]
    pub fn beside(&self) -> u64 {
        self.beside
    }

    /// The part of [`Reservation::beside`] that reads which were running had reserved: a refusal says that a file is being read, and to wait for it.
    #[must_use]
    pub fn beside_reads(&self) -> u64 {
        self.beside_reads
    }

    /// The limits of the read: the reader's own, with the memory it may use what was reserved.
    #[must_use]
    pub fn limits(&self) -> diacraft_vsdx::Limits {
        diacraft_vsdx::Limits { max_memory: self.bytes(), ..diacraft_vsdx::Limits::default() }
    }
}

#[cfg(test)]
