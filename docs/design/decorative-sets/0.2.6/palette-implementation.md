# Theme colour sets (0.2.6): implementation and attribution

The 24 theme colour sets of the release's two approved palette boards, rebuilt in Rust. Each row below is one design: its name, where it stands on the boards, the symbols that implement it, its origin, its licence and its use. The reference boards themselves are documentation references of the decorative-sets folder (`theme-colours/palettes-01.png` and `palettes-02.png`) and no product build or test reads them.

**Origin.** Every concept is DiaCraft's own: original AI-assisted artwork made for this project with the built-in image generator on 2026-11-28 (the tool gave no model version), the names, hex values and one-line motifs written by the release's art handoff. Nothing of another application's theme, colour set, picture or palette was looked up or copied. The colours are the ten printed values of each strip, typed into Rust as numbers; the landscape of each strip is **rebuilt** as flat polygons and ellipses written by hand from our own board, in the set's own inks. No picture of a board is embedded or loaded.

**Licence.** MIT OR Apache-2.0, to the extent rights apply, as the rest of the repository.

**Use.** Each set is listed by `theme.list` (`color_sets`), given to pages by `theme.color_set`, shown on the page by `theme.preview`, and drawn in the Design tab's Variants gallery, **Colors** menu: its name, its landscape, its six accents and its two text and background pairs.

## The designs

