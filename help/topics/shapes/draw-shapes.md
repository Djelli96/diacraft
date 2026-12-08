---
id: draw-shapes
title: Draw shapes with the drawing tools
summary: Draw rectangles, ellipses, lines, arcs, freeform curves and pencil strokes, and use the Drawing Tools button that keeps the tool you picked last.
keywords: draw, drawing tools, rectangle, ellipse, circle, square, line, arc, freeform, curve, pencil, path, close, segment, split button, last tool
unlisted: yes
site: no
---
The drawing tools draw shapes of your own on the page: a rectangle, an ellipse, a line, an arc, a smooth freeform curve or a pencil stroke made of lines and arcs. Each one you draw is one step that Undo takes back, and the new shape is selected.

## Choose a drawing tool {#tools}

The six tools are on the Home tab, in the Tools group, under [Drawing Tools](ctl:DrawingToolsMenu). With the Developer tab on, the same button is in its Shape Design group.

- [Rectangle](ctl:RectangleTool) ([Cmd+8](key:Cmd+8))
- [Ellipse](ctl:EllipseTool) ([Cmd+9](key:Cmd+9))
- [Line](ctl:LineTool) ([Cmd+6](key:Cmd+6))
- [Freeform](ctl:FreeformTool) ([Cmd+5](key:Cmd+5))
- [Arc](ctl:ArcTool) ([Cmd+7](key:Cmd+7))
- [Pencil](ctl:PencilTool) ([Cmd+4](key:Cmd+4))

A tool stays on after you draw, so you can draw several shapes in a row. Choose the [Pointer Tool](ctl:PointerTool) ([Cmd+1](key:Cmd+1)) or press [Esc](key:Escape) to go back to selecting shapes.

## The Drawing Tools button keeps your last tool {#button}

Drawing Tools is a split button with two parts:

1. The main part, with the icon and the name of a tool, turns that tool on with one click.
2. The arrow beside it opens the menu of the six tools.

The main part shows the drawing tool you chose last, however you chose it: from the menu, by its key or with the main part itself. In a new window it is Rectangle. Choose Ellipse from the menu once, and from then on one click on the main part turns the Ellipse tool on again.

The tool the button keeps belongs to the window, not to the drawing. Choosing a tool changes nothing in the drawing and adds no step to Undo, and a new drawing opened in the same window keeps it. The Home tab's button and the Developer tab's button keep the same tool: a tool chosen from one shows on the other.

## Draw a shape {#draw}

1. Choose a tool.
2. Press on the page where the shape begins, drag, and let go where it ends.

The Rectangle, Ellipse, Line and Arc tools draw between the place you pressed and the place you let go. Hold Shift for a square, a circle, or a line or arc at a step of 45 degrees. The Freeform tool turns the whole stroke into one smooth curve, and the Pencil turns it into lines and arcs. While you drag, the outline shows what will be drawn. Press Esc during the drag to drop it; a click that does not move draws nothing.

## Go on from a path and close it {#path}

With Line, Arc, Freeform or Pencil on and one open path selected, press on its end point to draw the next segment as part of the same shape. Let go over the path's first point to close it, and the closed shape takes the fill. The two ends of the path are marked while one of these tools is on.
