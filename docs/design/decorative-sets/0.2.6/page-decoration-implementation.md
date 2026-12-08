# Page backgrounds and borders: implementation record (0.2.6)

This page records the 48 designs of collection A that DiaCraft draws as real, editable shapes: 24 page backgrounds and 24 borders with titles. Each row names the board and the
place on it that the design was drawn from, the code that draws it, its licence and its use. The boards are DiaCraft's own design handoff: **original AI-assisted concepts, rebuilt in Rust** from
the written construction recipes (the geometry, the strokes and the inks). No picture of a board is in the program, and nothing is traced from another product. The reference app was never
taken apart.

* **Licence** of every row: MIT OR Apache-2.0, to the extent rights apply (the program's licence).
* **Use** of every row: a design of the Design tab's Backgrounds or Borders & Titles gallery, the commands `page.design_background` and `page.design_border`.
* **Board file**: under `docs/design/decorative-sets/0.2.6/`, where the intake of the boards places them. Positions are rows and columns of the board's twelve cells, counted from 1.
* **Drawing rules**: [editing-commands.md](../../../editing-commands.md), "Page designs". Shares of the page are of its width and height; units are of a 400 by 300 logical page, with
  `U = MIN(PageWidth/400, PageHeight/300)`.

## Where the written recipe and the picture differ

The written recipe is the implementation target; the raster cells were resized for display. These cells differ from the recipe and the code follows the recipe:

| Design | Recipe (followed) | Picture |
|---|---|---|
| Brackish Lintel | a 2-unit rust rule, 74 % of the width | a thicker rust bar |
| Jetty Teeth | six narrow teeth | five teeth |
| Basalt Steps | three steps of 14 % width, 12, 24 and 36 % of the height | steps drawn about 22 % wide each |
| Dockside Seal | the disc in the middle of the foot, the nameplate beside it | the disc left of the middle |
| Salt Ladder | ticks 11 % of the height apart | ticks about 15 % apart |

The nominal strokes are those the recipe states. A frame whose recipe says only "thin" is the 2-unit perimeter, as the board shows it; a "thin" or "fine" inner rule with no width is 1 unit. A title letter is 13 units on a paper length, in ink on a light plate
and in paper on a dark one. The ochre ink that several palettes list appears in no geometry of collection A.

## Page backgrounds

| Design | Board and place | Source | Origin |
|---|---|---|---|
| Brackish Lintel | `page-backgrounds/folio-a-01.png` R1 C1 | `crates/engine/src/draw/decor/backgrounds.rs`: `brackish_lintel` | original AI-assisted concept rebuilt in Rust |
| Inkwell Bank | `page-backgrounds/folio-a-01.png` R1 C2 | `crates/engine/src/draw/decor/backgrounds.rs`: `inkwell_bank` | original AI-assisted concept rebuilt in Rust |
| Shallow Sound | `page-backgrounds/folio-a-01.png` R1 C3 | `crates/engine/src/draw/decor/backgrounds.rs`: `shallow_sound` | original AI-assisted concept rebuilt in Rust |
| Opposite Shores | `page-backgrounds/folio-a-01.png` R1 C4 | `crates/engine/src/draw/decor/backgrounds.rs`: `opposite_shores` | original AI-assisted concept rebuilt in Rust |
| Mica Fold | `page-backgrounds/folio-a-01.png` R2 C1 | `crates/engine/src/draw/decor/backgrounds.rs`: `mica_fold` | original AI-assisted concept rebuilt in Rust |
| Double Swell | `page-backgrounds/folio-a-01.png` R2 C2 | `crates/engine/src/draw/decor/backgrounds.rs`: `double_swell` | original AI-assisted concept rebuilt in Rust |
| Ripple Reach | `page-backgrounds/folio-a-01.png` R2 C3 | `crates/engine/src/draw/decor/backgrounds.rs`: `ripple_reach` | original AI-assisted concept rebuilt in Rust |
| Nested Quay | `page-backgrounds/folio-a-01.png` R2 C4 | `crates/engine/src/draw/decor/backgrounds.rs`: `nested_quay` | original AI-assisted concept rebuilt in Rust |
| Sounding Grid | `page-backgrounds/folio-a-01.png` R3 C1 | `crates/engine/src/draw/decor/backgrounds.rs`: `sounding_grid` | original AI-assisted concept rebuilt in Rust |
| Reed Dots | `page-backgrounds/folio-a-01.png` R3 C2 | `crates/engine/src/draw/decor/backgrounds.rs`: `reed_dots` | original AI-assisted concept rebuilt in Rust |
| Estuary Wash | `page-backgrounds/folio-a-01.png` R3 C3 | `crates/engine/src/draw/decor/backgrounds.rs`: `BACKGROUNDS` entry `estuary-wash` (Ground::Linear) | original AI-assisted concept rebuilt in Rust |
| Basalt Steps | `page-backgrounds/folio-a-01.png` R3 C4 | `crates/engine/src/draw/decor/backgrounds.rs`: `basalt_steps` | original AI-assisted concept rebuilt in Rust |
| Tern Cut | `page-backgrounds/folio-a-02.png` R1 C1 | `crates/engine/src/draw/decor/backgrounds.rs`: `tern_cut` | original AI-assisted concept rebuilt in Rust |
| Slipway Rise | `page-backgrounds/folio-a-02.png` R1 C2 | `crates/engine/src/draw/decor/backgrounds.rs`: `slipway_rise` | original AI-assisted concept rebuilt in Rust |
| Folio Seam | `page-backgrounds/folio-a-02.png` R1 C3 | `crates/engine/src/draw/decor/backgrounds.rs`: `folio_seam`, `BACKGROUNDS` entry `folio-seam` (Ground::Mist) | original AI-assisted concept rebuilt in Rust |
| Shoal Window | `page-backgrounds/folio-a-02.png` R1 C4 | `crates/engine/src/draw/decor/backgrounds.rs`: `shoal_window` | original AI-assisted concept rebuilt in Rust |
| Spindle Rain | `page-backgrounds/folio-a-02.png` R2 C1 | `crates/engine/src/draw/decor/backgrounds.rs`: `spindle_rain` | original AI-assisted concept rebuilt in Rust |
| Reef Shelf | `page-backgrounds/folio-a-02.png` R2 C2 | `crates/engine/src/draw/decor/backgrounds.rs`: `reef_shelf` | original AI-assisted concept rebuilt in Rust |
| Salt Ladder | `page-backgrounds/folio-a-02.png` R2 C3 | `crates/engine/src/draw/decor/backgrounds.rs`: `salt_ladder` | original AI-assisted concept rebuilt in Rust |
| Silt Halo | `page-backgrounds/folio-a-02.png` R2 C4 | `crates/engine/src/draw/decor/backgrounds.rs`: `BACKGROUNDS` entry `silt-halo` (Ground::RadialTopRight) | original AI-assisted concept rebuilt in Rust |
| Jetty Teeth | `page-backgrounds/folio-a-02.png` R3 C1 | `crates/engine/src/draw/decor/backgrounds.rs`: `jetty_teeth` | original AI-assisted concept rebuilt in Rust |
| Firth Fan | `page-backgrounds/folio-a-02.png` R3 C2 | `crates/engine/src/draw/decor/backgrounds.rs`: `firth_fan` | original AI-assisted concept rebuilt in Rust |
| Pebble Slope | `page-backgrounds/folio-a-02.png` R3 C3 | `crates/engine/src/draw/decor/backgrounds.rs`: `pebble_slope` | original AI-assisted concept rebuilt in Rust |
| Tidal Fold | `page-backgrounds/folio-a-02.png` R3 C4 | `crates/engine/src/draw/decor/backgrounds.rs`: `tidal_fold` | original AI-assisted concept rebuilt in Rust |

## Borders and titles

| Design | Board and place | Source | Origin |
|---|---|---|---|
| Harbor Docket | `borders-and-titles/folio-a-01.png` R1 C1 | `crates/engine/src/draw/decor/borders.rs`: `harbor_docket`, `harbor_docket_title` | original AI-assisted concept rebuilt in Rust |
| Folded Current | `borders-and-titles/folio-a-01.png` R1 C2 | `crates/engine/src/draw/decor/borders.rs`: `folded_current`, `folded_current_title` | original AI-assisted concept rebuilt in Rust |
| Reed Ledger | `borders-and-titles/folio-a-01.png` R1 C3 | `crates/engine/src/draw/decor/borders.rs`: `reed_ledger`, `reed_ledger_title` | original AI-assisted concept rebuilt in Rust |
| Beacon Notch | `borders-and-titles/folio-a-01.png` R1 C4 | `crates/engine/src/draw/decor/borders.rs`: `beacon_notch`, `beacon_notch_title` | original AI-assisted concept rebuilt in Rust |
| Mooring Plate | `borders-and-titles/folio-a-01.png` R2 C1 | `crates/engine/src/draw/decor/borders.rs`: `mooring_plate`, `mooring_plate_title` | original AI-assisted concept rebuilt in Rust |
| Slipcase Rule | `borders-and-titles/folio-a-01.png` R2 C2 | `crates/engine/src/draw/decor/borders.rs`: `slipcase_rule`, `slipcase_rule_title` | original AI-assisted concept rebuilt in Rust |
| Narrows Tab | `borders-and-titles/folio-a-01.png` R2 C3 | `crates/engine/src/draw/decor/borders.rs`: `narrows_tab`, `narrows_tab_title` | original AI-assisted concept rebuilt in Rust |
| Sextant Corners | `borders-and-titles/folio-a-01.png` R2 C4 | `crates/engine/src/draw/decor/borders.rs`: `sextant_corners`, `sextant_corners_title` | original AI-assisted concept rebuilt in Rust |
| Mudflat Ribbon | `borders-and-titles/folio-a-01.png` R3 C1 | `crates/engine/src/draw/decor/borders.rs`: `mudflat_ribbon`, `mudflat_ribbon_title` | original AI-assisted concept rebuilt in Rust |
| Tapered Quill | `borders-and-titles/folio-a-01.png` R3 C2 | `crates/engine/src/draw/decor/borders.rs`: `tapered_quill`, `tapered_quill_title` | original AI-assisted concept rebuilt in Rust |
| Pond Gate | `borders-and-titles/folio-a-01.png` R3 C3 | `crates/engine/src/draw/decor/borders.rs`: `pond_gate`, `pond_gate_title` | original AI-assisted concept rebuilt in Rust |
| Cairn Margin | `borders-and-titles/folio-a-01.png` R3 C4 | `crates/engine/src/draw/decor/borders.rs`: `cairn_margin`, `cairn_margin_title` | original AI-assisted concept rebuilt in Rust |
| Ferry Ticket | `borders-and-titles/folio-a-02.png` R1 C1 | `crates/engine/src/draw/decor/borders.rs`: `ferry_ticket`, `ferry_ticket_title` | original AI-assisted concept rebuilt in Rust |
| Sea Glass Rail | `borders-and-titles/folio-a-02.png` R1 C2 | `crates/engine/src/draw/decor/borders.rs`: `sea_glass_rail`, `sea_glass_rail_title` | original AI-assisted concept rebuilt in Rust |
| Tidal Index | `borders-and-titles/folio-a-02.png` R1 C3 | `crates/engine/src/draw/decor/borders.rs`: `tidal_index`, `tidal_index_title` | original AI-assisted concept rebuilt in Rust |
| Dockside Seal | `borders-and-titles/folio-a-02.png` R1 C4 | `crates/engine/src/draw/decor/borders.rs`: `dockside_seal`, `dockside_seal_title` | original AI-assisted concept rebuilt in Rust |
| Bamboo Bend | `borders-and-titles/folio-a-02.png` R2 C1 | `crates/engine/src/draw/decor/borders.rs`: `bamboo_bend`, `bamboo_bend_title` | original AI-assisted concept rebuilt in Rust |
| Cliff Register | `borders-and-titles/folio-a-02.png` R2 C2 | `crates/engine/src/draw/decor/borders.rs`: `cliff_register`, `cliff_register_title` | original AI-assisted concept rebuilt in Rust |
| Ink Moor | `borders-and-titles/folio-a-02.png` R2 C3 | `crates/engine/src/draw/decor/borders.rs`: `ink_moor`, `ink_moor_title` | original AI-assisted concept rebuilt in Rust |
| Loam Saddle | `borders-and-titles/folio-a-02.png` R2 C4 | `crates/engine/src/draw/decor/borders.rs`: `loam_saddle`, `loam_saddle_title` | original AI-assisted concept rebuilt in Rust |
| Needle Bay | `borders-and-titles/folio-a-02.png` R3 C1 | `crates/engine/src/draw/decor/borders.rs`: `needle_bay`, `needle_bay_title` | original AI-assisted concept rebuilt in Rust |
| Harbor Sill | `borders-and-titles/folio-a-02.png` R3 C2 | `crates/engine/src/draw/decor/borders.rs`: `harbor_sill`, `harbor_sill_title` | original AI-assisted concept rebuilt in Rust |
| Salt Cartouche | `borders-and-titles/folio-a-02.png` R3 C3 | `crates/engine/src/draw/decor/borders.rs`: `salt_cartouche`, `salt_cartouche_title` | original AI-assisted concept rebuilt in Rust |
| Paper Anchorage | `borders-and-titles/folio-a-02.png` R3 C4 | `crates/engine/src/draw/decor/borders.rs`: `paper_anchorage`, `paper_anchorage_title` | original AI-assisted concept rebuilt in Rust |

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-11-28 | major | The record of the 24 backgrounds and 24 borders |
