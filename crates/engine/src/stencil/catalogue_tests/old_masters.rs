//! The 18 masters of the first batches that draws anew, as the builds before it described them (the descriptors of `fcae4aff9`), and the test that a drawing which holds
//! them reads back as it was, with a new drop of the same master standing beside it, whether the master gained unit sizes or was rebuilt under a new identity. Their identities are written under a series nobody has, so that no family's catalogue or finisher
//! touches the old build; the identity they had is put on the master after it is built, and the stamp of the part is the one pinned for the old build.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use diacraft_doc::{Owner, Resolver, SheetRef};
use serde_json::json;

use super::*;

/// Vertices of a regular pentagon fitted to its box, as it was.
const PENTAGON: [(f64, f64); 5] = [(0.5, 1.0), (0.0, 0.618), (0.191, 0.0), (0.809, 0.0), (1.0, 0.618)];
/// The corner cut of a regular octagon in a square, as it was.
const CUT: f64 = 0.2929;

/// `(id, series, ordinal)` of the identity each old descriptor had.
const IDENTITIES: [(&str, u16, u16); 18] = [
    ("rectangle", 1, 1),
    ("square", 1, 2),
    ("ellipse", 1, 3),
    ("circle", 1, 4),
    ("triangle", 1, 5),
    ("right_triangle", 1, 6),
    ("diamond", 1, 7),
    ("pentagon", 1, 8),
    ("hexagon", 1, 9),
    ("octagon", 1, 10),
    ("parallelogram", 1, 11),
    ("trapezoid", 1, 12),
    ("decorative.star-5", 4, 1),
    ("decorative.star-6", 4, 2),
    ("decorative.heart", 4, 5),
    ("decorative.lightning-bolt", 4, 6),
    ("decorative.cross", 4, 7),
    ("decorative.ribbon", 4, 8),
];

