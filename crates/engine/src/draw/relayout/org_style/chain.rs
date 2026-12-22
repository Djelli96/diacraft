/// The shapes between a group and a member nested in it ((4)): each ancestor's `ID`, and the sum of their places in the group (each `PinX-LocPinX` and
/// `PinY-LocPinY`), which the member's pose subtracts so that it stands where the group's card says.
#[derive(Clone, Debug, Default)]
}

impl Chain {
    /// What the pose subtracts on an axis: `-(Sheet.<a>!PinX-Sheet.<a>!LocPinX)` for each ancestor.
        self.ids.iter().map(|a| format!("-(Sheet.{a}!{pin}-Sheet.{a}!{loc})")).collect()
    }
}

