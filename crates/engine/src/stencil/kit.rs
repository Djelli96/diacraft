//! The kit the second batch's families build from: connection point sets, and figures that more than one family draws.
//!
//! **Original figures.** Everything here is plain geometry made by a function, drawn from the public notations' generic shapes (a dog-eared note, a cylinder, a stick figure) and nothing is
//! traced or copied. A figure is a `Vec<OwnedPath>` for [`super::Outline::Code`]: shares of the box, fixed lengths in inches and one clamped corner radius ([`super::Co`]), so a resize moves
//! every vertex. **A fixed length and a corner radius follow the page's drop scale** (`Co` writes them times the factor a drop beyond the range of eight wrote), so that the dog ear
//! of a note and the corner of a rounded box are as big on paper at 1:100 as at 1:1. **Every point set is on the outline it is made for and faces away from it**: the unit tests of this file and the catalogue test hold it.
//!
//! * Point sets: [`SIDES`], [`GRID3`], [`RING8`], [`TIPS4`], [`BAR`], and the stem of a lifeline ([`stem_points`], [`stem_array`]). A point set is a `const` a master names: `points: &GRID3`.
//! * A diagonal point of [`RING8`] leaves along the horizontal axis, since the router knows the four ways out and no more.
//! * Figures: [`note`], [`rounded_box`], [`cylinder_v`], [`cylinder_h`], [`stick_figure`], [`diamond`], [`folded_document`], [`box_3d`], and the label box [`LABEL_BELOW`].
//! * Compartments of a group master: [`compartment`] and [`compartments`] give the frames of members that stack from the top of the group by rank, each as tall as its text.

#![allow(dead_code, reason = "the kit the families build from (STENCIL2): a figure or a point set is used when the family that draws it lands")]

use super::group_master::MemberFrame;
use super::{Co, Flag, OwnedPath, Point, Seg, TextBox, fh, fk, fr, fw, mix, pt};
use crate::stencil::maths::SameMaths;
pub(super) const SIDES: [Point; 4] = [pt(0.5, 1.0, 0.0, 1.0), pt(0.0, 0.5, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(1.0, 0.5, 1.0, 0.0)];
pub(super) const TIPS4: [Point; 4] = SIDES;
pub(super) const GRID3: [Point; 12] = grid3();

pub(super) const RING8: [Point; 8] = [
pub(super) const BAR: [Point; 12] = bar();

/// The most steps of a lifeline's stem.
pub(crate) const MAX_STEMS: usize = 32;

pub(super) fn stem_points(n: usize) -> Vec<Point> {
pub(super) const fn stem_array<const N: usize>() -> [Point; N] {
pub(super) const LABEL_BELOW: TextBox = TextBox { x: -0.3, y: -0.4, w: 1.6, h: 0.35 };
pub(super) const fn compartment(rank: u8, min_in: f64) -> MemberFrame {
pub(super) const fn compartments<const N: usize>(min_in: [f64; N]) -> [MemberFrame; N] {
/// A dog-eared note: a rectangle whose top right corner is cut by 0.15 inch (less on a small box), and the fold as a stroke.
pub(super) fn note() -> Vec<OwnedPath> {
pub(super) fn folded_document() -> Vec<OwnedPath> {
pub(super) fn rounded_box(r_in: f64) -> Vec<OwnedPath> {
pub(super) fn cylinder_v() -> Vec<OwnedPath> {
pub(super) fn cylinder_h() -> Vec<OwnedPath> {
pub(super) fn stick_figure() -> Vec<OwnedPath> {
pub(super) fn diamond() -> Vec<OwnedPath> {
pub(super) fn box_3d(depth_in: f64) -> Vec<OwnedPath> {
mod tests {
    use super::super::group_master::Factor;
    use super::*;
}
