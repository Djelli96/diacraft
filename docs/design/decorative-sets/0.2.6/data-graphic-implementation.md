# Data graphic styles: implementation record (0.2.6)

This page records the 16 data graphic styles that DiaCraft draws as real, editable shapes. Each row names the board and the place on it that the design was drawn from, the code
that draws it, its licence and its use. The boards are DiaCraft's own design handoff: **original AI-assisted concepts, rebuilt in Rust** from the written construction recipes (the geometry, the
strokes and the inks). No picture of a board is in the program, and nothing is traced from another product. The reference app was never taken apart.

* **Licence** of every row: MIT OR Apache-2.0, to the extent rights apply (the program's licence).
* **Use** of every row: a style of the Data tab's Data Graphics gallery and of the command `data_graphic.apply`.
* **Board file**: under `docs/design/decorative-sets/0.2.6/`. Positions are rows and columns of a board's cells, three across, counted from 1; the last cell of each board is empty.
* **Source**: `crates/engine/src/draw/data_graphic/recipes.rs` (the recipes), `build.rs` (how a part becomes a shape) and `mod.rs` (what a graphic follows).
* **Drawing rules**: [editing-commands.md](../../../editing-commands.md), "Data graphics". A unit is 1/96 inch on paper: a 2-unit keyline is 1.5 point. Strokes are paper lengths. Every graphic also holds an undrawn `field` rectangle that keeps its box (`mod.rs`: `parts_of`).

## Designs

| Design | Board and place | Source | Field (units) | Follows | Origin |
|---|---|---|---|---|---|
| Estuary Gauge | `data-graphics/data-01.png` R1 C1 | `recipes.rs`: `estuary_gauge` | 120 × 32 | a number | original AI-assisted concept rebuilt in Rust |
| Reef Beads | `data-graphics/data-01.png` R1 C2 | `recipes.rs`: `reef_beads` | 120 × 32 | nothing | original AI-assisted concept rebuilt in Rust |
| Ink Reservoir | `data-graphics/data-01.png` R1 C3 | `recipes.rs`: `ink_reservoir` | 32 × 120 | a number | original AI-assisted concept rebuilt in Rust |
| Lantern States | `data-graphics/data-01.png` R2 C1 | `recipes.rs`: `lantern_states` | 120 × 32 | nothing | original AI-assisted concept rebuilt in Rust |
| Salt Horizon | `data-graphics/data-01.png` R2 C2 | `recipes.rs`: `salt_horizon` | 120 × 32 | nothing | original AI-assisted concept rebuilt in Rust |
| Shingle Stack | `data-graphics/data-01.png` R2 C3 | `recipes.rs`: `shingle_stack` | 48 × 48 | nothing | original AI-assisted concept rebuilt in Rust |
| Tidal Orbit | `data-graphics/data-01.png` R3 C1 | `recipes.rs`: `tidal_orbit` | 48 × 48 | a number | original AI-assisted concept rebuilt in Rust |
| Quill Tally | `data-graphics/data-01.png` R3 C2 | `recipes.rs`: `quill_tally` | 120 × 32 | nothing | original AI-assisted concept rebuilt in Rust |
| Harbor Dial | `data-graphics/data-02.png` R1 C1 | `recipes.rs`: `harbor_dial` | 48 × 48 | a number | original AI-assisted concept rebuilt in Rust |
| Sedge Flags | `data-graphics/data-02.png` R1 C2 | `recipes.rs`: `sedge_flags` | 120 × 32 | nothing | original AI-assisted concept rebuilt in Rust |
| Pearl Steps | `data-graphics/data-02.png` R1 C3 | `recipes.rs`: `pearl_steps` | 120 × 32 | nothing | original AI-assisted concept rebuilt in Rust |
| Kelp Spark | `data-graphics/data-02.png` R2 C1 | `recipes.rs`: `kelp_spark` | 120 × 32 | nothing | original AI-assisted concept rebuilt in Rust |
| Sail Tag | `data-graphics/data-02.png` R2 C2 | `recipes.rs`: `sail_tag` | 120 × 32 | the text of a field | original AI-assisted concept rebuilt in Rust |
| Cove Signal | `data-graphics/data-02.png` R2 C3 | `recipes.rs`: `cove_signal` | 120 × 32 | nothing | original AI-assisted concept rebuilt in Rust |
| Mica Meter | `data-graphics/data-02.png` R3 C1 | `recipes.rs`: `mica_meter` | 120 × 32 | nothing | original AI-assisted concept rebuilt in Rust |
| Current Split | `data-graphics/data-02.png` R3 C2 | `recipes.rs`: `current_split` | 120 × 32 | nothing | original AI-assisted concept rebuilt in Rust |

## The values shown

The four designs that draw a number show the recipe's values in their gallery pictures: Estuary Gauge 65 %, Ink Reservoir 60 %, Tidal Orbit 72 %, and Harbor Dial 68 %, which the recipe states
only as "angled to upper right" and the board shows at about that angle. The notch of Estuary Gauge stays at 80 % of the track; it is a fixed mark with no meaning of its own.

The other eleven show the values of their boards and keep them: Reef Beads four of seven, Lantern States its three lamps, Salt Horizon bars of 75, 50 and 30 %, Shingle Stack six of ten, Quill
Tally a group of five, Sedge Flags three flags with two teal, Pearl Steps five circles of 6 to 22 units, Kelp Spark its five points, Cove Signal its three marks, Mica Meter three of five and
Current Split 50, 30 and 20 %. Sail Tag shows its two strokes in its gallery picture only; a tag that is applied shows the text of its field instead.

## Where the written recipe and the picture differ, and what the recipes do not say

The written recipe is the implementation target; the raster cells are specimens.

| Matter | What the code does |
|---|---|
| The fields | A linear sample is 120 × 32 units and a radial one 48 × 48, as the recipe notes say. Ink Reservoir is a linear sample drawn upright, in 32 × 120. Shingle Stack, two columns of five blocks, takes 48 × 48 so that its blocks keep the board's proportions. |
| Inks | A design lists the inks of its recipe row. A design draws only inks of its list; several list inks (ochre, rust, paper) that none of its shapes needs. |
| Stroke widths | The widths the recipe gives; otherwise 2 units for an outline (a keyline) and 1.5 units for a mark, a baseline, a text stroke, the thin frame of Current Split and the outlines of Shingle Stack's small blocks. |
| Square ends | The strokes of Quill Tally, Kelp Spark, Harbor Dial's needle, the poles and the baselines have flat ends (`LineCap` 1). |
| Pearl Steps | The circles are 6, 10, 14, 18 and 22 units across (the recipe gives the ends), spaced evenly by 6 units. |
| Salt Horizon | Lengths are shares of the field's width from one baseline at the left. |

## What is not decided

The clean specifications say how a data bar draws a field's value (empty at the minimum, full at the maximum), and that a text callout shows a field's value. They say nothing that fixes how the other
eleven designs would read data. Owed spec wording, for research or an owner ruling:

1. **Unit counts** (Reef Beads, Shingle Stack, Mica Meter, Quill Tally): how many beads, blocks, diamonds or strokes a value fills, and how a value between two whole units rounds.
2. **Several values** (Salt Horizon, Current Split, Kelp Spark): which fields give the bars, the segments and the points, and how they are scaled or made shares of a whole.
3. **States** (Lantern States, Cove Signal, Sedge Flags, Pearl Steps): the thresholds or rules that pick a state, and which rule wins when two hold.
