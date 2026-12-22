/// What the harness found in one file.
pub struct OracleReport {
    pub sha256: String,
    pub bytes: usize,
    pub source: Option<String>,
    pub category: Option<Category>,
    /// The class word, the kind and the rule behind it when it would not read.
    pub refusal: Option<Refusal>,
    /// What the comparer found, for a file that read.
    pub calc: Option<Summary>,
    /// Whether the salted control passed on this run. A score is given only when it did.
    pub control_passed: bool,
}

impl OracleReport {
    pub fn to_json(&self) -> &Json {
        &self.json
    }

    /// Whether the real-file salt of this file found nothing (a file that did not read has none to find).
    pub fn salt_passed(&self) -> bool {
        self.calc.as_ref().is_none_or(Summary::salt_passed)
    }

    /// Cells that agreed over cells compared, or `None` when nothing was compared, the control failed, or a salted cell of this file agreed.
    pub fn score(&self) -> Option<f64> {
        if !self.control_passed || !self.salt_passed() {
            return None;
        }
        self.calc.as_ref().and_then(Summary::score)
    }
}

