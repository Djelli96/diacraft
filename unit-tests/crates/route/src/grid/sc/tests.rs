//! The cost of a run, asked of the legs listed for an area, is the cost over every leg of the page.

use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::Sc;
use crate::buckets::{Obstacles, Wire, Wires};
use crate::geom::{DirSet, EPS, Point, Rect};
use crate::grid::Clean;
use crate::work::Work;
use crate::{End, Overlap, Request, Separate, Settings};

/// A run in an area cut in sixteen parts a side: whether it is level, the line it lies on and its two ends.
type Run = (bool, u8, u8, u8);

fn quarters(v: i32) -> f64 {
    f64::from(v) / 4.0
}

/// A wire of level and upright legs, short and long, on a page 40 by 40.
fn wire() -> impl Strategy<Value = Wire> {
    let leg = (0i32..=160, 0i32..=160, any::<bool>(), prop_oneof![1i32..=8, 40i32..=160]).prop_map(|(x, y, level, len)| {
        let a = Point::new(quarters(x), quarters(y));
        (a, if level { Point::new(a.x + quarters(len), a.y) } else { Point::new(a.x, a.y + quarters(len)) })
    });
    (prop::collection::vec(leg, 1..=4), prop::option::of(0u32..3)).prop_map(|(legs, on)| Wire { id: 0, legs, glued: [on, None] })
}

fn settings() -> impl Strategy<Value = Settings> {
    let gap = prop::sample::select(vec![0.0, 0.25, 0.5, 1.0]);
    (gap.clone(), gap, prop::sample::select(vec![0.25, 1.0]), prop::sample::select(vec![0.5, 1.0]), 0usize..3, 0usize..3).prop_map(
        |(x, y, cross, near, separate, overlap)| Settings {
            spacing: (x, y),
            cross,
            near,
            separate: [Separate::Unrelated, Separate::All, Separate::None][separate],
            overlap: [Overlap::Related, Overlap::Never, Overlap::Any][overlap],
            ..Settings::default()
        },
    )
}

/// A run inside an area, the area's sides among its lines and ends.
fn run() -> impl Strategy<Value = Run> {
    let part = || prop_oneof![Just(0u8), Just(16u8), 0u8..=16];
    (any::<bool>(), part(), part(), part())
}

fn ends_of(area: &Rect, (level, line, from, to): Run) -> (Point, Point) {
    let at = |x: u8, y: u8| Point::new(area.x0 + area.width() * f64::from(x) / 16.0, area.y0 + area.height() * f64::from(y) / 16.0);
    if level { (at(from, line), at(to, line)) } else { (at(line, from), at(line, to)) }
}

/// What a run costs by the words of [`Sc::wire_cost`], worked out over every leg of the page.
fn over_every_leg(wires: &[Wire], s: &Settings, glued: [Option<u32>; 2], a: Point, b: Point) -> f64 {
    let level = (a.y - b.y).abs() <= EPS;
    let (lo, hi, across) = if level { (a.x.min(b.x), a.x.max(b.x), a.y) } else { (a.y.min(b.y), a.y.max(b.y), a.x) };
    let mut cost = 0.0;
    for w in wires {
        let related = w.glued.iter().flatten().any(|g| glued.iter().flatten().any(|h| h == g));
        let pays = match s.overlap {
            Overlap::Any => false,
            Overlap::Never => true,
            Overlap::Related => !related && s.separate != Separate::None,
        };
        for (p, q) in &w.legs {
            let wire_level = (p.y - q.y).abs() <= EPS;
            let (w_lo, w_hi, w_across) = if wire_level { (p.x.min(q.x), p.x.max(q.x), p.y) } else { (p.y.min(q.y), p.y.max(q.y), p.x) };
            if wire_level != level {
                if across > w_lo && across < w_hi && hi - lo > EPS {
                    if w_across > lo + EPS && w_across < hi - EPS {
                        cost += s.cross;
                    } else if (w_across - lo).abs() <= EPS || (w_across - hi).abs() <= EPS {
                        cost += s.cross / 2.0;
                    }
                }
            } else if pays {
                let gap = if level { s.spacing.1 } else { s.spacing.0 };
                if gap > 0.0 && (across - w_across).abs() < gap - EPS {
                    cost += s.near * (hi.min(w_hi) - lo.max(w_lo)).max(0.0);
                }
            }
        }
    }
    cost
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 400, failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]

    #[test]
    fn a_run_in_the_area_costs_what_every_leg_of_the_page_makes_it_cost(
        mut wires in prop::collection::vec(wire(), 0..60),
        (x, y, w, h) in (0i32..=120, 0i32..=120, 4i32..=80, 4i32..=80),
        runs in prop::collection::vec(run(), 1..24),
        settings in settings(),
        on in prop::option::of(0u32..3),
    ) {
        for (id, wire) in (0u32..).zip(&mut wires) {
            wire.id = id;
        }
        let area = Rect { x0: quarters(x), y0: quarters(y), x1: quarters(x + w), y1: quarters(y + h) };
        let all = Wires::new(wires.clone());
        let obstacles = Obstacles::new(Vec::new());
        let end = End { at: Point::default(), ways: DirSet::ANY, stands_on: None };
        let request = Request { begin: end.clone(), end, exempt: Vec::new(), glued: [on, None] };
        let clean = Clean::of(&settings);
        let mut sc = Sc::new(&obstacles, &all, &request, &clean, 1.0);
        let mut work = Work::new(u64::MAX);
        let own = sc.near.gather(&all, &area, clean.spacing, &mut work);
        let there = wires.iter().flat_map(|wire| &wire.legs).filter(|(a, b)| Rect::of(*a, *b).meets(&area)).count();
        prop_assert_eq!(own.map(|legs| legs.len()), Ok(there), "the legs of the area itself");
        for run in runs {
            let (a, b) = ends_of(&area, run);
            let got = sc.wire_cost(a, b, &mut work);
            let want = over_every_leg(&wires, &settings, request.glued, a, b);
            prop_assert_eq!(got.map(f64::to_bits), Ok(want.to_bits()), "from {:?} to {:?}", a, b);
        }
        prop_assert!(!sc.cut);
    }
}
