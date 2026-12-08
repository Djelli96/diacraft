# Container designs: implementation record (0.2.6)

This page records the 15 container designs of the boards `containers-01` and `containers-02` that DiaCraft draws as real, editable shapes. Each row names the design, the
board and the place on it, the code that draws it, its origin, its licence and its use. The boards are DiaCraft's own design handoff: **original AI-assisted concepts, rebuilt in Rust** from the written
construction recipes (the geometry, the strokes and the inks). No picture of a board is in the program, and nothing is traced from another product. The reference app was never taken apart.

* **Licence** of every row: MIT OR Apache-2.0, to the extent rights apply (the program's licence).
* **Use** of every row: a design of the Insert tab's Container gallery and the Container Format tab's Container Styles gallery, put on a page by `container.add` and `container.style`.
* **Board file**: under `docs/design/decorative-sets/0.2.6/`. Positions are rows and columns of the board's three-by-three cells, counted from 1 (board 1 holds eight designs, board 2 seven).
* **Drawing rules**: [editing-commands.md](../../../editing-commands.md), "Containers". A unit is 1/72 inch on paper, and a design is drawn on a
  container of 240 by 130 units with the heading along the top. One recipe draws the container, its gallery tile and its renderings: the tile is the shape the command makes, drawn by the renderer.

## The designs

| Design | Board and place | Source | Origin |
|---|---|---|---|
| Marsh Header | `containers/containers-01.png` R1 C1 | `crates/engine/src/stencil/container/designs.rs`: `marsh_header` | original AI-assisted concept rebuilt in Rust |
| Folio Tab | `containers/containers-01.png` R1 C2 | `crates/engine/src/stencil/container/designs.rs`: `folio_tab` | original AI-assisted concept rebuilt in Rust |
| Quarry Lane | `containers/containers-01.png` R1 C3 | `crates/engine/src/stencil/container/designs.rs`: `quarry_lane` | original AI-assisted concept rebuilt in Rust |
| Reed Sleeve | `containers/containers-01.png` R2 C1 | `crates/engine/src/stencil/container/designs.rs`: `reed_sleeve` | original AI-assisted concept rebuilt in Rust |
| Lacuna Rim | `containers/containers-01.png` R2 C2 | `crates/engine/src/stencil/container/designs.rs`: `lacuna_rim` | original AI-assisted concept rebuilt in Rust |
| Sail Canopy | `containers/containers-01.png` R2 C3 | `crates/engine/src/stencil/container/designs.rs`: `sail_canopy` | original AI-assisted concept rebuilt in Rust |
| Pier Posts | `containers/containers-01.png` R3 C1 | `crates/engine/src/stencil/container/designs.rs`: `pier_posts` | original AI-assisted concept rebuilt in Rust |
| Dune Pocket | `containers/containers-01.png` R3 C2 | `crates/engine/src/stencil/container/designs.rs`: `dune_pocket` | original AI-assisted concept rebuilt in Rust |
| Sounding Bay | `containers/containers-02.png` R1 C1 | `crates/engine/src/stencil/container/designs.rs`: `sounding_bay` | original AI-assisted concept rebuilt in Rust |
| Elm Ledger | `containers/containers-02.png` R1 C2 | `crates/engine/src/stencil/container/designs.rs`: `elm_ledger` | original AI-assisted concept rebuilt in Rust |
| Harbor Hinge | `containers/containers-02.png` R1 C3 | `crates/engine/src/stencil/container/designs.rs`: `harbor_hinge` | original AI-assisted concept rebuilt in Rust |
| Tern Nest | `containers/containers-02.png` R2 C1 | `crates/engine/src/stencil/container/designs.rs`: `tern_nest` | original AI-assisted concept rebuilt in Rust |
| Coil Frame | `containers/containers-02.png` R2 C2 | `crates/engine/src/stencil/container/designs.rs`: `coil_frame` | original AI-assisted concept rebuilt in Rust |
| Silt Terrace | `containers/containers-02.png` R2 C3 | `crates/engine/src/stencil/container/designs.rs`: `silt_terrace` | original AI-assisted concept rebuilt in Rust |
| Polder Rail | `containers/containers-02.png` R3 C1 | `crates/engine/src/stencil/container/designs.rs`: `polder_rail` | original AI-assisted concept rebuilt in Rust |

## Where the recipe and the picture differ

The written recipe is the implementation target: its geometry, inks and strokes, and for a stroke it does not state, the boards' default (a 2 unit outer keyline and 1 unit subdivisions). The raster
cells were resized for display. Where a recipe is silent on a proportion, it is taken from the picture.

| Design | The code | The picture |
|---|---|---|
| Every design | the nominal box is 240 by 130 units | boxes drawn about 2.0 wide for 1 high |
| Marsh Header | an 18 % header (the recipe) | about 19 % |
| Folio Tab | a 32 % tab, 20 % high | a tab about 34 % wide and 17 % high |
| Quarry Lane | 20 % label column | about 21 % |
| Lacuna Rim | the rule 20 % down, 1 unit | the same place |
| Pier Posts | the rails 1 unit, flush with the posts | posts a little past the rails |
| Dune Pocket | a 42 % tab, 20 % high | a tab about 17 % high |
| Sounding Bay | a header a quarter high (the recipe) | about 32 % |
| Elm Ledger | a 1 unit underline 20 % down | a heavier underline about 26 % down |
| Harbor Hinge | rivets near the ends of the stripe, the title between them | rivets at about a fifth and three quarters of the way up |
| Tern Nest | the header divider 20 % down | about 27 % down |
| Coil Frame | a 1 unit header rule 20 % down; the inner arc concentric with the corner | a heavier rule about 27 % down; the inner arc a little larger |
| Silt Terrace | the bay from the middle, 20 % high | the bay from about 51 %, about 16 % high |
| Polder Rail | rails and end caps of 2 units | rails about twice as heavy |

The fixed lengths a recipe does not state, taken from the picture: Reed Sleeve's right corners 14 units; Lacuna Rim's pill 30; Sail Canopy's bevel 16 each side; Pier Posts' posts 5 (the recipe);
Dune Pocket's clipped corner 24; Elm Ledger's ticks 5 wide at 8, 21 and 34; Harbor Hinge's rivets of radius 6, at 88 % and 12 % up the stripe (nearer its ends than the picture's 80 % and 24 %, so that a title has the stripe between them); Tern Nest's nest 5 inside, radius 10 (the recipe);
Coil Frame's corners 17 and 36 with an inner arc of 30; Polder Rail's end caps 9 each way. A fixed length shrinks in a container whose shorter side is under 130 units.

The three designs whose device runs down the side (Quarry Lane, Reed Sleeve, Harbor Hinge) carry their heading in it, written up the box, and start with their heading on the left. The ochre ink that
several inks columns list appears in no geometry.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-11-28 | major | The record of the 15 container designs |