static OLD: [MasterSpec; 18] = [
    MasterSpec {
        identity: (999, 1),
        more: &More::PLACEABLE,
        id: "rectangle",
        name: "Rectangle",
        width: 1.5,
        height: 1.0,
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        points: &SIDES,
    },
    MasterSpec {
        identity: (999, 2),
        more: &More::PLACEABLE,
        id: "square",
        name: "Square",
        width: 1.0,
        height: 1.0,
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        points: &SIDES,
    },
    MasterSpec {
        identity: (999, 3),
        more: &More::PLACEABLE,
        id: "ellipse",
        name: "Ellipse",
        width: 1.5,
        height: 1.0,
        outline: Outline::Ellipse,
        points: &SIDES,
    },
    MasterSpec {
        identity: (999, 4),
        more: &More::PLACEABLE,
        id: "circle",
        name: "Circle",
        width: 1.0,
        height: 1.0,
        outline: Outline::Ellipse,
        points: &SIDES,
    },
    MasterSpec {
        identity: (999, 5),
        more: &More::PLACEABLE,
        id: "triangle",
        name: "Triangle",
        width: 1.0,
        height: 1.0,
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]),
        points: &[pt(0.5, 1.0, 0.0, 1.0), pt(0.25, 0.5, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(0.75, 0.5, 1.0, 0.0)],
    },
    MasterSpec {
        identity: (999, 6),
        more: &More::PLACEABLE,
        id: "right_triangle",
        name: "Right Triangle",
        width: 1.0,
        height: 1.0,
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]),
        points: &[pt(0.0, 1.0, 0.0, 1.0), pt(0.0, 0.5, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(0.5, 0.5, 1.0, 0.0)],
    },
    MasterSpec {
        identity: (999, 7),
        more: &More::PLACEABLE,
        id: "diamond",
        name: "Diamond",
        width: 1.5,
        height: 1.0,
        outline: Outline::Polygon(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]),
        points: &SIDES,
    },
    MasterSpec {
        identity: (999, 8),
        more: &More::PLACEABLE,
        id: "pentagon",
        name: "Pentagon",
        width: 1.2,
        height: 1.14,
        outline: Outline::Polygon(&PENTAGON),
        points: &[pt(0.5, 1.0, 0.0, 1.0), pt(0.0, 0.618, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(1.0, 0.618, 1.0, 0.0)],
    },
    MasterSpec {
        identity: (999, 9),
        more: &More::PLACEABLE,
        id: "hexagon",
        name: "Hexagon",
        width: 1.4,
        height: 1.2,
        outline: Outline::Polygon(&[(0.25, 0.0), (0.75, 0.0), (1.0, 0.5), (0.75, 1.0), (0.25, 1.0), (0.0, 0.5)]),
        points: &SIDES,
    },
    MasterSpec {
        identity: (999, 10),
        more: &More::PLACEABLE,
        id: "octagon",
        name: "Octagon",
        width: 1.2,
        height: 1.2,
        outline: Outline::Polygon(&[
            (CUT, 0.0),
            (1.0 - CUT, 0.0),
            (1.0, CUT),
            (1.0, 1.0 - CUT),
            (1.0 - CUT, 1.0),
            (CUT, 1.0),
            (0.0, 1.0 - CUT),
            (0.0, CUT),
        ]),
        points: &SIDES,
    },
    MasterSpec {
        identity: (999, 11),
        more: &More::PLACEABLE,
        id: "parallelogram",
        name: "Parallelogram",
        width: 1.5,
        height: 1.0,
        outline: Outline::Polygon(&[(0.25, 0.0), (1.0, 0.0), (0.75, 1.0), (0.0, 1.0)]),
        points: &[pt(0.375, 1.0, 0.0, 1.0), pt(0.125, 0.5, -1.0, 0.0), pt(0.625, 0.0, 0.0, -1.0), pt(0.875, 0.5, 1.0, 0.0)],
    },
    MasterSpec {
        identity: (999, 12),
        more: &More::PLACEABLE,
        id: "trapezoid",
        name: "Trapezoid",
        width: 1.5,
        height: 1.0,
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (0.8, 1.0), (0.2, 1.0)]),
        points: &[pt(0.5, 1.0, 0.0, 1.0), pt(0.1, 0.5, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(0.9, 0.5, 1.0, 0.0)],
    },
    MasterSpec {
        id: "decorative.star-5",
        name: "5-Point Star",
        width: 1.0,
        height: 1.0,
        identity: (999, 13),
        more: &More::NONE,
        outline: Outline::Polygon(&[
            (0.5, 1.0),
            (0.370687244496, 0.677983738762),
            (0.024471741852, 0.654508497187),
            (0.290767566415, 0.432016261238),
            (0.206107373854, 0.095491502813),
            (0.5, 0.28),
            (0.793892626146, 0.095491502813),
            (0.709232433585, 0.432016261238),
            (0.975528258148, 0.654508497187),
            (0.629312755504, 0.677983738762),
        ]),
        points: &[
            pt(0.5, 1.0, 0.0, 1.0),
            pt(0.024471741852, 0.654508497187, -1.0, 0.0),
            pt(0.793892626146, 0.095491502813, 0.0, -1.0),
            pt(0.975528258148, 0.654508497187, 1.0, 0.0),
        ],
    },
    MasterSpec {
        id: "decorative.star-6",
        name: "6-Point Star",
        width: 1.0,
        height: 1.0,
        identity: (999, 14),
        more: &More::NONE,
        outline: Outline::Polygon(&[
            (0.5, 1.0),
            (0.375, 0.716506350946),
            (0.066987298108, 0.75),
            (0.25, 0.5),
            (0.066987298108, 0.25),
            (0.375, 0.283493649054),
            (0.5, 0.0),
            (0.625, 0.283493649054),
            (0.933012701892, 0.25),
            (0.75, 0.5),
            (0.933012701892, 0.75),
            (0.625, 0.716506350946),
        ]),
        points: &[pt(0.5, 1.0, 0.0, 1.0), pt(0.066987298108, 0.25, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(0.933012701892, 0.75, 1.0, 0.0)],
    },
    MasterSpec {
        id: "decorative.heart",
        name: "Heart",
        width: 1.0,
        height: 0.95,
        identity: (999, 15),
        more: &More::NONE,
        outline: Outline::Polygon(&[
            (0.5, 0.82),
            (0.4695703125, 0.87080078125),
            (0.4384375, 0.91140625),
            (0.4068359375, 0.94287109375),
            (0.375, 0.96625),
            (0.3431640625, 0.98259765625),
            (0.3115625, 0.99296875),
            (0.2804296875, 0.99841796875),
            (0.25, 1.0),
            (0.19619140625, 0.9953515625),
            (0.14765625, 0.9815625),
            (0.10498046875, 0.9588671875),
            (0.06875, 0.9275),
            (0.03955078125, 0.8876953125),
            (0.01796875, 0.8396875),
            (0.00458984375, 0.7837109375),
            (0.0, 0.72),
            (0.01328125, 0.6209765625),
            (0.05, 0.5203125),
            (0.10546875, 0.4201171875),
            (0.175, 0.3225),
            (0.25390625, 0.2295703125),
            (0.3375, 0.1434375),
            (0.42109375, 0.0662109375),
            (0.5, 0.0),
            (0.57890625, 0.0662109375),
            (0.6625, 0.1434375),
            (0.74609375, 0.2295703125),
            (0.825, 0.3225),
            (0.89453125, 0.4201171875),
            (0.95, 0.5203125),
            (0.98671875, 0.6209765625),
            (1.0, 0.72),
            (0.99541015625, 0.7837109375),
            (0.98203125, 0.8396875),
            (0.96044921875, 0.8876953125),
            (0.93125, 0.9275),
            (0.89501953125, 0.9588671875),
            (0.85234375, 0.9815625),
            (0.80380859375, 0.9953515625),
            (0.75, 1.0),
            (0.7195703125, 0.99841796875),
            (0.6884375, 0.99296875),
            (0.6568359375, 0.98259765625),
            (0.625, 0.96625),
            (0.5931640625, 0.94287109375),
            (0.5615625, 0.91140625),
            (0.5304296875, 0.87080078125),
        ]),
        points: &[pt(0.25, 1.0, 0.0, 1.0), pt(0.0, 0.72, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(1.0, 0.72, 1.0, 0.0)],
    },
    MasterSpec {
        id: "decorative.lightning-bolt",
        name: "Lightning Bolt",
        width: 0.7,
        height: 1.2,
        identity: (999, 16),
        more: &More::NONE,
        outline: Outline::Polygon(&[(0.58, 1.0), (0.08, 0.44), (0.4, 0.44), (0.28, 0.0), (0.92, 0.64), (0.6, 0.64)]),
        points: &[pt(0.58, 1.0, 0.0, 1.0), pt(0.08, 0.44, -1.0, 0.0), pt(0.28, 0.0, 0.0, -1.0), pt(0.92, 0.64, 1.0, 0.0)],
    },
    MasterSpec {
        id: "decorative.cross",
        name: "Cross",
        width: 1.0,
        height: 1.0,
        identity: (999, 17),
        more: &More::NONE,
        outline: Outline::Polygon(&[
            (0.34, 1.0),
            (0.66, 1.0),
            (0.66, 0.66),
            (1.0, 0.66),
            (1.0, 0.34),
            (0.66, 0.34),
            (0.66, 0.0),
            (0.34, 0.0),
            (0.34, 0.34),
            (0.0, 0.34),
            (0.0, 0.66),
            (0.34, 0.66),
        ]),
        points: &[pt(0.34, 1.0, 0.0, 1.0), pt(0.0, 0.34, -1.0, 0.0), pt(0.66, 0.0, 0.0, -1.0), pt(1.0, 0.66, 1.0, 0.0)],
    },
    MasterSpec {
        id: "decorative.ribbon",
        name: "Ribbon",
        width: 1.6,
        height: 0.7,
        identity: (999, 18),
        more: &More::NONE,
        outline: Outline::Polygon(&[(0.0, 1.0), (1.0, 1.0), (0.86, 0.5), (1.0, 0.0), (0.0, 0.0), (0.14, 0.5)]),
        points: &[pt(0.0, 1.0, 0.0, 1.0), pt(0.0, 1.0, -1.0, 0.0), pt(1.0, 0.0, 0.0, -1.0), pt(1.0, 1.0, 1.0, 0.0)],
    },
];

/// The old build of the master at `at` of [`OLD`], with the identity it had, numbered `id` in its drawing.
fn old_master(at: usize, id: u32) -> Master {
    let (_, series, ordinal) = IDENTITIES[at];
    let guid = spec_with_identity(series, ordinal).guid();
    let mut master = build_master_in(&OLD[at], id, Units::Us);
    master.unique_id = Some(guid.as_str().into());
    let mut raw = diacraft_doc::RawAttrs::new();
    raw.push("BaseID", &guid);
    master.raw = raw;
    master
}

/// What the shape `id` draws and where it stands: its box, its connection points, and every vertex of it and its members, in the shape's own units.
pub(in crate::stencil) fn drawn(doc: &Document, id: u32) -> BTreeMap<String, i64> {
    let page = doc.pages.get(0).unwrap().id;
    let top = doc.find_shape(Owner::Page(page), id).unwrap();
    let members = doc.shape(&top).map_or(0, |s| s.children.len());
    let res = Resolver::new(doc);
    let mut out = BTreeMap::new();
    let sheets = std::iter::once(top.clone()).chain((0..members).map(|k| top.child(u32::try_from(k).unwrap())));
    for (k, shape) in sheets.enumerate() {
        let sheet = SheetRef::Shape(shape);
        let mut read = |name: String, addr: CellAddr| {
            if let Some(v) = res.resolve(&sheet, &addr).and_then(|r| r.value.cell?.value.as_ref()?.number()) {
                out.insert(format!("{k}.{name}"), (v * 1.0e6).round() as i64);
            }
        };
        for cell in ["PinX", "PinY", "Width", "Height"] {
            read(cell.to_owned(), CellAddr::direct(cell));
        }
        for section in ["Geometry", "Connection"] {
            for key in res.effective_sections(&sheet, section).unwrap_or_default() {
                for (n, row) in res.effective_rows(&sheet, &key).unwrap_or_default().iter().enumerate() {
                    for cell in ["X", "Y"] {
                        read(format!("{section}{:?}.{n}.{cell}", key.ix), CellAddr::in_row(section, key.ix, row.key.clone(), cell));
                    }
                }
            }
        }
    }
    out
}

#[test]
fn every_old_descriptor_builds_the_master_the_old_build_pinned() {
    for (at, (id, ..)) in IDENTITIES.iter().enumerate() {
        let mut master = old_master(at, 1);
        take_object_type(&mut master);
        // The two cells of splitting are built today from the descriptor's outline: taken out, as `ObjType` is.
        take_split_cells(&mut master);
        let (_, want) = PINNED.iter().find(|(pinned, _)| pinned == id).unwrap();
        assert_eq!(stamp_of(&master), *want, "{id}");
    }
}

#[test]
fn a_drawing_that_holds_the_masters_of_the_old_build_reads_back_as_it_was_and_a_new_drop_stands_beside_each() {
    let mut s = Session::new();
    // US units: a blank drawing takes the system's measurement region and these tests read a US page.
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    s.edit_view("test", |doc: &mut Document| {
        for (at, spec) in OLD.iter().enumerate() {
            let (x, y) = ((at % 6) as f64 * 1.8 + 1.0, (at / 6) as f64 * 1.6 + 1.0);
            draw::drop_shape(doc, page, spec, x, y).unwrap();
            // Found by its `BaseID`: the `UniqueID` a master is made with is a GUID of its own.
            let held = doc.masters.iter().position(|m| m.raw.get("BaseID") == Some(spec.guid().as_str())).unwrap();
            let id = doc.masters.get(held).unwrap().id;
            *doc.masters.get_mut(held).unwrap() = Arc::new(old_master(at, id));
        }
        Ok(((), true))
    })
    .unwrap();
    let shapes = |doc: &Document| -> Vec<u32> { doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect() };
    let ids = shapes(s.document().unwrap());
    assert_eq!(ids.len(), 18);
    let before: Vec<_> = ids.iter().map(|id| drawn(s.document().unwrap(), *id)).collect();
    let dir = std::env::temp_dir().join(format!("diacraft-b02-old-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["old.diacraft", "old.vsdx", "old.odg"] {
        let path = dir.join(name);
        s.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
        let mut other = Session::new();
        other.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        let read = shapes(other.document().unwrap());
        let after: Vec<_> = read.iter().map(|id| drawn(other.document().unwrap(), *id)).collect();
        assert_eq!(after, before, "{name}: what the old masters' shapes draw");
        // A new drop of each master, by its present id, changes nothing of the old: a master with a US and a metric size adds the new master of its units beside the old one, and one rebuilt
        // under a new identity (Up Ribbon, Pentagon, the 6-Point Star, Heart and Cross: S-R8 and S-R10) adds its new master. Each of the 18 is one or the other.
        let page = other.document().unwrap().pages.get(0).unwrap().id;
        for (at, (id, series, ordinal)) in IDENTITIES.iter().enumerate() {
            let (x, y) = ((at % 6) as f64 * 1.8 + 1.0, (at / 6) as f64 * 1.6 + 6.0);
            let held = other.document().unwrap().masters.len();
            other.execute("shape.drop", &json!({"master": id, "page": page, "x": x, "y": y})).unwrap();
            let doc = other.document().unwrap();
            let old = spec_with_identity(*series, *ordinal).guid();
            let spec = find_master(id).unwrap();
            // By the `BaseID`: the `UniqueID` a master is made with is a GUID of its own.
            let count = |guid: &str| doc.masters.iter().filter(|m| m.raw.get("BaseID") == Some(guid)).count();
            assert_eq!(count(&old), 1, "{name}: {id}");
            if spec.has_unit_sizes() {
                assert_eq!((doc.masters.len(), count(&spec.guid_for(Units::Us))), (held + 1, 1), "{name}: {id}");
            } else {
                assert_eq!(spec.old_guid().as_deref(), Some(old.as_str()), "{name}: {id}: unit sizes or a new identity");
                assert_eq!((doc.masters.len(), count(&spec.guid())), (held + 1, 1), "{name}: {id}");
            }
        }
        let now: Vec<_> = read.iter().map(|id| drawn(other.document().unwrap(), *id)).collect();
        assert_eq!(now, before, "{name}: the old shapes after the new drops");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// V14 (S-R10, the owner's ruling on its Q8): Up Ribbon has the identity of ordinal 23. The Ribbon of 0.2.5, whose identity it had, is still known as it, and a drop of Up
/// Ribbon into a drawing that holds that Ribbon adds Up Ribbon's own master beside it.
#[test]
fn v14_up_ribbon_has_its_own_identity_and_stands_beside_the_ribbon_of_0_2_5() {
    let spec = find_master("decorative.ribbon").unwrap();
    let new = "{D1AC0004-0000-4000-8000-000000000017}";
    let old = "{D1AC0004-0000-4000-8000-000000000008}";
    assert_eq!(spec.guid(), new, "the BaseID a drop writes");
    assert_eq!(spec.identities(), [new, old]);
    assert_eq!(crate::stencil::stencil_of_guid(old), Some("decorative"));
    let at = IDENTITIES.iter().position(|(id, ..)| *id == "decorative.ribbon").unwrap();
    let held = old_master(at, 1);
    assert_eq!(held.raw.get("BaseID"), Some(old), "the Ribbon of 0.2.5");
    assert_eq!(crate::stencil::builtin_of_master(&held).map(|m| m.id), Some("decorative.ribbon"), "an old drawing's master is known");
    let mut doc = Document::new_blank();
    doc.add_master(held).unwrap();
    let added = ensure_master(&mut doc, spec).unwrap();
    assert_ne!(added, 1, "the old Ribbon is not taken for a new drop");
    assert_eq!(doc.masters.len(), 2);
    assert_eq!(doc.master(added).unwrap().raw.get("BaseID"), Some(new));
}

/// The master `id`, drawn anew since 0.2.5 under an identity of its own (S-R8, S-R10; the owner's ruling on its Q8): a drop writes `new`, the master of 0.2.5,
/// whose identity is `old`, is still known as it in `stencil`, and a drop into a drawing that holds that master adds the new one beside it.
#[track_caller]
fn stands_beside_the_master_of_0_2_5(id: &str, new: &str, old: &str, stencil: &str) {
    let spec = find_master(id).unwrap();
    assert_eq!(spec.guid(), new, "{id}: the BaseID a drop writes");
    assert_eq!(spec.identities(), [new, old], "{id}");
    assert_eq!(crate::stencil::stencil_of_guid(old), Some(stencil), "{id}");
    let at = IDENTITIES.iter().position(|(held, ..)| *held == id).unwrap();
    let held = old_master(at, 1);
    assert_eq!(held.raw.get("BaseID"), Some(old), "{id}: the master of 0.2.5");
    assert_eq!(crate::stencil::builtin_of_master(&held).map(|m| m.id), Some(id), "{id}: an old drawing's master is known");
    let mut doc = Document::new_blank();
    doc.add_master(held).unwrap();
    let added = ensure_master(&mut doc, spec).unwrap();
    assert_ne!(added, 1, "{id}: the old master is not taken for a new drop");
    assert_eq!(doc.masters.len(), 2, "{id}");
    assert_eq!(doc.master(added).unwrap().raw.get("BaseID"), Some(new), "{id}");
}

/// S-R8: Pentagon has ordinal 56 of series 1, and 0.2.5's identity (1, 8) among its identities.
#[test]
fn pentagon_has_its_own_identity_and_stands_beside_the_pentagon_of_0_2_5() {
    stands_beside_the_master_of_0_2_5("pentagon", "{D1AC0001-0000-4000-8000-000000000038}", "{D1AC0001-0000-4000-8000-000000000008}", "basic");
}

/// S-R8: the 6-Point Star has ordinal 24 of series 4, and 0.2.5's (4, 2) among its identities.
#[test]
fn six_point_star_has_its_own_identity_and_stands_beside_the_star_of_0_2_5() {
    stands_beside_the_master_of_0_2_5(
        "decorative.star-6",
        "{D1AC0004-0000-4000-8000-000000000018}",
        "{D1AC0004-0000-4000-8000-000000000002}",
        "basic",
    );
}

/// S-R10: Heart has ordinal 25 of series 4, and 0.2.5's (4, 5) among its identities.
#[test]
fn heart_has_its_own_identity_and_stands_beside_the_heart_of_0_2_5() {
    stands_beside_the_master_of_0_2_5(
        "decorative.heart",
        "{D1AC0004-0000-4000-8000-000000000019}",
        "{D1AC0004-0000-4000-8000-000000000005}",
        "decorative",
    );
}

/// S-R8: Cross has ordinal 26 of series 4, and 0.2.5's (4, 7) among its identities.
#[test]
fn cross_has_its_own_identity_and_stands_beside_the_cross_of_0_2_5() {
    stands_beside_the_master_of_0_2_5(
        "decorative.cross",
        "{D1AC0004-0000-4000-8000-00000000001A}",
        "{D1AC0004-0000-4000-8000-000000000007}",
        "basic",
    );
}
