//! The window's My Shapes: the files the program gives its session.
//!
//! The desktop gives the folder, the browser its storage, and a window with none keeps My Shapes in memory for its own run.

use std::sync::Arc;

use diacraft_engine::prefs::MyShapesStore;

use crate::DiacraftApp;

impl DiacraftApp {
    /// Gives the window's session the files of My Shapes. A setting of the program: no undo step, and the drawing is not changed.
    #[must_use]
    pub fn with_my_shapes_store(mut self, store: Arc<dyn MyShapesStore>) -> DiacraftApp {
        self.session.set_my_shapes_store(store.clone());
        self.my_shapes = Some(store);
        self
    }
}