| Title | Board | Position | Colours (engine symbol) | Landscape (window symbol) | Motif |
|---|---|---|---|---|---|
| Brine Ledger | `palettes-01` | R1 C1 | `RECIPES` row `brine_ledger`, `crates/engine/src/theme/color_sets.rs` | `BRINE_LEDGER`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A tidal pool and three ripples. |
| Fennel Bank | `palettes-01` | R1 C2 | `RECIPES` row `fennel_bank`, `crates/engine/src/theme/color_sets.rs` | `FENNEL_BANK`, `crates/ui-egui/src/ribbon/color_set_art.rs` | Reeds rising from two flat marsh islands. |
| Copper Flake | `palettes-01` | R1 C3 | `RECIPES` row `copper_flake`, `crates/engine/src/theme/color_sets.rs` | `COPPER_FLAKE`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A triangular ridge with a low circular sun. |
| Rain Quire | `palettes-01` | R1 C4 | `RECIPES` row `rain_quire`, `crates/engine/src/theme/color_sets.rs` | `RAIN_QUIRE`, `crates/ui-egui/src/ribbon/color_set_art.rs` | Three rain bands over stepped hills. |
| Dune Lichen | `palettes-01` | R2 C1 | `RECIPES` row `dune_lichen`, `crates/engine/src/theme/color_sets.rs` | `DUNE_LICHEN`, `crates/ui-egui/src/ribbon/color_set_art.rs` | Overlapping dunes and one disk. |
| Cove Amethyst | `palettes-01` | R2 C2 | `RECIPES` row `cove_amethyst`, `crates/engine/src/theme/color_sets.rs` | `COVE_AMETHYST`, `crates/ui-egui/src/ribbon/color_set_art.rs` | Angular cove and a purple moon. |
| Blue Moraine | `palettes-01` | R2 C3 | `RECIPES` row `blue_moraine`, `crates/engine/src/theme/color_sets.rs` | `BLUE_MORAINE`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A blocklike ice ridge above a lake. |
| Willow Ash | `palettes-01` | R2 C4 | `RECIPES` row `willow_ash`, `crates/engine/src/theme/color_sets.rs` | `WILLOW_ASH`, `crates/ui-egui/src/ribbon/color_set_art.rs` | Three pointed leaf silhouettes. |
| Madder Creek | `palettes-01` | R3 C1 | `RECIPES` row `madder_creek`, `crates/engine/src/theme/color_sets.rs` | `MADDER_CREEK`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A rose-colored river in two flanking banks. |
| Kelp Lantern | `palettes-01` | R3 C2 | `RECIPES` row `kelp_lantern`, `crates/engine/src/theme/color_sets.rs` | `KELP_LANTERN`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A tapered pier with one warm round sun. |
| Shale Page | `palettes-01` | R3 C3 | `RECIPES` row `shale_page`, `crates/engine/src/theme/color_sets.rs` | `SHALE_PAGE`, `crates/ui-egui/src/ribbon/color_set_art.rs` | Three layers of fractured horizontal slate. |
| Saffron Inlet | `palettes-01` | R3 C4 | `RECIPES` row `saffron_inlet`, `crates/engine/src/theme/color_sets.rs` | `SAFFRON_INLET`, `crates/ui-egui/src/ribbon/color_set_art.rs` | One ochre wedge of hillside descending to the sea. |
| Night Reed | `palettes-02` | R1 C1 | `RECIPES` row `night_reed`, `crates/engine/src/theme/color_sets.rs` | `NIGHT_REED`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A low dark marshland with three reed blades. |
| Ice Quill | `palettes-02` | R1 C2 | `RECIPES` row `ice_quill`, `crates/engine/src/theme/color_sets.rs` | `ICE_QUILL`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A triangular shard and two snow shelves. |
| Ember Folio | `palettes-02` | R1 C3 | `RECIPES` row `ember_folio`, `crates/engine/src/theme/color_sets.rs` | `EMBER_FOLIO`, `crates/ui-egui/src/ribbon/color_set_art.rs` | Two ember colored folded parallelograms. |
| Sedge Current | `palettes-02` | R1 C4 | `RECIPES` row `sedge_current`, `crates/engine/src/theme/color_sets.rs` | `SEDGE_CURRENT`, `crates/ui-egui/src/ribbon/color_set_art.rs` | Long horizontal river and an island of reeds. |
| Gull Indigo | `palettes-02` | R2 C1 | `RECIPES` row `gull_indigo`, `crates/engine/src/theme/color_sets.rs` | `GULL_INDIGO`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A shallow indigo ridge and two open chevrons in the sky. |
| Ochre Pier | `palettes-02` | R2 C2 | `RECIPES` row `ochre_pier`, `crates/engine/src/theme/color_sets.rs` | `OCHRE_PIER`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A low pier made of rectangles on three posts. |
| Plum Tidemark | `palettes-02` | R2 C3 | `RECIPES` row `plum_tidemark`, `crates/engine/src/theme/color_sets.rs` | `PLUM_TIDEMARK`, `crates/ui-egui/src/ribbon/color_set_art.rs` | Overlapping plum waves and one circular moon. |
| Stone Orchard | `palettes-02` | R2 C4 | `RECIPES` row `stone_orchard`, `crates/engine/src/theme/color_sets.rs` | `STONE_ORCHARD`, `crates/ui-egui/src/ribbon/color_set_art.rs` | Three geometric tree crowns over a slab. |
| Muslin Harbor | `palettes-02` | R3 C1 | `RECIPES` row `muslin_harbor`, `crates/engine/src/theme/color_sets.rs` | `MUSLIN_HARBOR`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A paper-fold sail above a quiet horizon. |
| Frost Moss | `palettes-02` | R3 C2 | `RECIPES` row `frost_moss`, `crates/engine/src/theme/color_sets.rs` | `FROST_MOSS`, `crates/ui-egui/src/ribbon/color_set_art.rs` | Two flat mist banks with a moss-covered rock. |
| Shell Kiln | `palettes-02` | R3 C3 | `RECIPES` row `shell_kiln`, `crates/engine/src/theme/color_sets.rs` | `SHELL_KILN`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A terracotta arc beside a pale disk. |
| Lantern Sound | `palettes-02` | R3 C4 | `RECIPES` row `lantern_sound`, `crates/engine/src/theme/color_sets.rs` | `LANTERN_SOUND`, `crates/ui-egui/src/ribbon/color_set_art.rs` | A dark horizon, a tall teal post and one ochre sun. |

## The roles

A theme part has twelve colour slots and a strip has ten colours. The ten go to the slots as below; the two slots the boards do not give (the hyperlink and followed hyperlink colours) follow `docs/editing-commands.md`: the two accents of the set with the highest contrast against its light background, the first the link and the second the followed link, ties in accent order. No colour is invented.

| Slot of the theme part | Colour of the strip |
|---|---|
| `accent1` to `accent6` | the six accents, in the strip's order |
| `dk1` (`THEMEVAL("Dark")`, the text of a shape) | text on light |
| `lt1` (`THEMEVAL("Light")`) | light background |
| `dk2` (the seventh variant colour) | dark background |
| `lt2` | text on dark |
| the theme's background (`vt:bkgnd`, `THEMEVAL("BackgroundColor")`) | light background |
| `hlink`, `folHlink` | |

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-11-28 | major | Created with the 24 implementations |
