use super::LineEnd;

/// The most a line-end number is, before the custom end: the 45 numbered ends run 0 to 45.
const MAX_NUMBERED_END: u8 = 45;

impl LineEnd {
    /// Whether the end is in the set a catalogue master may hold: a number gives, a formula whose value is one, or a master of ours (the custom number).
    pub(crate) fn is_known(&self) -> bool {
        self.number() <= MAX_NUMBERED_END || matches!(self, LineEnd::Master { .. })
    }
}

#[test]
fn an_end_is_known_by_its_number_or_by_the_master_that_draws_it() {
    let formula = LineEnd::Formula { formula: "IF(Prop.Kind=\"A\",28,30)", value: 28 };
    let custom = LineEnd::Master { id: "line-end.filled-diamond", name: "Filled Diamond" };
    assert!(custom.is_known() && formula.is_known() && LineEnd::Number(45).is_known() && !LineEnd::Number(46).is_known());
}
