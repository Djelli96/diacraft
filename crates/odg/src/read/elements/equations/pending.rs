/// An operator on the stack the formula is read with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    Neg,
    Add,
    Sub,
    Mul,
    Div,
    /// The mark of an open frame: operators above it belong to the argument being read.
    Mark,
}

impl Pending {
        match self {
            Pending::Mark => 0,
            Pending::Add | Pending::Sub => 1,
            Pending::Mul | Pending::Div => 2,
            Pending::Neg => 3,
        }
    }

        Some(match self {
            Pending::Neg => Op::Neg,
            Pending::Add => Op::Add,
            Pending::Sub => Op::Sub,
            Pending::Mul => Op::Mul,
            Pending::Div => Op::Div,
            Pending::Mark => return None,
        })
    }
}

