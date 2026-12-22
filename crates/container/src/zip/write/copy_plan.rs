/// How one entry of an archive is copied: its row and its local header as written, where its data ends, the data descriptor its local
/// header announces when that is there in the form announced, and whether the headers are kept byte for byte. [`ArchiveWriter::copy`]
/// follows it and [`copy_account`] counts it, so the two cannot tell different stories.
    /// The length of a data descriptor of the other form than the local header announces, at the end of the data, when bit 3 announces one and
    /// the announced form is not there: bytes the copy leaves out, counted as `descriptor_form`.
}

impl CopyPlan<'_> {
    /// Where the entry's bytes end in the file: after its data, and after the data descriptor its local header announces when that is
    /// there. At most the next local header, or the directory (see [`plan`]).
        self.data_end.saturating_add(self.descriptor)
    }

    /// Where what the copy accounts for ends: [`CopyPlan::end`], or the end of a descriptor of the wrong form, which the account counts under
    /// a reason of its own.
        self.end().max(self.data_end.saturating_add(self.wrong_form))
    }
}

