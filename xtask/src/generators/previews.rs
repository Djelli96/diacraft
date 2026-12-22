
use std::path::Path;

const USAGE: &str = "usage: cargo xtask previews [--check]";
/// The generator's package.
const GENERATOR: &str = "diacraft-stencil-gen";
/// The recipes, from the repository root: beside the template catalogue.
pub const RECIPES: &str = "crates/engine/src/template/previews.txt";
/// The folder of the pictures, from the repository root.
pub const PICTURES: &str = "crates/ui-egui/previews";
/// The table the window reads the pictures from, from the repository root.

/// What the arguments ask for.
#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    Check,
}

/// The mode the arguments name.
pub fn parse(args: &[&str]) -> Result<Mode, String> {
    match args {
        [] => Ok(Mode::Write),
        ["--check"] => Ok(Mode::Check),
        _ => Err(USAGE.into()),
    }
}

/// The arguments the generator is run with for `mode`, the repository at `root`.
pub fn generator_args(root: &Path, mode: &Mode) -> Vec<String> {
    let at = |rel: &str| root.join(rel).display().to_string();
    let folder = match mode {
        Mode::Write => "--out",
        Mode::Check => "--check",
    };
    ["previews", "--recipes", &at(RECIPES), folder, &at(PICTURES), "--table", &at(TABLE)].iter().map(|s| (*s).to_owned()).collect()
}

pub fn run(args: &[&str]) -> Result<(), String> {
    let mode = parse(args)?;
    let mut command = crate::cargo();
    command.args(["run", "--locked", "-p", GENERATOR, "--"]).args(generator_args(&crate::root(), &mode)).env_remove("CRAFT_FONTS_DIR");
    let what = match mode {
        Mode::Write => format!("cargo run -p {GENERATOR} -- previews (writes {PICTURES} and {TABLE})"),
        Mode::Check => format!("cargo run -p {GENERATOR} -- previews --check {PICTURES}"),
    };
    crate::run(command, &what)
}

#[cfg(test)]
