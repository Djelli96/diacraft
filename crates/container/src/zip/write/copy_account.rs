/// and why. **The copy is the file, byte for byte, exactly when [`CopyAccount::is_exact`]**; when it is not, the fields say why.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CopyAccount {
    /// if it had one, goes with its old headers.
    pub rewritten: usize,
    /// The central directory lists the entries in another order than they lie in the file; the copy's lists them as they lie.
    pub rows_reordered: bool,
    /// Rows the archive's judge did not keep ([`crate::zip::Verdict::Drop`]): a copy of the entries kept has none of them. Their entries'
    /// bytes are among [`Dropped::unannounced`]. None for the plain judge, which keeps every row.
    pub rows_not_kept: usize,
    /// Bytes of the file the copy does not write, by why.
    pub dropped: Dropped,
}

impl CopyAccount {
    /// Nothing is rewritten, reordered or left out: the copy is the file, byte for byte.
    pub fn is_exact(&self) -> bool {
        self.rewritten == 0 && !self.rows_reordered && self.rows_not_kept == 0 && self.dropped.total() == 0
    }
}

