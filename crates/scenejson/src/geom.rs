//! Deterministic scene-to-paper mapping. Source units have no asserted physical scale.
use crate::{
    ImportError, Limits,
    scene::{Element, bad_number},
};
#[derive(Debug, Clone, Copy)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
}

#[cfg(kani)]
mod kani_proofs;
