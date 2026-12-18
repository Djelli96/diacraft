//! The language packs of a real build, read by the same code a program reads them with. The test is ignored: it needs the folder the packs were laid out in
//! (`bash packaging/language-packs.sh fetch FOLDER`), named by `DIACRAFT_LANGUAGE_PACKS_DIR`. Run it with `--run-ignored all`.

use std::path::PathBuf;

use diacraft_proof::{Load, Source, Sources, State};

use crate::support::{held, tag};

const TABLE: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../packaging/language-packs.txt"));

/// The locales of the table.
fn locales() -> Vec<&'static str> {
    TABLE.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(|l| l.split('\t').next()).collect()
}

/// Every pack of the table gives its language a dictionary from the shipped folder. A locale whose language is served by another pack of the same language (the
/// engine's own choice of a regional dictionary) is printed, so that the report names it.
#[test]
#[ignore = "needs the laid-out language packs in DIACRAFT_LANGUAGE_PACKS_DIR"]
fn every_pack_of_the_table_is_read_from_the_folder() {
    let folder = PathBuf::from(std::env::var_os("DIACRAFT_LANGUAGE_PACKS_DIR").expect("DIACRAFT_LANGUAGE_PACKS_DIR names the folder of packs"));
    let _held = held();
    let sources = Sources::new(Load::Now);
    sources.set_folders(None, Some(folder.clone()));
    let mut not_their_own = Vec::new();
    for locale in locales() {
        let state = sources.load_now(&tag(locale));
        let State::Ready(Source::Shipped(dic)) = &state else {
            panic!("{locale}: {state:?}, {:?}", sources.load_error(&tag(locale)));
        };
        let pack = dic.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or_default();
        if pack != locale {
            not_their_own.push(format!("{locale} reads {pack}"));
        }
    }
    println!("packs not read by their own locale: {not_their_own:?}");
    sources.set_folders(None, None);
}
