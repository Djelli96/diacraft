---
id: floor-plans
title: Draw a floor plan, an office layout or a crime scene
summary: Use the Building Plan stencils, drawn to scale: walls, doors, windows, stairs, fixtures, furniture, equipment, cubicles, cabinets and crime-scene shapes.
keywords: floor plan, building plan, office layout, home plan, space plan, wall, door, window, room, stairs, elevator, furniture, cubicle, cabinet, crime scene, evidence, scale, classic, join walls, dimension, auto size
site: no
---
The Building Plan stencils hold the shapes of a plan of a building: rooms and walls, doors and windows, stairs and lifts, lights, switches and outlets, furniture, office equipment, cubicles, kitchen and bathroom fixtures and cabinets, and three stencils for a crime scene. Every shape is drawn to scale, so a door is as wide on your plan as a real door is at your drawing's scale.

## Open the stencils

1. In the Shapes window, choose **More Shapes**.
2. Choose **Maps and Floor Plans**, then **Building Plan**.
3. Choose a stencil. It opens beside the others.

The shapes of the older files are in stencils of their own whose names end in **(Classic)**. Search for the old name with "2013", for example *Building Core 2013*, to find them.

## Shapes and scale

A shape stands for a real object. On a page with a drawing scale near its own (most stencils are drawn at 1:100), a shape keeps its real size: a door is 900 mm wide in the drawing. On a page at a very different scale, such as a blank page at 1:1, it keeps its size on paper instead, so that it stays readable. Text and line weights keep their size on paper.

To give a page a scale, choose Design, then Page Setup, and set the drawing scale.

Stairs, lifts and the L-shaped countertop size themselves from their Shape Data: change the flight run, the cab's width and depth, or the counter's length and depth to resize them.

## Shape Data and menus

Most shapes carry Shape Data that a plan's reports read: the kind of shape (hidden), and for furniture and equipment an asset number, a serial number, a department and the space the shape belongs to. Right-click a shape and choose **Properties** to open its Shape Data.

A shape's right-click menu holds its own items: flip a toilet or a sink, reverse which side a door opens to, show or hide a stair's handrails or a lift's rear door, or choose a column's material. Items that DiaCraft does not do yet are greyed.

When you drop a shape, DiaCraft puts it on the layers of its kind, such as Building Envelope and Door, and makes those layers on the page if they are not there.

## Reports

Door schedule, Window schedule, Space report, Asset report and Move report are not shapes. Drop one on a page to list the doors, windows, spaces or assets of that page in a table (see [Shape reports](topic:shape-reports)).

## Evidence

On a crime-scene plan, drop a **Reference point** and then evidence markers. Drag the marker's handle onto the reference point: a line joins them, and the marker's data hold its distance and angle from the point. When the point moves, the line and the data follow. Choose **Hide Reference Line** to hide the line and keep the data.

## Walls, doors and windows

Drag a wall's ends to where the wall should run. Where a wall's end meets another wall, at a corner or partway along it, the two walls join: their outlines become one, with no line across the joint. The length of the selected wall shows in the status bar and in the Size & Position window.

Drop a door, a window or an opening on a wall. It turns to the wall, takes the wall's thickness and opens the wall across its width. When the wall moves or turns, the door goes with it. Drag the door along the wall to slide it; drag it off the wall to take it out. Right-click the door to reverse which side it opens to.

Switches, outlets and other wall fixtures dropped on a wall turn to it and sit against the side you dropped them on.

To put a wall's thickness on the other side of the line between its ends, right-click it and choose **Flip Wall on Reference Line**.

## Dimensions

Right-click a wall and choose **Add a Dimension**. A dimension line appears beside the wall and shows its length. It follows the wall. To change the wall's length, select the dimension and type the new length, such as *4 m* or *3500 mm*: the wall takes it, and its start stays where it is.

## Spaces

Drop a space inside a room and right-click it, then choose **Auto Size**: the space fills the room its walls close. **Union** joins the space with the spaces it overlaps, **Subtract** takes their area out of it, and **Intersect** keeps only the area they share. The space keeps its Shape Data.

## What is not built yet

Curved walls, curtain walls, window walls and cubicle panels do not join other walls or hold doors. **Convert to Walls**, **Add a Guide** and **Set Display Options** are greyed. A wall's justification is kept as data only: walls are drawn centred on the line between their ends.

A duct's width, depth and length in its Shape Data follow its size: drag its handles and the rows change with it.

Drag a duct so that one of its ends lands on the end of another duct. It turns into line with the other duct, takes its width and stays glued to it: move the first duct and the second follows. Move the second duct away to let go.

