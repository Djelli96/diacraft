//! The folder of the dictionaries a person adds, with a probe of the test's own: no file system, no environment.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use craft_settings::{Location, Probe};

use super::dictionaries_dir;
use crate::disk::{NO_PREFS, location_for};

fn probe(env: &[(&str, &str)]) -> Probe {
    let env: HashMap<String, OsString> = env.iter().map(|(k, v)| ((*k).to_owned(), OsString::from(v))).collect();
    Probe { env: Box::new(move |key: &str| env.get(key).cloned()), platform_config_dir: Some(PathBuf::from("/home/u/.config")), ..Probe::default() }
}

fn dir(env: &[(&str, &str)]) -> Option<PathBuf> {
    let probe = probe(env);
    let location = location_for(&|key| (probe.env)(key));
    dictionaries_dir(&location, &probe, Some(Path::new("/home/u/.local/share/diacraft")))
}

#[test]
fn a_run_on_the_platforms_folders_keeps_them_in_the_data_folder() {
    assert_eq!(dir(&[]), Some(PathBuf::from("/home/u/.local/share/diacraft/dictionaries")));
}

#[test]
fn a_named_settings_folder_holds_them_beside_the_settings() {
    assert_eq!(dir(&[("DIACRAFT_CONFIG_DIR", "/tmp/c")]), Some(PathBuf::from("/tmp/c/dictionaries")));
}

#[test]
fn a_run_that_keeps_nothing_has_none() {
    assert_eq!(dir(&[(NO_PREFS, "1")]), None);
    assert_eq!(dir(&[("DIACRAFT_CONFIG_DIR", "")]), None);
    assert_eq!(dictionaries_dir(&Location::Memory, &probe(&[]), Some(Path::new("/d"))), None);
}

#[test]
fn a_platform_that_names_no_data_folder_has_none() {
    let probe = probe(&[]);
    assert_eq!(dictionaries_dir(&Location::Auto, &probe, None), None);
    assert_eq!(dictionaries_dir(&Location::Auto, &probe, Some(Path::new("relative"))), None);
}
