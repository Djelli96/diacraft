//! The pictograms of goods, storage media and the steps whose subject is a thing or an idea.

use super::super::pen::{Ink, Pen};
use super::motifs::{arrow_bar, bars, carton, easel, lens, text_lines};

/// A box with a ribbon tied round it.
pub(super) fn product(p: &mut Pen) {
    p.canvas(84.0, 100.0);
    p.rect(Ink::Teal, 8.0, 3.0, 68.0, 62.0);
    p.rect(Ink::Slate, 4.0, 65.0, 76.0, 13.0);
    p.rect(Ink::Gold, 36.0, 3.0, 12.0, 75.0);
    p.rect(Ink::Gold, 8.0, 30.0, 68.0, 11.0);
    p.poly(Ink::Rust, &[(42.0, 78.0), (20.0, 96.0), (16.0, 82.0)]);
    p.poly(Ink::Rust, &[(42.0, 78.0), (64.0, 96.0), (68.0, 82.0)]);
    p.circle(Ink::Rust, (42.0, 80.0), 7.0);
}

/// A closed carton seen at an angle.
pub(super) fn closed_carton(p: &mut Pen) {
    p.canvas(100.0, 72.0);
    carton(p, 6.0, 3.0, 86.0, 66.0, 20.0);
}

/// A slatted wooden crate.
pub(super) fn crate_(p: &mut Pen) {
    p.canvas(88.0, 100.0);
    p.rect(Ink::Gold, 4.0, 6.0, 80.0, 82.0);
    for n in 0..4u8 {
        let y = 14.0 + 19.0 * f64::from(n);
        p.rect(Ink::Rust, 4.0, y, 80.0, 8.0);
    }
    p.rect(Ink::Slate, 4.0, 6.0, 8.0, 82.0);
    p.rect(Ink::Slate, 76.0, 6.0, 8.0, 82.0);
    p.line(&[(12.0, 14.0), (76.0, 80.0)]);
}

/// A disc with a centre hole and a light arc.
pub(super) fn disc(p: &mut Pen) {
    p.circle(Ink::Sky, (50.0, 50.0), 46.0);
    p.circle(Ink::Gold, (50.0, 50.0), 17.0);
    p.circle(Ink::Paper, (50.0, 50.0), 8.0);
    p.curve(Ink::Paper, Some(2.5), (22.0, 66.0), (32.0, 78.0), (48.0, 83.0));
}

/// A flat cartridge with a label and two spools.
pub(super) fn cartridge(p: &mut Pen) {
    p.round(Ink::Slate, 4.0, 14.0, 92.0, 72.0, 7.0);
    p.bar(Ink::Paper, 14.0, 52.0, 72.0, 26.0);
    text_lines(p, 22.0, 70.0, 56.0, 9.0, 2);
    p.circle(Ink::Sky, (32.0, 34.0), 11.0);
    p.circle(Ink::Sky, (68.0, 34.0), 11.0);
    p.dot(Ink::Line, (32.0, 34.0), 4.0);
    p.dot(Ink::Line, (68.0, 34.0), 4.0);
}

/// A square diskette with a shutter and a label.
pub(super) fn floppy(p: &mut Pen) {
    p.poly(Ink::Teal, &[(6.0, 6.0), (94.0, 6.0), (94.0, 82.0), (82.0, 94.0), (6.0, 94.0)]);
    p.rect(Ink::Slate, 26.0, 64.0, 48.0, 30.0);
    p.bar(Ink::Paper, 58.0, 68.0, 10.0, 22.0);
    p.rect(Ink::Paper, 18.0, 6.0, 64.0, 44.0);
    text_lines(p, 28.0, 38.0, 44.0, 10.0, 3);
}

/// A small stick with a plug at one end.
pub(super) fn usb_key(p: &mut Pen) {
    p.round(Ink::Teal, 4.0, 32.0, 66.0, 36.0, 8.0);
    p.rect(Ink::Slate, 70.0, 38.0, 26.0, 24.0);
    p.bar(Ink::Paper, 76.0, 55.0, 9.0, 5.0);
    p.bar(Ink::Paper, 76.0, 40.0, 9.0, 5.0);
    p.circle(Ink::Gold, (18.0, 50.0), 5.5);
}

/// An easel with a chart on it.
pub(super) fn presentation(p: &mut Pen) {
    p.canvas(72.0, 100.0);
    easel(p, 4.0, 2.0, 64.0, 96.0);
}

