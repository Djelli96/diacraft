#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deletable {
    /// The shapes named that go, in the order named.
    pub named: Vec<u32>,
    /// The shapes that go that were not named and that a container or a list that stays gave up, with what those hold: one kept by its own `LockDelete`, and
    pub given_up: Vec<u32>,
    /// The shapes that go that were not named because a container or a list that goes holds them, at any depth, with the frames of `frames` and what they hold.
    pub held: Vec<u32>,
    /// the frame and the phases would be lost.
    pub frames: Vec<u32>,
    /// The shapes passed over: the ones named that the locks keep, and the shapes a container or a list holds that their own locks keep, whether or not anybody named them.
    pub passed: Vec<Passed>,
    /// other case, where nothing is selected after beyond what the person had selected and the locks kept.
    pub select_after: Vec<u32>,
}

impl Deletable {
    /// **Every shape that goes, exactly**: the ones named, the ones given up and the ones held. A delete takes these and nothing else, and a cut takes these off the page. Nobody
    /// asks the container module again what they hold: that would take a locked member along.
    pub fn taken(&self) -> Vec<u32> {
        self.named.iter().chain(&self.given_up).chain(&self.held).copied().collect()
    }
}

