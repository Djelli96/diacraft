//! The pictograms of documents, books, folders and the money that goes with them.

use super::super::pen::{Ink, Pen};
use super::motifs::{arrow, arrow_bar, bars, coin, coin_stack, cross, envelope, figure, lens, sheet, text_lines, tick};

/// A sheet with a folded corner and lines of text.
pub(super) fn document(p: &mut Pen) {
    p.canvas(72.0, 100.0);
    sheet(p, 4.0, 2.0, 64.0, 96.0);
    text_lines(p, 13.0, 74.0, 46.0, 11.0, 6);
}

/// Three sheets fanned out.
pub(super) fn document_collection(p: &mut Pen) {
    p.canvas(80.0, 100.0);
    p.poly(Ink::Sky, &[(2.0, 12.0), (46.0, 2.0), (64.0, 82.0), (20.0, 92.0)]);
    p.poly(Ink::Paper, &[(10.0, 6.0), (58.0, 6.0), (62.0, 90.0), (14.0, 90.0)]);
    sheet(p, 22.0, 8.0, 54.0, 88.0);
    text_lines(p, 30.0, 72.0, 36.0, 11.0, 5);
}

/// A sheet with lines of text and a signature line with a pen.
pub(super) fn contract(p: &mut Pen) {
    p.canvas(72.0, 100.0);
    sheet(p, 3.0, 2.0, 60.0, 96.0);
    text_lines(p, 11.0, 76.0, 42.0, 11.0, 4);
    p.strokes(Ink::Line, Some(0.75), &[&[(11.0, 18.0), (45.0, 18.0)]]);
    p.curve(Ink::Teal, Some(1.0), (13.0, 22.0), (20.0, 28.0), (28.0, 22.0));
    arrow_bar(p, Ink::Rust, (44.0, 22.0), (68.0, 48.0), 7.0);
    p.poly(Ink::Gold, &[(44.0, 22.0), (49.0, 24.5), (46.0, 28.0)]);
}

/// A sheet ruled into a small grid.
pub(super) fn spreadsheet(p: &mut Pen) {
    p.canvas(72.0, 100.0);
    sheet(p, 4.0, 2.0, 64.0, 96.0);
    p.bar(Ink::Leaf, 12.0, 64.0, 48.0, 11.0);
    p.rect(Ink::Paper, 12.0, 18.0, 48.0, 46.0);
    p.strokes(
        Ink::Slate,
        None,
        &[
            &[(12.0, 52.5), (60.0, 52.5)],
            &[(12.0, 41.0), (60.0, 41.0)],
            &[(12.0, 29.5), (60.0, 29.5)],
            &[(28.0, 18.0), (28.0, 75.0)],
            &[(44.0, 18.0), (44.0, 75.0)],
        ],
    );
}

/// A pay slip with a coin on it.
pub(super) fn payroll(p: &mut Pen) {
    p.canvas(100.0, 84.0);
    p.rect(Ink::Paper, 3.0, 6.0, 74.0, 72.0);
    p.bar(Ink::Teal, 3.0, 66.0, 74.0, 12.0);
    text_lines(p, 11.0, 55.0, 46.0, 11.0, 4);
    coin(p, (72.0, 30.0), 24.0);
}

/// An invoice sheet with a coin and an arrow leaving it to the right.
pub(super) fn accounts_payable(p: &mut Pen) {
    sheet(p, 4.0, 4.0, 54.0, 92.0);
    p.bar(Ink::Slate, 12.0, 76.0, 26.0, 7.0);
    text_lines(p, 12.0, 66.0, 38.0, 10.0, 3);
    coin(p, (40.0, 24.0), 17.0);
    arrow(p, Ink::Rust, (58.0, 38.0), (97.0, 38.0), 11.0);
}

/// An invoice sheet with a coin and an arrow coming into it from the right.
pub(super) fn accounts_receivable(p: &mut Pen) {
    sheet(p, 4.0, 4.0, 54.0, 92.0);
    p.bar(Ink::Slate, 12.0, 76.0, 26.0, 7.0);
    text_lines(p, 12.0, 66.0, 38.0, 10.0, 3);
    coin(p, (40.0, 24.0), 17.0);
    arrow(p, Ink::Leaf, (97.0, 38.0), (58.0, 38.0), 11.0);
}

