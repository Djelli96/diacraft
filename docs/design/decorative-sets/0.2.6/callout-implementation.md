# Callout designs: implementation record (0.2.6)

This page records the 18 callout designs that DiaCraft draws as real, editable shapes. Each row names the board and the place on it that the design was drawn from, the code that draws it, its licence and its use. The boards are DiaCraft's own design handoff: **original AI-assisted concepts, rebuilt in Rust** from the written construction recipes (the geometry, the strokes and the inks in [the design manifest](MANIFEST.md)). No picture of a board is in the program, and nothing is traced from another product. The reference app was never taken apart.

* **Board files**: `callouts/callouts-01.png` and `callouts/callouts-02.png` in this folder. Positions are rows and columns of a board's nine cells, counted from 1.
* **Drawing rules**: [editing-commands.md](../../../editing-commands.md), "Callouts".

## Designs

Source paths are of `crates/engine/src/stencil/callout/decor.rs`: the function that draws the paints, and the `const` of the same name in capitals that holds the board place, the free end of the leader and the text block.

| Design | Id | Board and place | Source path and symbols | Origin | Licence | Use |
|---|---|---|---|---|---|---|
| Tern Whisper | `tern_whisper` | `callouts-01.png` R1 C1 | `crates/engine/src/stencil/callout/decor.rs`: `tern_whisper`, `TERN_WHISPER` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Pebble Reply | `pebble_reply` | `callouts-01.png` R1 C2 | `crates/engine/src/stencil/callout/decor.rs`: `pebble_reply`, `PEBBLE_REPLY` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Reed Leader | `reed_leader` | `callouts-01.png` R1 C3 | `crates/engine/src/stencil/callout/decor.rs`: `reed_leader`, `REED_LEADER` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Salt Bracket | `salt_bracket` | `callouts-01.png` R2 C1 | `crates/engine/src/stencil/callout/decor.rs`: `salt_bracket`, `SALT_BRACKET` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Folded Husk | `folded_husk` | `callouts-01.png` R2 C2 | `crates/engine/src/stencil/callout/decor.rs`: `folded_husk`, `FOLDED_HUSK` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Lantern Pin | `lantern_pin` | `callouts-01.png` R2 C3 | `crates/engine/src/stencil/callout/decor.rs`: `lantern_pin`, `LANTERN_PIN` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Quay Elbow | `quay_elbow` | `callouts-01.png` R3 C1 | `crates/engine/src/stencil/callout/decor.rs`: `quay_elbow`, `QUAY_ELBOW` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Shell Murmur | `shell_murmur` | `callouts-01.png` R3 C2 | `crates/engine/src/stencil/callout/decor.rs`: `shell_murmur`, `SHELL_MURMUR` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Tide Pennant | `tide_pennant` | `callouts-01.png` R3 C3 | `crates/engine/src/stencil/callout/decor.rs`: `tide_pennant`, `TIDE_PENNANT` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Ink Spur | `ink_spur` | `callouts-02.png` R1 C1 | `crates/engine/src/stencil/callout/decor.rs`: `ink_spur`, `INK_SPUR` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Mooring Tag | `mooring_tag` | `callouts-02.png` R1 C2 | `crates/engine/src/stencil/callout/decor.rs`: `mooring_tag`, `MOORING_TAG` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Split Sprig | `split_sprig` | `callouts-02.png` R1 C3 | `crates/engine/src/stencil/callout/decor.rs`: `split_sprig`, `SPLIT_SPRIG` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Bay Aperture | `bay_aperture` | `callouts-02.png` R2 C1 | `crates/engine/src/stencil/callout/decor.rs`: `bay_aperture`, `BAY_APERTURE` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Net Float | `net_float` | `callouts-02.png` R2 C2 | `crates/engine/src/stencil/callout/decor.rs`: `net_float`, `NET_FLOAT` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Pearl Slip | `pearl_slip` | `callouts-02.png` R2 C3 | `crates/engine/src/stencil/callout/decor.rs`: `pearl_slip`, `PEARL_SLIP` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Crease Flag | `crease_flag` | `callouts-02.png` R3 C1 | `crates/engine/src/stencil/callout/decor.rs`: `crease_flag`, `CREASE_FLAG` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Marsh Post | `marsh_post` | `callouts-02.png` R3 C2 | `crates/engine/src/stencil/callout/decor.rs`: `marsh_post`, `MARSH_POST` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |
| Cove Brace | `cove_brace` | `callouts-02.png` R3 C3 | `crates/engine/src/stencil/callout/decor.rs`: `cove_brace`, `COVE_BRACE` | original AI-assisted concept rebuilt in Rust | MIT OR Apache-2.0, to the extent rights apply | Callout gallery tile and `callout.insert` style |

## Rules every design follows

- The box is the recipe's logical annotation, 160 by 90 pixels; a pixel is 1/96 inch, times the page's drawing units to an inch. Coordinates below have x to the right and y up, as the cells do. W and H are the width and height.
- Contours are 2 pixels and leaders 1.5 where the recipe names no width; rules the recipe calls thin or fine, or names no width for, are 1 pixel; an anchor has a radius of 4 pixels.
- The inks are paper `#EFE9DC`, ink `#0B0B0C`, teal `#007A8C`, mist `#C3DCD6` and rust `#AE6549`. Ochre is in several ink lists and in no recipe's geometry, so no design uses it. Text is ink, or teal where the row lists no ink (Tern Whisper, Quay Elbow, Shell Murmur), or paper on a dark body (Tide Pennant, Ink Spur). Text is the drawing's default size and centred; Split Sprig's sits on its rule.
- A design has no shadow, no gradient and no theme colour. The recipe's "cream" is paper and its "black" is ink.
- A design of one paint is one shape that holds its words. A design of more paints is a group: one member for each paint, and on top a member that holds the words.

