# Quayside Folio template frame: the implementation and its attribution

The picture of a template on File, New, in the gallery and on the detail page, is the **Quayside Folio** frame: a 400 by 300 sheet with a diagram in its middle window. DiaCraft draws it as vector shapes in
code and scales it to the size of the picture. No picture file is read, embedded or traced, and the program and its tests need nothing outside the repository.

The frame and its six diagram subjects are an original AI-assisted concept made for DiaCraft with a built-in image generator on 2026-11-28 (the tool named no model version), with a written construction recipe.
The labelled reference board, [Quayside Folio reference board](template-frames/quayside-folio.png) in this folder (its prompt is in the design manifest beside it), shows the six subjects. The code below is DiaCraft's own rebuild of that concept from
the recipe's coordinates and the board's proportions.

## Designs

All paths are in `crates/ui-egui/src`. Positions are rows and columns of the reference board. The licence of every design is **MIT OR Apache-2.0**, to the extent rights apply, as for the rest of DiaCraft.

| Design | Board cell | Source path and symbol | Concept | Use |
|---|---|---|---|---|
| Quayside Folio frame (paper, ink edge, teal rule, ink baseline, upper-left box, link and diamond, upper-right corner) | all six cells | `template_art.rs`, `furniture`; the inks in `theme.rs`, `theme::folio` | Original AI-assisted, rebuilt in code | Every template's picture on File, New |
| Flowchart: a step, a decision and the two steps it leads to | R1 C1 | `template_art.rs`, `flowchart` | Original AI-assisted, rebuilt in code | Templates filed under Flowchart that have no other subject (Basic Flowchart, BPMN Diagram) |
| Swimlanes: three lanes with a header column and five joined steps | R1 C2 | `template_art.rs`, `swimlanes` | Original AI-assisted, rebuilt in code | Cross-Functional Flowchart |
| Network: a hub with five devices on straight spokes | R1 C3 | `template_art.rs`, `network` | Original AI-assisted, rebuilt in code | Basic Network Diagram, Cloud Architecture Diagram |
| Org chart: seven cards in three levels on a square-cornered bus | R2 C1 | `template_art.rs`, `org_chart` | Original AI-assisted, rebuilt in code | Organization Chart |
| Floor plan: four rooms with double-lined walls and four door swings | R2 C2 | `template_art.rs`, `floor_plan` (with `Door`, `WALLS` and `MORE_WALLS`) | Original AI-assisted, rebuilt in code | Floor Plan and related plans |
| Timeline: an axis with five milestones and alternating blank labels | R2 C3 | `template_art.rs`, `timeline` | Original AI-assisted, rebuilt in code | Timeline and Gantt Chart |

`template_art::subject_for` says which template shows which subject, by the template's id, with Flowchart as the category's own picture. A template with none of the six subjects (Basic Diagram, the UML, C4,
database and data flow ones) shows the plain picture of its category, two boxes joined to a third, inside the same frame, in the first accents of its theme where it has one and in the frame's mist and teal otherwise.

## How the drawing differs from the board

- Coordinates come from the recipe and from the board's proportions, evened where the board is nearly symmetric. Each diagram fits in the middle of its window, within 94% of its width and 82% of its height.
- Outlines and connectors are 1.5 units wide on the sheet, as the recipe gives for the network and the org chart, and the lane separators are 1.
- The recipe's ink list names an ochre for three subjects. The board shows no ochre shape, so none is drawn.
- Line widths scale with the picture, except that no line is thinner than one pixel of the screen, so that the ink stays ink on a gallery tile (128 by 96 points). Corner rounding is rounded to whole points.
- The frame is the same for every template, whatever its page's shape or theme. The detail page states the page's size in words.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-11-28 | minor | Connects the floor-plan and timeline subjects to their registered drawings. |
| 2026-11-28 | minor | The frame and its six subjects are drawn by the window, with this attribution |