/// An open ledger of two pages standing on the canvas.
fn ledger(p: &mut Pen) {
    p.poly(Ink::Rust, &[(2.0, 12.0), (50.0, 4.0), (98.0, 12.0), (98.0, 18.0), (50.0, 10.0), (2.0, 18.0)]);
    p.poly(Ink::Paper, &[(4.0, 18.0), (50.0, 10.0), (50.0, 72.0), (4.0, 82.0)]);
    p.poly(Ink::Paper, &[(50.0, 10.0), (96.0, 18.0), (96.0, 82.0), (50.0, 72.0)]);
    p.strokes(
        Ink::Slate,
        None,
        &[&[(11.0, 68.0), (42.0, 62.0)], &[(11.0, 56.0), (42.0, 50.0)], &[(11.0, 44.0), (42.0, 38.0)], &[(11.0, 32.0), (32.0, 28.0)]],
    );
}

/// An open ledger with a small calculator laid on its right page.
pub(super) fn accounting(p: &mut Pen) {
    p.canvas(100.0, 90.0);
    ledger(p);
    p.round(Ink::Slate, 60.0, 24.0, 30.0, 46.0, 4.0);
    p.bar(Ink::Sky, 64.0, 56.0, 22.0, 9.0);
    for col in 0..3u8 {
        for row in 0..3u8 {
            p.bar(Ink::Paper, 64.0 + 8.0 * f64::from(col), 28.0 + 9.0 * f64::from(row), 5.5, 5.5);
        }
    }
}

/// A ledger under a magnifying glass.
pub(super) fn auditing(p: &mut Pen) {
    p.canvas(100.0, 90.0);
    ledger(p);
    lens(p, (64.0, 54.0), 21.0);
}

/// A stack of coins beside a rising bar chart.
pub(super) fn finance(p: &mut Pen) {
    p.canvas(100.0, 72.0);
    coin_stack(p, 22.0, 4.0, 19.0, 9.0, 4);
    bars(p, 48.0, 6.0, 50.0, 62.0, &[0.38, 0.62, 0.96]);
}

/// A pair of balance scales.
pub(super) fn legal(p: &mut Pen) {
    p.canvas(100.0, 72.0);
    p.rect(Ink::Slate, 47.0, 8.0, 6.0, 52.0);
    p.poly(Ink::Slate, &[(30.0, 2.0), (70.0, 2.0), (62.0, 10.0), (38.0, 10.0)]);
    p.line(&[(12.0, 56.0), (88.0, 66.0)]);
    p.circle(Ink::Gold, (50.0, 64.0), 5.0);
    p.strokes(
        Ink::Line,
        Some(0.75),
        &[&[(12.0, 56.0), (4.0, 32.0)], &[(12.0, 56.0), (24.0, 32.0)], &[(88.0, 66.0), (76.0, 40.0)], &[(88.0, 66.0), (96.0, 40.0)]],
    );
    p.poly(Ink::Gold, &[(2.0, 32.0), (26.0, 32.0), (20.0, 24.0), (8.0, 24.0)]);
    p.poly(Ink::Gold, &[(74.0, 40.0), (98.0, 40.0), (92.0, 32.0), (80.0, 32.0)]);
}

/// A folder with a tab, closed.
pub(super) fn closed_folder(p: &mut Pen) {
    p.canvas(100.0, 80.0);
    p.poly(Ink::Gold, &[(4.0, 6.0), (96.0, 6.0), (96.0, 64.0), (46.0, 64.0), (38.0, 74.0), (10.0, 74.0), (4.0, 68.0)]);
    p.line(&[(4.0, 56.0), (96.0, 56.0)]);
    p.rect(Ink::Paper, 20.0, 26.0, 42.0, 16.0);
}

/// An open folder with sheets showing.
pub(super) fn open_folder(p: &mut Pen) {
    p.canvas(100.0, 68.0);
    p.poly(Ink::Rust, &[(4.0, 4.0), (80.0, 4.0), (80.0, 52.0), (40.0, 52.0), (33.0, 62.0), (8.0, 62.0), (4.0, 56.0)]);
    p.poly(Ink::Paper, &[(14.0, 14.0), (68.0, 10.0), (72.0, 58.0), (20.0, 62.0)]);
    p.strokes(Ink::Slate, None, &[&[(26.0, 48.0), (60.0, 46.0)], &[(26.0, 40.0), (60.0, 38.0)]]);
    p.poly(Ink::Gold, &[(4.0, 4.0), (80.0, 4.0), (98.0, 38.0), (22.0, 38.0)]);
}

