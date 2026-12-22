//! The keyboard in the strip: Tab and Shift+Tab enter and leave it, the arrow keys move between controls.

use egui::{Key, Rect};

/// A way an arrow key goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Left,
    Right,
    Up,
    Down,
}

impl Way {
    /// The way an arrow key goes; `None` for any other key.
    pub(super) fn of(key: Key) -> Option<Way> {
        match key {
            Key::ArrowLeft => Some(Way::Left),
            Key::ArrowRight => Some(Way::Right),
            Key::ArrowUp => Some(Way::Up),
            Key::ArrowDown => Some(Way::Down),
            _ => None,
        }
    }
}

/// How much of one interval of `a` lies in `b`: below zero or zero when they only meet.
fn overlap(a: (f32, f32), b: (f32, f32)) -> f32 {
    a.1.min(b.1) - a.0.max(b.0)
}

/// The control the arrow key `way` goes to from control `from` of `rects` (the controls' places, in the strip's order): the nearest one that way in the same band for Left and Right (Styles
/// stands in both bands), and for Up and Down the one in another band whose middle is nearest across. `None` where there is none.
pub(super) fn step(rects: &[Rect], from: usize, way: Way) -> Option<usize> {
    let here = *rects.get(from)?;
    let beside = |other: &Rect| overlap((here.top(), here.bottom()), (other.top(), other.bottom())) > 0.0;
    let others = rects.iter().enumerate().filter(|(at, _)| *at != from);
    let across =
        |a: &(usize, &Rect), b: &(usize, &Rect)| (here.center().x - a.1.center().x).abs().total_cmp(&(here.center().x - b.1.center().x).abs());
    let found = match way {
        Way::Right => others
            .filter(|(_, r)| beside(r) && r.left() >= here.right())
            .min_by(|a, b| a.1.left().total_cmp(&b.1.left()).then(a.1.top().total_cmp(&b.1.top()))),
        Way::Left => others
            .filter(|(_, r)| beside(r) && r.right() <= here.left())
            .max_by(|a, b| a.1.right().total_cmp(&b.1.right()).then(b.1.top().total_cmp(&a.1.top()))),
        Way::Down => others.filter(|(_, r)| r.top() >= here.bottom()).min_by(across),
        Way::Up => others.filter(|(_, r)| r.bottom() <= here.top()).min_by(across),
    };
    found.map(|(at, _)| at)
}

/// The control Tab goes to from `from` among `count` controls in reading order, or `None` past the last (Tab leaves the strip). From none (the focus is not in the strip) it is the first.
pub(super) fn tab(count: usize, from: Option<usize>, back: bool) -> Option<usize> {
    match (from, back) {
        (None, false) => (count > 0).then_some(0),
        (None, true) => count.checked_sub(1),
        (Some(at), false) => (at + 1 < count).then_some(at + 1),
        (Some(at), true) => at.checked_sub(1),
    }
}
