//! The wave of a mark.

use std::ops::Range;
use std::sync::Arc;

use egui::{Color32, Context, FontId, Galley, Pos2, RawInput, Shape, Stroke, pos2, vec2};

use super::{MAX_WAVE_SEGMENTS, WAVE_HEIGHT, WAVE_STROKE, shapes, wave, wave_height_in, word_rects};
use crate::theme::Tokens;

fn laid(text: &str, size: f32) -> Arc<Galley> {
    let context = Context::default();
    context.set_fonts(crate::fonts::font_definitions());
    let mut laid = None;
    let mut output = context.run_pass(RawInput::default(), |context| {
        laid = Some(context.fonts_mut(|fonts| fonts.layout_no_wrap(text.to_owned(), FontId::proportional(size), Tokens::light().text)));
    });
    output.textures_delta.clear();
    laid.unwrap()
}

fn each_mark_shapes(galley: &Galley, at: Pos2, words: &[Range<usize>], color: Color32) -> Vec<Shape> {
    let offset = vec2(at.x, at.y);
    let mut left = MAX_WAVE_SEGMENTS;
    let mut out = Vec::new();
    for chars in words {
        for word in word_rects(galley, chars) {
            let word = word.translate(offset);
            let points = wave(word.left(), word.right(), wave_height_in(word), left);
            if points.len() < 2 {
                continue;
            }
            left -= points.len() - 1;
            out.push(Shape::line(points, Stroke::new(WAVE_STROKE, color)));
        }
    }
    out
}

#[test]
fn a_wave_runs_from_end_to_end_two_points_a_period() {
    let points = wave(10.0, 20.0, 5.0, MAX_WAVE_SEGMENTS);
    assert_eq!(points.len(), 6);
    assert_eq!((points[0].x, points[5].x), (10.0, 20.0));
    for (i, point) in points.iter().enumerate() {
        let up = if i % 2 == 0 { -1.0 } else { 1.0 };
        assert_eq!(*point, pos2(10.0 + 2.0 * i as f32, 5.0 + up * WAVE_HEIGHT / 2.0));
    }
    let short = wave(0.0, 1.0, 0.0, MAX_WAVE_SEGMENTS);
    assert_eq!((short.len(), short[1].x), (2, 1.0), "the last point stops at the end");
}

#[test]
fn a_wave_is_bounded_and_nothing_for_no_width() {
    assert_eq!(wave(0.0, 1.0e9, 0.0, 7).len(), 8);
    assert!(wave(3.0, 3.0, 0.0, 10).is_empty());
    assert!(wave(5.0, 1.0, 0.0, 10).is_empty());
    assert!(wave(0.0, f32::NAN, 0.0, 10).is_empty());
    assert!(wave(0.0, f32::INFINITY, 0.0, 10).is_empty());
    assert!(wave(0.0, 9.0, 0.0, 0).is_empty());
}

#[test]
fn marks_keep_their_boxes_and_waves_on_every_row() {
    let galley = laid("teh cat\nwrod dgo", 14.0);
    let at = pos2(3.0, 5.0);
    let color = Tokens::light().proof_mark;
    let words = [0..3, 4..12, 13..16];
    let expected = each_mark_shapes(&galley, at, &words, color);
    crate::work::reset();
    let drawn = shapes(&galley, at, &words, color);
    assert_eq!(drawn, expected);
    let across = word_rects(&galley, &(4..12));
    assert!(across.windows(2).any(|pair| pair[0].top() != pair[1].top()), "a mark across a newline has a box on each row");
}

#[test]
fn many_marks_visit_each_glyph_once() {
    let galley = laid(&"abc ".repeat(400), 14.0);
    let glyphs: usize = galley.rows.iter().map(|row| row.row.glyphs.len()).sum();
    let words: Vec<Range<usize>> = (0..400).map(|i| i * 4..i * 4 + 3).collect();
    crate::work::reset();
    let drawn = shapes(&galley, pos2(0.0, 0.0), &words, Tokens::light().proof_mark);
    let visits = crate::work::work().marks_painted;
    assert!(drawn.len() >= words.len(), "every mark is drawn");
    assert!(visits <= glyphs, "{visits} glyph visits for {glyphs} glyphs and {} marks", words.len());
}

#[test]
fn the_walk_stops_when_the_wave_budget_is_spent() {
    let galley = laid(&"abcdefghij".repeat(200), 120.0);
    let glyphs: usize = galley.rows.iter().map(|row| row.row.glyphs.len()).sum();
    let words: Vec<Range<usize>> = (0..100).map(|i| i * 20..i * 20 + 20).collect();
    crate::work::reset();
    let drawn = shapes(&galley, pos2(0.0, 0.0), &words, Tokens::light().proof_mark);
    let visits = crate::work::work().marks_painted;
    let segments: usize = drawn
        .iter()
        .map(|shape| match shape {
            Shape::Path(path) => path.points.len() - 1,
            _ => 0,
        })
        .sum();
    assert_eq!(segments, MAX_WAVE_SEGMENTS, "the budget is spent");
    assert!(visits < glyphs, "the walk stops with the budget: {visits} visits of {glyphs} glyphs");
    assert!(!drawn.is_empty(), "the marks within the budget are drawn");
}
