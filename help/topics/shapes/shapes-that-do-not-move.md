---
id: shapes-that-do-not-move
title: Shapes locked against moving
summary: A shape can be locked against moving left and right, up and down, or both. A drag, the arrow keys, Size & Position and Align leave it on that axis.
keywords: lock, locked, move lock, does not move, will not move, stuck, protection, LockMoveX, LockMoveY, drag, arrow keys, nudge, size and position, align, group member
site: no
---
A shape can be locked against moving left and right, against moving up and down, or both. A drawing or a stencil can set the lock, and so can you, with the **X position** and **Y position** boxes of [Protection](ctl:ShapeProtection) ([Protect shapes from changes](topic:protect-shapes)). In DiaCraft's organization charts, each part of a position is locked, so the parts of a card do not come apart.

## What a lock stops {#stops}

A lock stops the moves that you make. On the locked axis, the shape stays where it is:

- A drag. While you drag, the outline of the shape goes only where the lock lets it go, so it shows where the shape lands. A shape locked both ways does not move, and a shape locked on one axis moves along the other axis only.
- The arrow keys. An arrow along the locked axis does nothing. An arrow along the other axis moves the shape.
- The **X** and **Y** fields of Size & Position. A value for a locked axis is not used.
- **Align**. A shape locked left and right is not aligned left, centred or right. It can be aligned to the top, the middle or the bottom.

When nothing moves, there is no step to undo, and DiaCraft refuses the move. The status bar names the shape and says how it is locked, for example "Sheet.4 is locked against moving left and right, so it moved up or down only". When you move several shapes, the shapes that are free move, and a locked shape that stays where it is does not join a container or a class by lying in it.

## What a lock does not stop {#follows}

- A group moves all its parts. Select the whole group and drag it: a locked part goes with it. In an organization chart, drag the position, not one of its parts.
- A connector that is glued to a shape follows the shape, even when the connector is locked.
- The layout of an organization chart places its positions, even when they are locked.
- A shape in a container follows the container that you move.
- A lock against moving does not stop you selecting, resizing, turning or changing the shape. Other locks do: see [Shapes locked against changes](topic:locked-shapes).