## What was chosen where a recipe says nothing

| Design | Choices (shares of W and H unless given in pixels) |
|---|---|
| Tern Whisper | Body from 0.18 H up; the tail's base 0.13 W wide, its middle kept 0.145 W from the corners; the free tip at (0.055 W, 0), bottom left. A tip on another side moves the tail to that side. |
| Pebble Reply | A capsule of radius min(0.39 H, 0.5 W) on the box's top; the hook leaves the bottom at 0.76 W and meets the right end 50 degrees below its middle; free tip (0.855 W, 0); text between the round ends. An end left of the middle mirrors the hook, and one above the capsule's middle puts it on top; the edges curl only while the end stands below and outward of the hook's foot, no further than 1.15 of the recipe's distance, and are straight otherwise, so that they never cross. |
| Reed Leader | Rules on 0 to 0.56 W at H and 0.75 H; the leader leaves at 0.875 H and turns to reach the end; free end (W less 4 px, 0.13 H). |
| Salt Bracket | The bracket 4 px from the left, its feet to 0.16 W; the dot on its middle; rules from 0.22 W to W at 0.63 H and 0.38 H; text between them. |
| Folded Husk | The fold is min(W, H) / 4. |
| Lantern Pin | A regular hexagon of half height min(0.4 H, 0.5 W) on the top; the disc 0.52 of that; the stem from the top or bottom point to the dot; free end (0.5 W, 4 px). Text in the disc, which is as wide as the badge less 8 px a side. |
| Quay Elbow | The square's side min(0.85 H, 0.55 W) at the top left; the leader leaves a side at its middle, or the top or bottom middle when the end is within the square's width; it stops at the ring; free end (0.96 W, 0.08 H). |
| Shell Murmur | The ellipse 0.8 W by 0.8 H at the top left; open bubbles of 9, 6 and 4 px radius at 0.35, 0.7 and 1 of the way from the ellipse to the end; free end (0.97 W, 0.05 H). |
| Tide Pennant | The mast 4 px from the left; the pennant from 0.43 H to 0.93 H, its notch at 0.636 of its length; free end (4 px, 4 px). |
| Ink Spur | The rectangle 0.867 W wide; the spur's base half min(0.16 H, 0.1 W) along the top and bottom and 0.16 H along the sides; strokes from 0.1 W to 0.76 W at 0.66 H and 0.38 H; free tip (W, 0.5 H). |
| Mooring Tag | The pentagon from 0.12 W; its hole at (0.23 W, 0.5 H) with radius 0.12 H outside and 0.06 H inside; the tether a cubic curve from the hole's middle to the end; free end (4 px, H less 4 px). |
| Split Sprig | The trunk at 0.5 H from 0 to the fork at 0.66 W (from W to 0.34 W for an end left of the middle); the dots min(0.42 H, H/2) above and below the end; the rule at 0.73 H from 0.05 W to 0.6 W; free end (W less 4 px, 0.5 H). |
| Bay Aperture | The note from 0.33 W, 0 to 0.46 H high; a ring of 15 px radius; the connector from the note's nearest place to the ring; free end (16 px, H less 16 px). |
| Net Float | The diamond's half height min(0.36 H, 0.3 W), its middle at 0.68 W; the leader from the end across, then down to its top point (up to its bottom one when the end is below its middle); free end (0, H). |
| Pearl Slip | A capsule of radius min(0.31 H, 0.5 W), centred; the roundel of radius min(0.15 H, 0.1 W) at 0.153 W; strokes from 0.32 W to 0.89 W at 0.62 H and 0.38 H. |
| Crease Flag | The back flag 0 to 0.79 W from 0.19 H; the front 0.17 W to W below 0.73 H; upper right corners clipped by min(12 px, a quarter of the smaller side). |
| Marsh Post | The pin's head of 7 px radius at the top left (a paint of its own, as the shaft is); its shaft 4 px wide at the head, tapering to the end; the note from the head's right edge, 0.53 H to 0.93 H; free end (7 px, 0). |
| Cove Brace | The brace at 0.73 W with feet to 0.6 W; the leader from its middle to the dot, or from its foot or head for an end left of the brace; rules from 0 to 0.54 W at 0.66 H and 0.34 H; free end (W less 4 px, 0.5 H). |

## Where a drawing differs from its board

The written recipe is the implementation target; the raster cells were resized for display.

| Design | Recipe (followed) | Picture or choice |
|---|---|---|
| Quay Elbow | a two-segment leader with an open tip | the picture has three segments |
| Every design with a dot or ring | an anchor of 4 px radius, unless the recipe states another | several pictures show larger dots |
| Mooring Tag | a pentagon | the picture's left point is cut short |
| Bay Aperture | contours of 2 px | the picture's ring is heavier than its note |
| Shell Murmur | paper ellipse and bubble circles; the bubbles are open | the picture draws open bubbles |
| Badges (Lantern Pin, Net Float) | text in the badge, 8 px from its contour | long words wrap and reach past the badge: they suit short labels, and a larger box makes the badge larger |

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-11-28 | major | The record of the 18 callout designs |
