use std::cell::RefCell;

use super::*;

const MANIFEST: &str = "[workspace.package]\nversion = \"0.1.0\"\n";

#[test]
fn setting_the_version_writes_the_manifest_then_the_lock_then_the_stencil_index() {
    let root = std::env::temp_dir().join(format!("xtask-version-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("Cargo.toml"), MANIFEST).unwrap();
    let done = RefCell::new(Vec::new());
    let manifest = || read(&std::fs::read_to_string(root.join("Cargo.toml")).unwrap()).unwrap();
    let step = |word: &'static str| {
        done.borrow_mut().push(format!("{word} at {}", manifest()));
        Ok(())
    };
    set(&root, MANIFEST, "0.2.0", || step("lock"), || step("index")).unwrap();
    assert_eq!(*done.borrow(), ["lock at 0.2.0", "index at 0.2.0"]);
    let why = set(&root, MANIFEST, "0.3.0", || Ok(()), || Err("the generator did not build".into())).unwrap_err();
    assert!(why.contains("the generator did not build") && why.contains("cargo xtask stencils") && why.contains("0.3.0"), "{why}");
    done.borrow_mut().clear();
    assert!(set(&root, MANIFEST, "0.4.0", || Err("no lock".into()), || step("index")).is_err());
    assert!(set(&root, MANIFEST, "nonsense", || step("lock"), || step("index")).is_err());
    assert!(done.borrow().is_empty(), "nothing follows a step that fails: {:?}", done.borrow());
    std::fs::remove_dir_all(&root).unwrap();
}
