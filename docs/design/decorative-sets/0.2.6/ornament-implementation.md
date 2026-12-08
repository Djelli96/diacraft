# Embellishments: implementation record (0.2.6)

This page records the 41 ornaments of DiaCraft's four embellishment boards, built as editable masters of the built-in **Embellishments** stencil. Each row names the board and the place on it that the ornament
was drawn from, the code that draws it, its licence and its use. The boards are DiaCraft's own design handoff: **original AI-assisted concepts, rebuilt in Rust** from the written construction recipes of
[MANIFEST.md](MANIFEST.md) ("Embellishments") and the proportions of the boards themselves. No picture of a board is in the program, nothing is traced from another product, and the reference app was never
taken apart. The stencil is DiaCraft's own and is not the theme embellishment level of Design, Variants.

* **Licence** of every row: MIT OR Apache-2.0, to the extent rights apply (the program's licence).
* **Use** of every row: a master of the stencil `embellishments` (More Shapes, General; `stencil.open`, `stencil.search`, `shape.drop`).
* **Board file**: under `docs/design/decorative-sets/0.2.6/`, where the intake of the boards places them. Positions count rows and columns from 1. Boards 1 and 2 have three columns. Boards 3 and 4 have four, and board 4 ends at R3 C3.
* **Source**: the first eighteen figures live in `crates/engine/src/stencil/embellishments.rs`. Its `board_three` and `board_four` modules contain the subsequent recipes, including their paint order and search words. A figure is written in the units of its own frame (the measure of the board's glyph) and
  becomes shares of the shape's `Width` and `Height`. The inks and weights are in `looks`, and the finished cells on each shape and member are put by `paint`.
* **Drawing rules**: [editing-commands.md](../../../editing-commands.md), "Embellishments".

## Ornaments

| Ornament | Master id | Board and place | Figure and look (symbols) | Origin |
|---|---|---|---|---|
| Tide Spandrel | `embellishments.tide-spandrel` | `embellishments/ornaments-01.png` R1 C1 | `tide_spandrel`, frame `TIDE`, `looks` 1 | original AI-assisted concept rebuilt in Rust |
| Salt Stitch | `embellishments.salt-stitch` | `embellishments/ornaments-01.png` R1 C2 | `salt_rules`, `salt_stitches`, frame `SALT`, `SALT_MEMBERS`, `looks` 2 | original AI-assisted concept rebuilt in Rust |
| Reed Rosette | `embellishments.reed-rosette` | `embellishments/ornaments-01.png` R1 C3 | `reed_petals`, `reed_core`, frame `REED`, `REED_MEMBERS`, `looks` 3 | original AI-assisted concept rebuilt in Rust |
| Ink Weir | `embellishments.ink-weir` | `embellishments/ornaments-01.png` R2 C1 | `ink_weir`, frame `WEIR`, `looks` 4 | original AI-assisted concept rebuilt in Rust |
| Tern Flights | `embellishments.tern-flights` | `embellishments/ornaments-01.png` R2 C2 | `tern_flights`, frame `TERN`, `looks` 5 | original AI-assisted concept rebuilt in Rust |
| Pebble Stop | `embellishments.pebble-stop` | `embellishments/ornaments-01.png` R2 C3 | `pebble_stop`, frame `PEBBLE`, `looks` 6 | original AI-assisted concept rebuilt in Rust |
| Kelp Frond | `embellishments.kelp-frond` | `embellishments/ornaments-01.png` R3 C1 | `kelp_stem`, `kelp_leaves`, frame `KELP`, `KELP_MEMBERS`, `looks` 7 | original AI-assisted concept rebuilt in Rust |
| Folio Seal | `embellishments.folio-seal` | `embellishments/ornaments-01.png` R3 C2 | `folio_rings`, `folio_centre`, frame `FOLIO`, `FOLIO_MEMBERS`, `looks` 8 | original AI-assisted concept rebuilt in Rust |
| Quay Knuckle | `embellishments.quay-knuckle` | `embellishments/ornaments-01.png` R3 C3 | `quay_knuckle`, frame `QUAY`, `looks` 9 | original AI-assisted concept rebuilt in Rust |
| Cairn Divider | `embellishments.cairn-divider` | `embellishments/ornaments-02.png` R1 C1 | `cairn_divider`, frame `CAIRN`, `looks` 10 | original AI-assisted concept rebuilt in Rust |
| Shell Fan | `embellishments.shell-fan` | `embellishments/ornaments-02.png` R1 C2 | `shell_fan`, frame `SHELL`, `looks` 11 | original AI-assisted concept rebuilt in Rust |
| Ledger Sprout | `embellishments.ledger-sprout` | `embellishments/ornaments-02.png` R1 C3 | `ledger_sprout`, frame `LEDGER`, `looks` 12 | original AI-assisted concept rebuilt in Rust |
| Drift Knot | `embellishments.drift-knot` | `embellishments/ornaments-02.png` R2 C1 | `drift_knot`, frame `DRIFT`, `looks` 13 | original AI-assisted concept rebuilt in Rust |
| Copper Wake | `embellishments.copper-wake` | `embellishments/ornaments-02.png` R2 C2 | `copper_waves`, `copper_baseline`, frame `COPPER`, `COPPER_MEMBERS`, `looks` 14 | original AI-assisted concept rebuilt in Rust |
| Paper Burr | `embellishments.paper-burr` | `embellishments/ornaments-02.png` R2 C3 | `paper_burr_star`, `paper_burr_disk`, frame `BURR`, `BURR_MEMBERS`, `looks` 15 | original AI-assisted concept rebuilt in Rust |
| Reef Compass | `embellishments.reef-compass` | `embellishments/ornaments-02.png` R3 C1 | `reef_points`, `reef_centre`, `reef_ticks`, frame `REEF`, `REEF_MEMBERS`, `looks` 16 | original AI-assisted concept rebuilt in Rust |
| Firth Hook | `embellishments.firth-hook` | `embellishments/ornaments-02.png` R3 C2 | `firth_arrow`, `firth_dot`, frame `FIRTH`, `FIRTH_MEMBERS`, `looks` 17 | original AI-assisted concept rebuilt in Rust |
| Silt Chain | `embellishments.silt-chain` | `embellishments/ornaments-02.png` R3 C3 | `silt_chain`, frame `SILT`, `looks` 18 | original AI-assisted concept rebuilt in Rust |
| Nacre Clasp | `embellishments.nacre-clasp` | `embellishments/embellishments-03.png` R1 C1 | `board_three::NACRE_CLASP`, ordinal 19 | original AI-assisted concept rebuilt in Rust |
| Ledge Arcade | `embellishments.ledge-arcade` | `embellishments/embellishments-03.png` R1 C2 | `board_three::LEDGE_ARCADE`, ordinal 20 | original AI-assisted concept rebuilt in Rust |
| Scree Cascade | `embellishments.scree-cascade` | `embellishments/embellishments-03.png` R1 C3 | `board_three::SCREE_CASCADE`, ordinal 21 | original AI-assisted concept rebuilt in Rust |
| Folio Wick | `embellishments.folio-wick` | `embellishments/embellishments-03.png` R1 C4 | `board_three::FOLIO_WICK`, ordinal 22 | original AI-assisted concept rebuilt in Rust |
| Shale Hourglass | `embellishments.shale-hourglass` | `embellishments/embellishments-03.png` R2 C1 | `board_three::SHALE_HOURGLASS`, ordinal 23 | original AI-assisted concept rebuilt in Rust |
| Rush Weave | `embellishments.rush-weave` | `embellishments/embellishments-03.png` R2 C2 | `board_three::RUSH_WEAVE`, ordinal 24 | original AI-assisted concept rebuilt in Rust |
| Cove Transit | `embellishments.cove-transit` | `embellishments/embellishments-03.png` R2 C3 | `board_three::COVE_TRANSIT`, ordinal 25 | original AI-assisted concept rebuilt in Rust |
| Polder Ladder | `embellishments.polder-ladder` | `embellishments/embellishments-03.png` R2 C4 | `board_three::POLDER_LADDER`, ordinal 26 | original AI-assisted concept rebuilt in Rust |
| Flint Suture | `embellishments.flint-suture` | `embellishments/embellishments-03.png` R3 C1 | `board_three::FLINT_SUTURE`, ordinal 27 | original AI-assisted concept rebuilt in Rust |
| Quill Comma | `embellishments.quill-comma` | `embellishments/embellishments-03.png` R3 C2 | `board_three::QUILL_COMMA`, ordinal 28 | original AI-assisted concept rebuilt in Rust |
| Pebble Sill | `embellishments.pebble-sill` | `embellishments/embellishments-03.png` R3 C3 | `board_three::PEBBLE_SILL`, ordinal 29 | original AI-assisted concept rebuilt in Rust |
| Reed Shuttle | `embellishments.reed-shuttle` | `embellishments/embellishments-03.png` R3 C4 | `board_three::REED_SHUTTLE`, ordinal 30 | original AI-assisted concept rebuilt in Rust |
| Rill Meander | `embellishments.rill-meander` | `embellishments/embellishments-04.png` R1 C1 | `board_four::RILL_MEANDER`, ordinal 31 | original AI-assisted concept rebuilt in Rust |
| Marsh Pod | `embellishments.marsh-pod` | `embellishments/embellishments-04.png` R1 C2 | `board_four::MARSH_POD`, ordinal 32 | original AI-assisted concept rebuilt in Rust |
| Ink Comb | `embellishments.ink-comb` | `embellishments/embellishments-04.png` R1 C3 | `board_four::INK_COMB`, ordinal 33 | original AI-assisted concept rebuilt in Rust |
| Dune Keystone | `embellishments.dune-keystone` | `embellishments/embellishments-04.png` R1 C4 | `board_four::DUNE_KEYSTONE`, ordinal 34 | original AI-assisted concept rebuilt in Rust |
| Vellum Turn | `embellishments.vellum-turn` | `embellishments/embellishments-04.png` R2 C1 | `board_four::VELLUM_TURN`, ordinal 35 | original AI-assisted concept rebuilt in Rust |
| Lichen Mosaic | `embellishments.lichen-mosaic` | `embellishments/embellishments-04.png` R2 C2 | `board_four::LICHEN_MOSAIC`, ordinal 36 | original AI-assisted concept rebuilt in Rust |
| Shoal Buoy | `embellishments.shoal-buoy` | `embellishments/embellishments-04.png` R2 C3 | `board_four::SHOAL_BUOY`, ordinal 37 | original AI-assisted concept rebuilt in Rust |
| Cairn Aperture | `embellishments.cairn-aperture` | `embellishments/embellishments-04.png` R2 C4 | `board_four::CAIRN_APERTURE`, ordinal 38 | original AI-assisted concept rebuilt in Rust |
| Wren Tracks | `embellishments.wren-tracks` | `embellishments/embellishments-04.png` R3 C1 | `board_four::WREN_TRACKS`, ordinal 39 | original AI-assisted concept rebuilt in Rust |
| Harbor Spool | `embellishments.harbor-spool` | `embellishments/embellishments-04.png` R3 C2 | `board_four::HARBOR_SPOOL`, ordinal 40 | original AI-assisted concept rebuilt in Rust |
| Frost Panes | `embellishments.frost-panes` | `embellishments/embellishments-04.png` R3 C3 | `board_four::FROST_PANES`, ordinal 41 | original AI-assisted concept rebuilt in Rust |

## DiaCraft's choices

The recipes give a window, nominal strokes and inks. These are ours.

| Choice | Value |
|---|---|
| Original glyph-window scale | 48 units per inch. A 1, 1.5, 2, 3 or 4-unit stroke at this scale is 1.5, 2.25, 3, 4.5 or 6 points. Fresh functional drops use the fitted stroke described below. |
| Default size | Fit all 41 designs to their measured functional box. The original glyph-window values below identify the art before its functional fitting. |
| Dividers | Salt Stitch, Ink Weir, Pebble Stop, Copper Wake and Silt Chain on the first two boards. The additional divider windows belong to Nacre Clasp, Ledge Arcade, Polder Ladder, Reed Shuttle, Rill Meander, Ink Comb and Harbor Spool. Cairn Divider is divider by name but its board figure is nearly square, so it is compact |
| Strokes | Flat ends and mitred joins, no rounding; solid lines |
| Inks | Literal colours, so a theme leaves them; the five of the manifest's six that the figures use are paper `#EFE9DC`, ink `#0B0B0C`, teal `#007A8C`, rust `#AE6549` and mist `#C3DCD6` |
| Connection points | Four on the original glyph-window designs. Each new functional master has zero ports |
| One shape or a group | A single shape where one fill and one line are enough and its sections are at most the eight the window reads (13). The other 28 are groups with separately editable members. Kelp Frond separates its leaves and stem to keep each within the eight-section limit |

| Ornament | Original glyph window, inches |
|---|---|
| Tide Spandrel | 1.000 × 1.000 |
| Salt Stitch | 2.083 × 0.172 |
| Reed Rosette | 0.889 × 1.000 |
| Ink Weir | 2.083 × 0.565 |
| Tern Flights | 1.000 × 0.958 |
| Pebble Stop | 2.083 × 0.380 |
| Kelp Frond | 1.000 × 0.876 |
| Folio Seal | 1.000 × 1.000 |
| Quay Knuckle | 1.000 × 0.870 |
| Cairn Divider | 1.000 × 0.739 |
| Shell Fan | 1.000 × 0.568 |
| Ledger Sprout | 0.698 × 1.000 |
| Drift Knot | 1.000 × 1.000 |
| Copper Wake | 2.083 × 0.433 |
| Paper Burr | 1.000 × 1.000 |
| Reef Compass | 1.000 × 0.947 |
| Firth Hook | 1.000 × 0.554 |
| Silt Chain | 2.083 × 0.359 |
| Nacre Clasp | 2.083 × 0.417 |
| Ledge Arcade | 2.083 × 0.561 |
| Scree Cascade | 1.000 × 1.000 |
| Folio Wick | 0.545 × 1.000 |
| Shale Hourglass | 1.000 × 1.000 |
| Rush Weave | 1.000 × 1.000 |
| Cove Transit | 1.000 × 0.354 |
| Polder Ladder | 2.083 × 0.260 |
| Flint Suture | 1.000 × 0.513 |
| Quill Comma | 0.568 × 1.000 |
| Pebble Sill | 1.000 × 0.452 |
| Reed Shuttle | 1.417 × 0.583 |
| Rill Meander | 2.083 × 0.294 |
| Marsh Pod | 1.000 × 0.900 |
| Ink Comb | 1.965 × 0.583 |
| Dune Keystone | 1.000 × 0.524 |
| Vellum Turn | 1.000 × 1.000 |
| Lichen Mosaic | 1.000 × 1.000 |
| Shoal Buoy | 1.000 × 0.781 |
| Cairn Aperture | 1.000 × 0.920 |
| Wren Tracks | 0.852 × 1.000 |
| Harbor Spool | 1.599 × 0.583 |
| Frost Panes | 1.000 × 0.806 |

## Where the written recipe and the picture differ

For the first two boards, the recipe is the implementation target for strokes and inks; the raster cells were resized for display. Where the recipe leaves a shape open, the picture decides.

| Ornament | Recipe and picture | What the program draws |
|---|---|---|
| All | Stated or default strokes of 1 to 3 units; the board cells show most lines thinner, most visibly Drift Knot (stated 3 units), the Folio Seal ticks and the Shell Fan rays | The recipe's widths |
| All | Several ink lists name mist and ochre; no figure of either board uses them (the ochre specks on some rules are raster fringes) | The inks the figures show |
| Tide Spandrel | Three arcs; the picture also draws the two straight edges that close them | The arcs and the two edges |
| Salt Stitch | A straight divider; the picture breaks the rule where the stitches stand | Two rules and the stitches between them |
| Reed Rosette | Six diamond petals; the picture's four slanted petals are parallelograms | The picture's six outlines |
| Copper Wake | Two sine arcs | Two elliptical arcs for each wave, fitted to the picture |
| Paper Burr | The middle cut out as a paper disk | A star and a disk filled with the paper ink, so that the disk shows the paper on any page |

### Construction on boards 3 and 4

The figures use the dimensions and nominal weights in the written recipes. Harbor Spool uses nine winding marks and Lichen Mosaic follows the four quadrant anchors in its recipe. Shoal Buoy clips each stripe with two elliptical arcs. Quill Comma uses two editable cubic rows for the wedge. Folio Wick and Marsh Pod also use native cubics. Marsh Pod rises to the right on paper. Its −42° design angle is measured in the board’s downward-y coordinates.

All 41 functions use the observed metric box on US and metric pages. The catalogue reports only the metric measurement. Each scoped universal name selects the corresponding native design. New functional masters have zero connection points and carry the angle and protections of their slot. Existing drawings retain their document-local masters.

The default Quick Shapes are Copper Wake and Tide Spandrel. Reset restores that pair. A drawing keeps its saved custom list, including an empty list. Existing master IDs still resolve to their document-local definitions.

| Native design | Scoped import name | Metric box (mm) | Drop angle | Protection or control |
|---|---|---|---|---|
| Tide Spandrel | Wave corner | 20 × 20 | 0° | aspect locked |
| Salt Stitch | Braid section | 10 × 20 | 0° | Free |
| Reed Rosette | Op-art tile | 20 × 20 | 0° | Free |
| Ink Weir | Egyptian section | 10 × 15 | 0° | aspect locked |
| Tern Flights | Triangle section | 20 × 10 | 0° | Free |
| Pebble Stop | Cross end-cap | 20 × 10 | 90° | Free |
| Kelp Frond | Celtic ornament | 22 × 10 | 0° | Free |
| Folio Seal | Art deco circle | 5 × 5 | 0° | Free |
| Quay Knuckle | Egyptian corner | 15 × 15 | 0° | aspect locked |
| Cairn Divider | Roman section | 10 × 10 | 0° | Free |
| Shell Fan | Arc ornament | 75 × 35 | 0° | aspect locked |
| Ledger Sprout | Egyptian end-cap | 2.5 × 15 | 0° | aspect locked |
| Drift Knot | Greek corner | 30 × 30 | 0° | aspect locked, hidden corner-size control at 0.5W |
| Copper Wake | Wave section | 10 × 10 | 0° | aspect locked |
| Paper Burr | Star section | 65 × 7 | 180° | ungroup locked |
| Reef Compass | Diamond tile | 20 × 20 | 0° | Free |
| Firth Hook | Wave corner 3 | 20 × 10 | 0° | Free |
| Silt Chain | Greek border | 114.5 × 17.5 | 0° | height and ungroup locked, length control at 0.131W |
| Nacre Clasp | Cross section | 20 × 15 | 90° | Free |
| Scree Cascade | Zigzag tile | 20 × 20 | 0° | Free |
| Folio Wick | Graphic tile | 15 × 30 | 0° | Free |
| Shale Hourglass | Art deco tile | 20 × 20 | 0° | Free |
| Rush Weave | Checker section | 10 × 10 | 0° | Free |
| Cove Transit | Wave section 2 | 20 × 10 | 0° | Free |
| Flint Suture | Braid corner | 20 × 20 | 0° | Free |
| Quill Comma | Wave corner 2 | 10 × 20 | 0° | Free |
| Pebble Sill | Button ornament | 10 × 10 | 0° | depth control at 0.1W |
| Rill Meander | Greek section | 15 × 17.5 | 0° | aspect and ungroup locked |
| Marsh Pod | Braid end-cap | 20 × 20 | 0° | Free |
| Lichen Mosaic | Wave tile | 20 × 20 | 0° | Free |
| Shoal Buoy | Cross corner | 20 × 20 | 0° | Free |
| Harbor Spool | Weave tile | 20 × 20 | 0° | Free |

The nine original perimeter constructions use the same registry and their own measured boxes. Their outer and inner edges surround an open drawing area. The shaping code is in `embellishments/frames.rs`. Ledge Arcade turns its three-scallop arcade inwards on all four edges. Polder Ladder carries its paired rails and struts around the page. Reed Shuttle repeats paired kites with contrasting diamonds at the joins. Ink Comb turns its seven-tooth pattern inwards. Dune Keystone carries sloping blocks into four mitres. Vellum Turn places its fold at each corner. Cairn Aperture opens its rule around the inset square. Wren Tracks rotates its paired tracks along each edge. Frost Panes uses rectangular rails and corner triangles around the image opening.

| Native frame | Scoped import name | Metric box (mm) | Drop angle | Control |
|---|---|---|---|---|
| Ledge Arcade | Classic frame | 185 × 272 | 0° | Free, fixed-thickness frame |
| Polder Ladder | Multi line frame | 186 × 273 | 0° | Free, fixed-thickness frame |
| Reed Shuttle | Jewel frame | 186 × 273 | 0° | Free, fixed-thickness frame |
| Ink Comb | Art deco frame | 185 × 272 | 0° | Thickness control at 0.068W |
| Dune Keystone | Chiseled frame | 185 × 272 | 0° | Thickness control at 0.054W |
| Vellum Turn | Square frame | 185 × 272 | 0° | Thickness control at 0.027W |
| Cairn Aperture | Single line frame | 185 × 272 | 0° | Free, fixed-thickness frame |
| Wren Tracks | Fun frame | 185 × 272 | 0° | Free, fixed-thickness frame |
| Frost Panes | Photo frame | 185 × 272 | 0° | Thickness control at 0.054W |

All nine store `User.AntiScale` of 1. The page margin is 6 mm on Reed Shuttle and Polder Ladder and 6.25 mm on the other seven. Dune Keystone, Vellum Turn and Frost Panes also store `User.Scale` of 1. On the four adjustable frames the stable row is `Controls.Thickness.X`, at local y = 0 with XCon 2, YCon 1 and CanGlue 1. Editing its X cell changes the band and keeps the outer box. Undo restores the prior geometry. The five fixed-thickness frames have no thickness control.


For fresh functional drops, each nominal stroke in glyph units uses the same uniform physical scale as its motif. DiaCraft sets LineWeight once as a paper length. Resizing the instance leaves that weight fixed. Rill Meander fits 78 units into 15 mm and its four-unit stroke becomes approximately 0.769 mm. Harbor Spool fits each winding to its own copy. Its two-unit lines occupy half the four-unit winding pitch. The horizontal and turned copies use separate editable members. Existing local or overridden weights retain their saved values.

The measured winding strokes are 0.270 mm and 0.541 mm. Both 96 and 240 dpi page exports show three square pulses in Rill Meander and nine windings in each spool. The stored widths survive resize and reopen in all three drawing formats.

The functional ornament controls have stable native names. Each starts at local y = 0 with XCon 2 and CanGlue 1. Silt Chain’s visible `Controls.Length.X` starts at 0.131W and Pebble Sill’s visible `Controls.Depth.X` starts at 0.1W, both with YCon 1. Drift Knot’s hidden `Controls.Corner.X` starts at 0.5W with YCon 6. Sheet edits to X and Undo are tested separately from pointer gestures.

Fresh Silt Chain groups contain a left stop, the chain and a right stop. Normal resizing obeys the height lock. For the top-level Length grip, the native model maps signed local travel to a thickness change and clamps X within the box. It provides a single undoable edit of the actual grip X and guarded Height. A terminal member’s width is the smaller of one quarter of Height and one fifth of Width. A typed X-only edit changes the run without invoking the grip model.

In the measured metric Greek border trial, a (+0.213, +0.142) in page request raised the 17.5 mm outer height to about 24.1 mm and added about 0.064 in to member 1’s width. The native model is checked at that starting state with an untouched instance. The US trial started at a different height. The requested page movement does not disclose final local X or a general gain. The Button trial establishes X movement only. Pebble Sill’s visual depth is DiaCraft’s own construction. Greek corner had no distinct marker in those trials.

For frames, the Chiseled and Square trials changed control and member readings, Photo changed control position, and Art deco changed text-block size and placement. Ink Comb’s Thickness row drives its text field as well as its band. The perimeter laws are native constructions. The shared pointer interaction for Control rows belongs. Ordinary pointer resizing is tested through the existing window handles.

## Limits

* Paper Burr and Nacre Clasp drop as turned groups. Native and VSDX preserve their angles, and so does `.odg`: the members are written turned and the group's turn is kept in DiaCraft's document file.
* The ODG writer reports rectangle stand-ins for Folio Wick, Quill Comma’s wedge and Marsh Pod’s shell. Its extension retains their editable cubic outlines for DiaCraft. The combined 41-ornament fixture also carries cross-shape formulas that another editor’s save may discard.
* A group ornament's text is its group's own; an `.odg` save refuses text typed on any group, these among them.
* The cell values follow the file formats: `.odg` holds lengths in hundredths of a millimetre.
* The files have not been opened in the reference app, LibreOffice Draw or draw.io.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-11-28 | minor | Added the first 32 functional drops, scoped aliases, protection and Quick Shapes defaults. |
| 2026-11-28 | minor | Recorded board cells, code symbols and provisional sizes for the 23 further ornaments. |
