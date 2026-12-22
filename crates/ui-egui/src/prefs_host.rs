//! **One store, behind the engine's [`Profile`].** The window holds a `Profile<WindowPrefs>`: on the desktop craft-settings keeps `config.toml` in the platform's config
//! folder, in the browser the same text is a `localStorage` key behind a [`PrefsHost`] (`apps/diacraft-web/src/web_prefs.rs`), and in a test it is in memory (`Profile::in_memory`);
//! the rest of the window is the same code on all three. The window saves what changed after a quiet period (the engine's `tick`, once a frame, which also asks for the frame
//! that saves an idle window) and when it closes. A program that drives the window changes the same settings through the engine's commands and the profile's `update`,
//! each change named.
//!
//! **Room for the other designs' keys.** [`WindowPrefs`] holds the engine's sections (`[proofing]`, `[autocorrect]`, `[language]`: the command line and the MCP server read the
//! same ones) and the window's own, which are fields of [`InterfacePrefs`] (`[interface]`) and of sections beside it: CPDOUBLE's minimum distance is one
//! (`connection_min_gap`), the Shapes window's tips another (`shapes_window_tips`), the number of recent drawings a third (`recent_count`), whether the start shows Home a fourth (`new_screen_on_launch`), the key that shows KeyTips on a Mac a fifth (`mac_keytips`), the parts the status bar shows a table of them (`[interface.status_bar]`, `status_menu.rs`), the version last started a seventh (`last_seen_version`, `help/update.rs`), Run in developer mode an eighth (`developer_mode`) and the files the Data Selector offers again a ninth (`data_files`, `data_file.rs`). The window's words are in `language` and a print writes its dates by `region` (`i18n.rs`). The other tip and search settings (`screentip_style`, `other_tips`,
//! `tip_keys`, `collapse_search`, `recent_search`) each add their fields there, with `#[serde(default)]` and a default, and change nothing in the
//! store. A key a build does not know stays in the file.

use diacraft_engine::doc::lang;
use diacraft_engine::draw::conn_points::{DEFAULT_MIN_GAP, MAX_MIN_GAP, MIN_MIN_GAP};
use diacraft_engine::prefs::{EnginePrefs, Prefs, SCHEMA_VERSION, Settings};
use diacraft_engine::proof::{ProofingSetup, installed_packs_dir};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::external_data::DataDock;
use crate::help::ScreenTipStyle;
use crate::i18n::{RegionalFormat, names_a_language};
use crate::measure::length_text;
use crate::ribbon::keytips::MacKeyTips;
/// The minutes between recovery copies at first (File, Options, Save; lists AutoRecover's census value, every 10 minutes).
pub const DEFAULT_RECOVERY_MINUTES: u16 = 10;
pub const MOST_RECOVERY_MINUTES: u16 = 120;

/// `[interface]`: the settings of the window that are not the engine's. Fields are added here by the designs that need them (see the module).
    /// [`crate::recent_menu::MOST_RECENT_COUNT`]; 0 keeps none, and the favourites stay. A file that has none reads the default, 50.
    /// Show KeyTips with, on a Mac (File, Options, Advanced; `window.macKeyTips`; keyboard shortcuts): `off`, `option` or `shift_option`. A file that
    /// unsaved changes, 0 to [`MOST_RECOVERY_MINUTES`]; 0 writes none (the Save page's box is clear). A file that has none reads the default, ten. The browser writes none.
    pub status_bar: crate::status_menu::StatusBarPrefs,
    /// The files the Data Selector and Quick Import offer again from the arrow of their path box (`data_file.rs`): the files imported before, newest first, at most ten, as typed
    /// the default, off. Read and written through [`DiacraftApp::search_collapsed`] and [`DiacraftApp::set_search_collapsed`].
    /// default, off. Read and written through [`DiacraftApp::developer_mode`] and [`DiacraftApp::set_developer_mode`].
    pub developer_mode: bool,
}

            recent_count: crate::recent_menu::DEFAULT_RECENT_COUNT,
            status_bar: crate::status_menu::StatusBarPrefs::default(),
    fn bring_into_range(&mut self) -> Vec<String> {
        let most = crate::recent_menu::MOST_RECENT_COUNT;
        let files = crate::data_file::tidy_files(&self.data_files);
                crate::data_file::MOST_RECENT
impl DiacraftApp {
    /// Gives the window its settings: it saves what changes, and when it closes. The program that opens the profile tells the person what its [`Report`] says
        self.ui.data.recent = crate::data_file::Recent::from_stored(&profile.get().interface.data_files);
    pub fn search_collapsed(&self) -> bool {
    pub fn set_developer_mode(&mut self, on: bool) {
#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::sync::Arc;

    use diacraft_engine::Session;
    #[test]
}
