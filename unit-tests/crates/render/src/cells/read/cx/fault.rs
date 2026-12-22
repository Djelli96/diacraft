        match held {
            Holding::Nothing => panic!("a test panic holding nothing"),
            Holding::Skips => {
                let _held = self.skips.borrow_mut();
                panic!("a test panic holding the list of notes")
            }
            Holding::Themed => {
                let _held = self.themed.borrow_mut();
                panic!("a test panic holding the kept theme answers")
            }
            Holding::Eval => {
                let _held = self.ev.borrow_mut();
                panic!("a test panic holding the evaluator")
            }
        }
    }
