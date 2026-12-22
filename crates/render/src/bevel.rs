//! What a bevel and a 3-D solid are drawn with: the profile of each bevel type, as the solid builder takes it, and the light on each face.
//!
//! A bevel's **profile** is the cross-section of DiaCraft's own that `diacraft_doc::bevel::profile` gives its type: a path from the outer edge to the flat face. `craft-effects` runs
//! a profile the other way, from the face's edge to the side wall, in shares counted from the face, so the points are turned round and complemented here.
//!
//! **The light** is the rig of `BevelLightingType`, its key lights turned clockwise about the view axis by `BevelLightingAngle`, and **the surface** is the material of
//! `BevelMaterialType`, both from `diacraft_doc::bevel`'s tables. A face shows its colour by the rig's ambient share and the material's diffuse share of each key by how square the key
//! strikes it, tinted warm or cool, plus a highlight: the material's specular share of each key, sharpened by its shininess about the direction half way between the light and the
//! viewer, in white, or in the face's own colour for metal. The light is fixed to the viewer, so a turned face is lit by where it then faces.
//!
//! The light, the material and the angle count with a bevel type or a 3-D turn. A flat shape with neither, and a bevel whose cells are 0, are lit with the Three Point rig on
//! Matte (the owner's ruling (a)). A number the tables do not have is drawn the same way, and said.
use crate::read::Cx;
use crate::style::{FillLook, GradientSpec, Stop};
const DARK_EDGE: f64 = 0.5;
    const FULL: Light = Light { share: 1.0, gloss: 0.0 };
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// How the faces of a solid are lit: the rig, the material and the angle the rig is turned by, in degrees.
    rig: table::Rig,
    material: table::Material,
    angle: f64,
}

impl Shading {
    /// The Three Point rig on Matte at angle 0 ((a)): what a bevel whose cells are 0 is lit with, and a flat shape with no bevel type.
    fn of(lighting: i64, material: i64, angle: f64) -> Shading {
#[cfg(kani)]
mod kani_proofs {
    //! The bevel type a cell's number is drawn as. Its harness of the shade of a lit face (`shaded`) went with that function, which
    //! replaced by `Shading::colour`.
    //!
    //! The colour of a lit face (`Shading::colour`), the veil over a picture on it (`veil`) and the light on a face (`Shading::light`: its share
    //! and its gloss, and a normal that is no number). Each takes its rig and its material from the real tables, `diacraft_doc::bevel::rig` and `material`, by a symbolic number.
    //! The light's harnesses are split by the rig's keys (one, two, none) and by whether the material has a specular share: every rig and material at once took 400 to 500 s,
    //! past the 300 s `cargo xtask kani` gives a harness. Of the split ones, a rig of one key on a material with a specular share took 400 s, and the rig of two keys
    //! (`BevelLightingType` 13) on either kind of material 260 to 270 s, too near that limit: they are not kept (see below).
    //! **The direction of a key** is a sine and a cosine, which Kani over-approximates by any number from −1 to 1, so the laws of `light` are proved for a key from any
    //! direction, not only the one the rig and the angle give. **The sharpness of a highlight** is a power, `f64::powf`, whose model in Kani gives any number at all: the
    //! harnesses of `light` stub it by any number from 0 to 1 (`a_power_from_0_to_1`), which is what a power of a base from 0 to 1 to an exponent from 0 up is, and the stub
    //! asserts that every power `light` takes is of such a base and exponent. The length of the half-way direction, a square root, is stubbed by any finite number from 0 up
    //! (`a_root_from_0_up`, which asserts its square is a finite number from 0 up): the laws hold for any length.
    //!
    //! **Not proved here:** `Shading::light` of a face whose normal is a number, for a rig of one key on a material with a specular share, and for the rig of two keys (the
    //! times above; a normal that is no number is proved for every rig); `diacraft_doc::bevel::profile` (the round profiles are made by sines and cosines; the others are
    //! constants, and the unit tests read every one); `table_number` and `Light::mean` (one guard each: a number that is not finite is 0, and the mean of no light divides
    //! by 1).
    use super::*;

    /// or NaN and any `along`, and the light `light` gives it.
}

#[cfg(test)]
mod tests {
}
