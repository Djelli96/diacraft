//! The windows that can float and the memory of where each stood: the Shapes window and the task panes.

use egui::{Pos2, Rect, Vec2, vec2};

use super::Place;
use crate::panes::Pane;
use crate::stencils::metrics::MIN_WIDTH;

/// A window that can float over the drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    /// The Shapes window.
    Shapes,
    /// A task pane.
    Pane(Pane),
}

/// The narrowest and the lowest a floating pane is made, in points.
const PANE_LEAST: Vec2 = vec2(200.0, 120.0);
/// The lowest a floating Shapes window is made, in points.
const SHAPES_LEAST_HEIGHT: f32 = 200.0;
/// The width and the greatest height of a window that floats before it was ever seen docked.
const DEFAULT_WIDTH: f32 = 280.0;
const MOST_HEIGHT: f32 = 600.0;

impl Window {
    /// The word the window's commands and the window state call it.
    pub fn word(self) -> &'static str {
        match self {
            Window::Shapes => "shapes",
            Window::Pane(pane) => pane.word(),
        }
    }

    /// The window's title.
    pub fn title(self) -> &'static str {
        match self {
            Window::Shapes => "Shapes",
            Window::Pane(pane) => pane.title(),
        }
    }

    /// The window that is called `name`, by its word or its title, in any case.
    pub fn from_name(name: &str) -> Option<Window> {
        let name = name.trim();
        if name.eq_ignore_ascii_case("shapes") { Some(Window::Shapes) } else { Pane::from_name(name).map(Window::Pane) }
    }

    /// Whether the window can float. The Help pane lays itself out over dialogs and stays docked.
    pub fn can_float(self) -> bool {
        !matches!(self, Window::Pane(Pane::Help))
    }

    /// The least size a floating window is made.
    pub fn least(self) -> Vec2 {
        match self {
            Window::Shapes => vec2(MIN_WIDTH, SHAPES_LEAST_HEIGHT),
            Window::Pane(_) => PANE_LEAST,
        }
    }

    /// The size the window floats at when it has never been seen docked or floating: as wide as a dock, and as high as the drawing area `canvas` less a margin, at most
    /// [`MOST_HEIGHT`].
    pub fn default_size(self, canvas: Option<Rect>) -> Vec2 {
        let least = self.least();
        let high = canvas.map_or(MOST_HEIGHT, |c| c.height() - 48.0);
        vec2(DEFAULT_WIDTH.max(least.x), high.min(MOST_HEIGHT).max(least.y))
    }
}

/// What the program remembers of its floating windows, for the running program: which float and where, where each last stood, which were closed while floating, and
/// the size each had docked. Never more than one entry for each [`Window`].
#[derive(Debug, Default)]
pub struct Floats {
    /// The windows over the drawing.
    list: Vec<(Window, Place)>,
    /// Where each window last floated: a window floated again, or opened again after it was closed while floating, stands there.
    kept: Vec<(Window, Place)>,
    /// The windows closed while they floated: opened again, they float.
    reopen: Vec<Window>,
    /// The size each window had in its dock in the last frame: a window that floats from its dock has it.
    docked: Vec<(Window, Vec2)>,
    /// A drag of a title: the window, and where the pointer took hold of it, from the window's corner.
    pub(crate) grab: Option<(Window, Vec2)>,
}

/// `entry` put in `list` in place of the one for the same window, or at the end.
fn put<T>(list: &mut Vec<(Window, T)>, window: Window, entry: T) {
    match list.iter_mut().find(|(w, _)| *w == window) {
        Some(slot) => slot.1 = entry,
        None => list.push((window, entry)),
    }
}

impl Floats {
    /// Where `window` floats; `None` while it does not.
    pub fn place(&self, window: Window) -> Option<Place> {
        self.list.iter().find(|(w, _)| *w == window).map(|(_, place)| *place)
    }

    /// Whether `window` floats.
    pub fn is_floating(&self, window: Window) -> bool {
        self.place(window).is_some()
    }

    /// The windows that float, with their places.
    pub fn iter(&self) -> impl Iterator<Item = (Window, Place)> + '_ {
        self.list.iter().copied()
    }

    /// How many windows float.
    pub fn count(&self) -> usize {
        self.list.len()
    }

    /// Floats `window` at `place`, which is then where it stands the next time it floats.
    pub fn set(&mut self, window: Window, place: Place) {
        put(&mut self.list, window, place);
        put(&mut self.kept, window, place);
        self.reopen.retain(|w| *w != window);
    }

    /// Moves the corner of a window that floats; nothing for one that does not.
    pub fn move_to(&mut self, window: Window, pos: Pos2) {
        if let Some(place) = self.place(window) {
            self.set(window, Place { pos, ..place });
        }
    }

    /// Docks `window`: it floats no more, and does not float again by itself. → whether it floated.
    pub fn dock(&mut self, window: Window) -> bool {
        let before = self.list.len();
        self.list.retain(|(w, _)| *w != window);
        self.reopen.retain(|w| *w != window);
        self.list.len() != before
    }

    /// Closes `window` the way a close button does: one that floated comes back floating when it opens again. → whether it floated.
    pub fn close(&mut self, window: Window) -> bool {
        let floated = self.dock(window);
        if floated {
            self.reopen.push(window);
        }
        floated
    }

    /// The place of a window that was closed while it floated and is opened now: it is taken from the list of those that float again.
    pub fn take_reopen(&mut self, window: Window) -> Option<Place> {
        let at = self.reopen.iter().position(|w| *w == window)?;
        self.reopen.remove(at);
        self.kept(window)
    }

    /// Where `window` last floated.
    pub fn kept(&self, window: Window) -> Option<Place> {
        self.kept.iter().find(|(w, _)| *w == window).map(|(_, place)| *place)
    }

    /// Notes the size `window` has in its dock.
    pub fn note_docked(&mut self, window: Window, size: Vec2) {
        put(&mut self.docked, window, size);
    }

    /// The size `window` had in its dock in the last frame.
    pub fn docked_size(&self, window: Window) -> Option<Vec2> {
        self.docked.iter().find(|(w, _)| *w == window).map(|(_, size)| *size)
    }

    /// Whether a floating window stands over `at`: what is let go there goes to the window and not to the drawing under it.
    pub fn covers(&self, at: Pos2) -> bool {
        self.list.iter().any(|(_, place)| place.rect().contains(at))
    }
}
