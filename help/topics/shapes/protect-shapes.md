---
id: protect-shapes
title: Protect shapes from changes
summary: Developer, Protection sets a shape's locks: against sizing, moving, turning, text edits, formatting, selection, deletion and theme changes.
keywords: protection, protect, lock, locks, locked, lock shape, prevent changes, width, height, aspect ratio, position, rotation, deletion, selection, format, theme, developer
site: no
---
A shape can be locked against changes you make by accident: against sizing, moving or turning it, against editing its text or its format, against selecting or deleting it, and against a theme's colours, effects and fonts. The **Protection** dialog sets these locks.

## Set the locks {#dialog}

1. Turn on the Developer tab in the Options dialog, if it is not shown.
2. Select the shapes to protect.
3. On the Developer tab, in the Shape Design group, choose [Protection](ctl:ShapeProtection).
4. Tick the locks you want, and clear the ones you do not want. **All** ticks every box, and **None** clears every box.
5. Choose **OK**.

The locks are set in one step, so one undo takes them all back. **Cancel** or **Esc** closes the dialog and changes nothing.

When you select several shapes, a box shows a dash if some of the shapes have the lock and some do not. Leave the box as it is, and each shape keeps its own lock. Press the box once to lock all of the shapes, and once more to free them all.

## The boxes {#boxes}

| Box | What the lock guards |
|---|---|
| Width, Height, Aspect ratio | The size of the shape, or its proportions when you resize it |
| X position, Y position | Moving the shape left and right, or up and down |
| Rotation | Turning the shape |
| Begin point, End point | The ends of a line or a connector |
| Text, Format | Editing the shape's text, and changing its line, fill and text format |
| From selection | Selecting the shape |
| From deletion | Deleting the shape |
| From group formatting | The format of a group reaching this part of it |
| From replacement | Swapping the shape for another one |
| From theme colors, From theme effects, From theme fonts, From theme connectors, From theme index | A theme changing the shape |

A drawing or a stencil can hold more locks than the dialog shows, such as locks against cropping, editing the points of a shape and editing a group. The dialog leaves them as they are. The ShapeSheet shows all of them, in its Protection section.

> A lock is not a password. It stops changes made by accident in the drawing window. You can still change a locked shape's cells in the ShapeSheet, and you can clear a lock in this dialog.

[Shapes locked against moving](topic:shapes-that-do-not-move) says what the X position and Y position locks stop.
