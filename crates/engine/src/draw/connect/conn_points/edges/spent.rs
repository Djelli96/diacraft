#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spent {
    Rows,
    Steps,
    Work,
    ArcCalls,
}

impl Spent {
    /// What the call ran out of, in words.
    pub fn words(self) -> String {
        match self {
            Spent::Rows => format!("the call has read the most rows of outline it may ({MAX_OUTLINE_ROWS}): ask for fewer shapes"),
            Spent::Steps => format!("the call has drawn the most steps of outline it may ({MAX_OUTLINE_STEPS}): ask for fewer shapes"),
            Spent::Work => format!("the call has spent the most spline work on outlines it may ({MAX_OUTLINE_WORK}): ask for fewer shapes"),
            Spent::ArcCalls => {
                format!("the call has made the most arc length and nearest place calls on outlines it may ({MAX_ARC_CALLS}): ask for fewer shapes")
            }
        }
    }
}

