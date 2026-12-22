pub struct Preview {
    pub employees: usize,
    pub pages: usize,
    pub missing: usize,
    pub unreachable: usize,
}

impl Preview {
    pub fn needs_decision(&self) -> bool {
        self.missing != 0 || self.unreachable != 0
    }
}