/// A clipboard with a checklist.
pub(super) fn task(p: &mut Pen) {
    p.canvas(72.0, 100.0);
    p.round(Ink::Gold, 4.0, 2.0, 64.0, 90.0, 5.0);
    p.bar(Ink::Paper, 11.0, 8.0, 50.0, 74.0);
    p.round(Ink::Slate, 24.0, 84.0, 24.0, 14.0, 3.0);
    for n in 0..4u8 {
        let y = 69.0 - 16.0 * f64::from(n);
        p.rect(Ink::Sky, 16.0, y - 4.0, 8.0, 8.0);
        tick(p, Ink::Leaf, (20.0, y), 5.0, 1.0);
        p.stroke(Ink::Slate, None, &[(30.0, y), (54.0, y)]);
    }
}

/// A sheet with an arrow pointing to a figure.
pub(super) fn assign(p: &mut Pen) {
    p.canvas(100.0, 84.0);
    sheet(p, 3.0, 10.0, 38.0, 66.0);
    text_lines(p, 10.0, 56.0, 24.0, 10.0, 4);
    arrow(p, Ink::Rust, (42.0, 40.0), (66.0, 40.0), 8.0);
    figure(p, 82.0, 12.0, 58.0, Ink::Teal);
}

/// A sheet with an arrow going into a tray.
pub(super) fn submit(p: &mut Pen) {
    p.rect(Ink::Paper, 28.0, 46.0, 44.0, 50.0);
    text_lines(p, 36.0, 85.0, 28.0, 8.0, 4);
    arrow(p, Ink::Teal, (50.0, 46.0), (50.0, 22.0), 12.0);
    p.poly(Ink::Gold, &[(6.0, 36.0), (28.0, 36.0), (34.0, 22.0), (66.0, 22.0), (72.0, 36.0), (94.0, 36.0), (94.0, 4.0), (6.0, 4.0)]);
}

/// A sheet with a tick and a pencil.
pub(super) fn review(p: &mut Pen) {
    sheet(p, 6.0, 4.0, 62.0, 92.0);
    text_lines(p, 15.0, 78.0, 42.0, 10.0, 3);
    tick(p, Ink::Leaf, (36.0, 32.0), 24.0, 3.0);
    arrow_bar(p, Ink::Gold, (62.0, 18.0), (90.0, 62.0), 10.0);
    p.poly(Ink::Rust, &[(62.0, 18.0), (66.0, 24.5), (58.0, 11.0)]);
}

/// A pen over a sheet.
pub(super) fn author(p: &mut Pen) {
    sheet(p, 8.0, 4.0, 60.0, 90.0);
    text_lines(p, 17.0, 76.0, 38.0, 11.0, 5);
    p.poly(Ink::Teal, &[(46.0, 34.0), (82.0, 84.0), (94.0, 76.0), (58.0, 26.0)]);
    p.poly(Ink::Gold, &[(46.0, 34.0), (58.0, 26.0), (44.0, 18.0)]);
}

/// A price tag on a string.
pub(super) fn sales(p: &mut Pen) {
    p.poly(Ink::Gold, &[(26.0, 2.0), (86.0, 2.0), (86.0, 62.0), (56.0, 82.0), (26.0, 62.0)]);
    p.circle(Ink::Paper, (56.0, 64.0), 6.0);
    p.curve(Ink::Line, Some(1.25), (56.0, 70.0), (40.0, 96.0), (12.0, 74.0));
    p.strokes(Ink::Line, Some(1.5), &[&[(40.0, 40.0), (72.0, 40.0)], &[(40.0, 24.0), (62.0, 24.0)]]);
}

