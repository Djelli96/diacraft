/// A budget of steps, charged before the work is done. Clones share what is left.
#[derive(Clone, Debug)]
    left: Rc<Counter<usize>>,
}

impl Work {
    /// The budget of the edit that is running, or a new one of [`MAX_WORK`] steps.
        let shared = EDIT.with(|edit| edit.borrow().clone());
        Work { left: shared.unwrap_or_else(|| Rc::new(Counter::new(MAX_WORK))) }
    }

    /// Charges `n` steps. A budget that cannot pay is spent for good: every later charge is refused too.
        match self.left.get().checked_sub(n) {
            Some(left) => {
                self.left.set(left);
                Ok(())
            }
            None => {
                self.left.set(0);
                Err(Problem::failed(format!(
                    "the containers of the page need more than {MAX_WORK} steps of work in one command: use fewer shapes or fewer containers"
                )))
            }
        }
    }
