//! The master window: a master of the drawing, or of a stencil open for editing, opened as a document of its own and put back into its owner by Update (to **-6**, **-11**).
//!
//! **What the window holds** ([`open`]): one page named for the master, whose page sheet, shapes and connects are the master's, with the `ID`s they have in the master, and beside it what the owner
//! holds of styles, themes, colours, faces and settings. It holds no master, no other page and no comment, and is never written to a file.
//!
//! **What an Update does** ([`update`]): worked out first, from a read of the owner, and written in one step. Every shape of the window that is an instance is made plain, the master takes the
//! window's page sheet, shapes and connects, the instances follow the master's shapes ([`refresh`]), the connectors glued to a point the master lost are glued to the whole shape and the ones
//! glued to a point that moved follow it ([`points`]), a member an instance loses is forgotten as a deleted shape is ([`taken`]), and the pages that use the master are worked out again. The work is counted before it is written: an Update past [`UpdateCaps`] is refused in
//! words and nothing is changed.
//!
//! The commands are in `cmd::master_window`: this module is what they ask.

mod open;
mod parts;
mod points;
mod refresh;
mod taken;
mod update;

pub(crate) use open::{WINDOW_PAGE, title_of, window_document};
pub(crate) use parts::listing;
pub(crate) use update::{Done, apply, plain_window, plan};

/// The most instances one Update reaches.
pub(crate) const MAX_UPDATED_INSTANCES: usize = 100_000;

/// The most members one Update adds to instances and takes away from them, all instances together.
pub(crate) const MAX_MEMBER_CHANGES: usize = 1_000_000;

/// How much one Update may change, counted before anything is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UpdateCaps {
    /// The most instances of the master the Update reaches.
    pub instances: usize,
    /// The most members the Update adds to instances and takes away from them.
    pub member_changes: usize,
}

impl Default for UpdateCaps {
    fn default() -> UpdateCaps {
        UpdateCaps { instances: MAX_UPDATED_INSTANCES, member_changes: MAX_MEMBER_CHANGES }
    }
}
