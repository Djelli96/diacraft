//! At the command line: `convert` and `export` open an SVG or an SVGZ as `file.open` does, as a new drawing holding it as one picture. The files are built in code by
//! `diacraft_testkit::picture`.

use diacraft_engine::Session;
use diacraft_testkit::picture::{SVG_SHAPES, gzip};
use serde_json::json;

use crate::{TempDir, cli, json_lines, s, text};

#[test]
fn convert_of_an_svg_or_an_svgz_writes_a_drawing_holding_it_as_one_picture() {
    let dir = TempDir::new("svg-conv");
    let plain = dir.write("logo.svg", SVG_SHAPES);
    let packed = dir.write("packed.svgz", &gzip(SVG_SHAPES));
    for (input, out, format) in [(&plain, "logo.diacraft", "diacraft"), (&packed, "logo.vsdx", "vsdx"), (&plain, "logo.odg", "odg")] {
        let path = dir.path(out);
        let run = cli(&["convert", s(input), "--out", s(&path)], None);
        assert!(run.status.success(), "{out}: {}", text(&run.stderr));
        let line = json_lines(&run.stdout).remove(0);
        assert_eq!((line["in"].clone(), line["format"].clone()), (json!("svg"), json!(format)), "{out}: {line}");
        let mut session = Session::new();
        session.execute("file.open", &json!({ "path": path })).unwrap();
        let shapes = session.document().and_then(|doc| doc.pages.iter().next()).map(|page| page.shapes.len());
        assert_eq!(shapes, Some(1), "{out}");
    }
}

#[test]
fn export_and_convert_to_a_picture_draw_an_svg_through_its_stand_in() {
    let dir = TempDir::new("svg-export");
    let input = dir.write("logo.svg", SVG_SHAPES);
    // A drawing of nothing draws through its stand-in too, so a page that shows what the SVG draws is told from one that does not by its bytes.
    let blank = dir.write("blank.svg", br#"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="200"/>"#);
    let mut pictures = Vec::new();
    for file in [&input, &blank] {
        let png = dir.path("page.png");
        let run = cli(&["export", s(file), "--out", s(&png)], None);
        assert!(run.status.success(), "{}", text(&run.stderr));
        let line = json_lines(&run.stdout).remove(0);
        assert_eq!(line["skipped"], json!([]), "the stand-in is drawn and nothing is left out: {line}");
        pictures.push(std::fs::read(&png).unwrap());
    }
    assert!(pictures[0] != pictures[1], "the page shows what the SVG draws");
    let svg = dir.path("page.svg");
    let run = cli(&["convert", s(&input), "--out", s(&svg)], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    assert_eq!(json_lines(&run.stdout).remove(0)["in"], "svg");
    assert!(std::fs::read_to_string(&svg).unwrap().contains("data:image/png"), "a picture as its PNG");
}
