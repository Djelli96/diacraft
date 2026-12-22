//! The pointer events a finger's gesture is made into, one list for each frame, so that the drawing's own mouse code does what a finger asks.
//!
//! A frame at a time, as a hand makes them: the pointer is over a thing before it presses, it moves before it lets go, and a right click is a press and a
//! release of the secondary button. A drag of the finger moves the pointer as far as the finger moves, from where it pressed (which is where the thing a
//! finger took hold of is, not where the finger is).

use egui::{Event, Modifiers, PointerButton, Pos2, Vec2};

use super::TouchState;

/// The most frames of pointer events waiting at once: a finger that moves faster than the window draws only makes the last move wait.
const MOST_FRAMES: usize = 64;

/// What the one finger's drag is.
#[derive(Clone, Copy, Debug)]
pub(super) enum Drag {
    /// The page moves with the finger, which was last at `last`.
    Pan { last: Pos2 },
    /// The primary button is down and the pointer is `offset` from the finger.
    Mouse { offset: Vec2, at: Pos2 },
    /// The list of masters scrolls with the finger, from where it was when the finger came down at height `start`.
    Scroll { start: f32, offset: f32 },
}

impl TouchState {
    fn frame(&mut self, events: Vec<Event>) {
        if self.mouse.len() < MOST_FRAMES {
            self.mouse.push_back(events);
        }
    }

    /// The pointer goes to `at` and presses `button` there.
    pub(super) fn press(&mut self, at: Pos2, button: PointerButton) {
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![button_event(at, button, true)]);
    }

    /// The pointer moves to `at`: a move not yet given is replaced.
    pub(super) fn move_to(&mut self, at: Pos2) {
        let moved = Event::PointerMoved(at);
        match self.mouse.back_mut() {
            Some(last) if matches!(last.as_slice(), [Event::PointerMoved(_)]) => *last = vec![moved],
            _ => self.frame(vec![moved]),
        }
    }

    /// The pointer goes to `at`, lets `button` go there and leaves the window.
    pub(super) fn release(&mut self, at: Pos2, button: PointerButton) {
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![button_event(at, button, false)]);
        self.frame(vec![Event::PointerGone]);
    }

    /// A click of `button` at `at`.
    pub(super) fn click(&mut self, at: Pos2, button: PointerButton) {
        self.press(at, button);
        self.release(at, button);
    }

    /// Calls off the button that is down, at `at`: what was not yet given is dropped.
    pub(super) fn let_go(&mut self, at: Pos2) {
        self.mouse.clear();
        self.release(at, PointerButton::Primary);
    }
}

fn button_event(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE }
}