/// An open magazine with lines of text and a picture block.
pub(super) fn publications(p: &mut Pen) {
    p.canvas(76.0, 100.0);
    p.poly(Ink::Paper, &[(2.0, 6.0), (38.0, 12.0), (38.0, 96.0), (2.0, 88.0)]);
    p.poly(Ink::Paper, &[(38.0, 12.0), (74.0, 6.0), (74.0, 88.0), (38.0, 96.0)]);
    p.poly(Ink::Sky, &[(8.0, 56.0), (32.0, 60.0), (32.0, 82.0), (8.0, 78.0)]);
    p.poly(Ink::Rust, &[(44.0, 24.0), (68.0, 20.0), (68.0, 40.0), (44.0, 44.0)]);
    p.strokes(
        Ink::Slate,
        None,
        &[
            &[(8.0, 44.0), (32.0, 48.0)],
            &[(8.0, 33.0), (32.0, 37.0)],
            &[(8.0, 22.0), (26.0, 25.0)],
            &[(44.0, 80.0), (68.0, 76.0)],
            &[(44.0, 68.0), (68.0, 64.0)],
            &[(44.0, 56.0), (60.0, 53.0)],
        ],
    );
}

/// An envelope.
pub(super) fn mail(p: &mut Pen) {
    p.canvas(100.0, 100.0);
    envelope(p, 4.0, 18.0, 92.0, 64.0);
}

/// A coin with an arrow pointing up.
pub(super) fn income(p: &mut Pen) {
    p.canvas(84.0, 100.0);
    coin(p, (34.0, 30.0), 28.0);
    arrow(p, Ink::Leaf, (70.0, 24.0), (70.0, 96.0), 13.0);
}

/// A coin with an arrow pointing down.
pub(super) fn expense(p: &mut Pen) {
    coin(p, (34.0, 32.0), 30.0);
    arrow(p, Ink::Rust, (78.0, 96.0), (78.0, 14.0), 13.0);
}

/// Two arrows passing each other over a coin.
pub(super) fn transaction(p: &mut Pen) {
    coin(p, (50.0, 50.0), 24.0);
    arrow(p, Ink::Teal, (4.0, 84.0), (96.0, 84.0), 11.0);
    arrow(p, Ink::Rust, (96.0, 16.0), (4.0, 16.0), 11.0);
}

/// A speech bubble with a question mark.
pub(super) fn request(p: &mut Pen) {
    p.canvas(84.0, 100.0);
    p.poly(
        Ink::Sky,
        &[
            (14.0, 4.0),
            (22.0, 26.0),
            (6.0, 26.0),
            (2.0, 32.0),
            (2.0, 92.0),
            (8.0, 98.0),
            (76.0, 98.0),
            (82.0, 92.0),
            (82.0, 32.0),
            (76.0, 26.0),
            (36.0, 26.0),
        ],
    );
    p.curve(Ink::Line, Some(4.0), (28.0, 74.0), (42.0, 88.0), (54.0, 72.0));
    p.stroke(Ink::Line, Some(4.0), &[(54.0, 72.0), (42.0, 58.0), (42.0, 48.0)]);
    p.dot(Ink::Line, (42.0, 38.0), 4.5);
}

/// A circle with a tick.
pub(super) fn approve(p: &mut Pen) {
    p.circle(Ink::Leaf, (50.0, 50.0), 46.0);
    tick(p, Ink::Paper, (50.0, 50.0), 52.0, 6.0);
}

/// A circle with a cross.
pub(super) fn reject(p: &mut Pen) {
    p.circle(Ink::Rust, (50.0, 50.0), 46.0);
    cross(p, Ink::Paper, (50.0, 50.0), 20.0, 6.0);
}

/// A triangle with an exclamation mark.
pub(super) fn issue(p: &mut Pen) {
    p.canvas(76.0, 100.0);
    p.poly(Ink::Gold, &[(2.0, 8.0), (74.0, 8.0), (38.0, 90.0)]);
    p.poly(Ink::Line, &[(34.0, 64.0), (42.0, 64.0), (40.5, 34.0), (35.5, 34.0)]);
    p.dot(Ink::Line, (38.0, 23.0), 4.5);
}

/// An octagon with a level bar.
pub(super) fn end(p: &mut Pen) {
    let c = 29.0;
    p.poly(Ink::Rust, &[(c, 4.0), (100.0 - c, 4.0), (96.0, c), (96.0, 100.0 - c), (100.0 - c, 96.0), (c, 96.0), (4.0, 100.0 - c), (4.0, c)]);
    p.rect(Ink::Paper, 26.0, 43.0, 48.0, 14.0);
}

/// A play triangle in a circle.
pub(super) fn start(p: &mut Pen) {
    p.circle(Ink::Leaf, (50.0, 50.0), 46.0);
    p.poly(Ink::Paper, &[(37.0, 28.0), (37.0, 72.0), (74.0, 50.0)]);
}
