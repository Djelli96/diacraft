# Org chart style families: implementation record (0.2.6)

This page records the 12 organization chart style families that DiaCraft puts on its own position shapes as editable cells. Each row names the board, the place on it that the
family was drawn from, the code that draws it, its licence and its use. The board is DiaCraft's own design handoff: **original AI-assisted concepts, rebuilt in Rust** from the written
construction recipes (the geometry, the strokes and the inks). No picture of a board is in the program, nothing is traced from another product, and the reference app was never taken
apart or observed for these designs.

* **Licence** of every row: MIT OR Apache-2.0, to the extent rights apply (the program's licence).
* **Use** of every row: a style of the Org Chart tab's Change Style gallery, and of the command `orgchart.change_style`.
* **Board file**: `docs/design/decorative-sets/0.2.6/org-chart-families/families.png`. Positions are rows and columns of the board's twelve cells, counted from 1. The recipes are in [MANIFEST.md](MANIFEST.md), "Org chart style families".
* **Drawing rules**: [editing-commands.md](../../../editing-commands.md), "Org chart style families". A card is measured on the recipe's nominal card of 84 by 34 units (the tall card of
  Reed Post on 34 by 42.5); one unit of a card is the smaller of its width over the nominal width and its height over the nominal height.

## The designs

| Design | Board and place | Source | Origin |
|---|---|---|---|
| Tide Ledger | `org-chart-families/families.png` R1 C1 | `crates/engine/src/stencil/orgchart/families.rs`: `TIDE_LEDGER` | original AI-assisted concept rebuilt in Rust |
| Shell Locket | `org-chart-families/families.png` R1 C2 | `crates/engine/src/stencil/orgchart/families.rs`: `SHELL_LOCKET` | original AI-assisted concept rebuilt in Rust |
| Reed Post | `org-chart-families/families.png` R1 C3 | `crates/engine/src/stencil/orgchart/families.rs`: `REED_POST` | original AI-assisted concept rebuilt in Rust |
| Folio Stack | `org-chart-families/families.png` R1 C4 | `crates/engine/src/stencil/orgchart/families.rs`: `FOLIO_STACK` | original AI-assisted concept rebuilt in Rust |
| Harbor Caps | `org-chart-families/families.png` R2 C1 | `crates/engine/src/stencil/orgchart/families.rs`: `HARBOR_CAPS` | original AI-assisted concept rebuilt in Rust |
| Pebble Ledge | `org-chart-families/families.png` R2 C2 | `crates/engine/src/stencil/orgchart/families.rs`: `PEBBLE_LEDGE` | original AI-assisted concept rebuilt in Rust |
| Kelp Clip | `org-chart-families/families.png` R2 C3 | `crates/engine/src/stencil/orgchart/families.rs`: `KELP_CLIP` | original AI-assisted concept rebuilt in Rust |
| Ink Lantern | `org-chart-families/families.png` R2 C4 | `crates/engine/src/stencil/orgchart/families.rs`: `INK_LANTERN` | original AI-assisted concept rebuilt in Rust |
| Estuary Pair | `org-chart-families/families.png` R3 C1 | `crates/engine/src/stencil/orgchart/families.rs`: `ESTUARY_PAIR` | original AI-assisted concept rebuilt in Rust |
| Weathered Sail | `org-chart-families/families.png` R3 C2 | `crates/engine/src/stencil/orgchart/families.rs`: `WEATHERED_SAIL` | original AI-assisted concept rebuilt in Rust |
| Quay Badge | `org-chart-families/families.png` R3 C3 | `crates/engine/src/stencil/orgchart/families.rs`: `QUAY_BADGE` | original AI-assisted concept rebuilt in Rust |
| Salt Pillar | `org-chart-families/families.png` R3 C4 | `crates/engine/src/stencil/orgchart/families.rs`: `SALT_PILLAR` | original AI-assisted concept rebuilt in Rust |

The code that writes the cells of each design onto a position is `crates/engine/src/draw/relayout/org_style.rs`.

## Where the written recipe and the picture differ, and what the code chose

The written recipe is the target. Each choice below is ours, and no reference specification of the reference app's org chart styles exists yet: whether it matches them is unknown.

| Design | Recipe or ruling | What the code does |
|---|---|---|
| Reed Post | A tall card (ruling of the task; the board draws wide cards) | A card as wide as it is high or wider becomes four wide to five high: its height times 1.25, its width the old height, its pin kept. |
| Estuary Pair | A cream photo disk in a teal quarter; the board adds a thin dark edge round the card, which the written recipe does not state | A shape holds one line colour, and the disk is a ring of that line as wide as its radius, in paper; the card has no edge of its own. |
| Reed Post | No outline stated; the board shows a thin teal one | A teal outline of 1 unit. |
| Pebble Ledge, Salt Pillar | No outline stated; the boards show thin dark ones | An ink outline of 1 unit. |
| Kelp Clip | "Thin teal outline" | 1 unit. |
| Weathered Sail | "Pale trapezoid" | Paper, the upper corners 10 units in; the side connection points move to the middle of the slanted sides. |
| Ink Lantern | "A single teal side tick" | A stroke of 3 units at 7.5 units from the left, 8 units in from the top and the bottom. |
| All | 11 px live name and role text | The name and the title are at most 8.25 pt on paper (11 px at 96 to the inch) on every card, fitted down to 5 pt where a card's text does not stand whole in its block; a size of a person's own stays, and the default gives the sizes back. The horizontal strokes of the board stand for the two lines of text. |
| Reed Post | 3 px teal spine and left aligned text on a tall card | The words run from 4 units from the left (1 clear of the spine) to 1 unit from the right: the whole inside of the narrow card. |
| All | A 1.5 px orthogonal ink bus | The chart's connectors take an ink line of 1.5 units of the Position card (about 2.3 pt), square corners and no arrowheads. |

## Revision history

| Date | Kind | What changed |
|---|---|---|
| 2026-11-28 | minor | The text size is capped at 8.25 pt and fitted per card (it was 11 units of the card, which overflowed larger cards); Reed Post's words take the whole inside of the card. |
| 2026-11-28 | minor | The families write the recipes' 11 unit name and role text (it said the position's text sizes were kept), with the sizes a person set left alone. |
| 2026-11-28 | major | Recorded the 12 org chart style families, their board places, code symbols and choices. |