/// A browser window with a title bar and blocks of content.
pub(super) fn web_page(p: &mut Pen) {
    p.canvas(100.0, 92.0);
    p.rect(Ink::Paper, 3.0, 3.0, 94.0, 86.0);
    p.rect(Ink::Teal, 3.0, 73.0, 94.0, 16.0);
    for n in 0..3u8 {
        p.dot(Ink::Paper, (12.0 + 8.0 * f64::from(n), 81.0), 2.8);
    }
    p.rect(Ink::Sky, 11.0, 40.0, 44.0, 26.0);
    p.rect(Ink::Gold, 62.0, 40.0, 27.0, 26.0);
    text_lines(p, 11.0, 30.0, 78.0, 9.0, 3);
}

/// A magnifying glass over a small bar chart.
pub(super) fn analyze(p: &mut Pen) {
    p.canvas(84.0, 100.0);
    bars(p, 4.0, 6.0, 66.0, 62.0, &[0.4, 0.7, 0.95]);
    lens(p, (46.0, 66.0), 22.0);
}

/// An open book with a magnifying glass.
pub(super) fn book_research(p: &mut Pen) {
    p.poly(Ink::Teal, &[(2.0, 12.0), (50.0, 4.0), (98.0, 12.0), (98.0, 18.0), (50.0, 10.0), (2.0, 18.0)]);
    p.poly(Ink::Paper, &[(4.0, 18.0), (50.0, 10.0), (50.0, 62.0), (4.0, 70.0)]);
    p.poly(Ink::Paper, &[(50.0, 10.0), (96.0, 18.0), (96.0, 70.0), (50.0, 62.0)]);
    p.strokes(Ink::Slate, None, &[&[(11.0, 57.0), (43.0, 51.0)], &[(11.0, 45.0), (43.0, 39.0)], &[(11.0, 33.0), (30.0, 29.0)]]);
    lens(p, (66.0, 64.0), 22.0);
}

/// A light bulb with short rays.
pub(super) fn brainstorm(p: &mut Pen) {
    p.circle(Ink::Gold, (50.0, 56.0), 28.0);
    p.poly(Ink::Gold, &[(38.0, 33.0), (62.0, 33.0), (60.0, 24.0), (40.0, 24.0)]);
    p.round(Ink::Slate, 39.0, 8.0, 22.0, 16.0, 4.0);
    p.stroke(Ink::Line, Some(0.75), &[(40.0, 18.0), (60.0, 18.0)]);
    p.stroke(Ink::Rust, Some(1.25), &[(42.0, 52.0), (50.0, 40.0), (58.0, 52.0)]);
    p.strokes(
        Ink::Rust,
        Some(1.75),
        &[
            &[(50.0, 90.0), (50.0, 98.0)],
            &[(80.0, 82.0), (88.0, 90.0)],
            &[(20.0, 82.0), (12.0, 90.0)],
            &[(86.0, 54.0), (97.0, 54.0)],
            &[(14.0, 54.0), (3.0, 54.0)],
        ],
    );
}

/// A telephone handset.
pub(super) fn phone_call(p: &mut Pen) {
    p.canvas(84.0, 100.0);
    p.poly(
        Ink::Teal,
        &[
            (10.0, 80.0),
            (24.0, 96.0),
            (38.0, 82.0),
            (32.0, 70.0),
            (38.0, 56.0),
            (52.0, 38.0),
            (66.0, 28.0),
            (78.0, 34.0),
            (80.0, 20.0),
            (66.0, 4.0),
            (52.0, 8.0),
            (30.0, 28.0),
            (12.0, 56.0),
            (6.0, 68.0),
        ],
    );
    p.curve(Ink::Gold, Some(2.0), (52.0, 70.0), (66.0, 66.0), (70.0, 52.0));
    p.curve(Ink::Gold, Some(1.5), (52.0, 88.0), (78.0, 80.0), (84.0, 58.0));
}

/// Two hands shaking.
pub(super) fn agreement(p: &mut Pen) {
    p.rect(Ink::Slate, 2.0, 40.0, 16.0, 30.0);
    p.rect(Ink::Rust, 82.0, 40.0, 16.0, 30.0);
    p.poly(Ink::Sky, &[(18.0, 66.0), (40.0, 72.0), (58.0, 62.0), (52.0, 54.0), (40.0, 62.0), (34.0, 52.0), (46.0, 38.0), (38.0, 32.0), (18.0, 44.0)]);
    p.poly(Ink::Gold, &[(82.0, 66.0), (62.0, 70.0), (44.0, 56.0), (50.0, 48.0), (62.0, 56.0), (76.0, 44.0), (82.0, 44.0)]);
    p.strokes(Ink::Line, Some(1.0), &[&[(52.0, 54.0), (68.0, 42.0)], &[(46.0, 46.0), (60.0, 35.0)], &[(40.0, 38.0), (52.0, 28.0)]]);
    arrow_bar(p, Ink::Gold, (52.0, 28.0), (60.0, 36.0), 7.0);
}
