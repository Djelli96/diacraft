---
id: group-behavior
title: Set how a group behaves
summary: Developer, Behavior sets what a click on a group picks, where its own drawing stands, whether it takes dropped shapes, and the handles and boxes of a shape.
keywords: behavior, group, group behavior, select, group first, members first, group only, accept dropped shapes, add shape to groups on drop, snap to member shapes, edit text of group, resize, non-printing, handles, alignment box, developer
site: no
---
The **Behavior** dialog sets how a shape, and above all a group, acts when you click it, drag it, drop another shape on it and snap to it. Every box is a cell of the shape, so the ShapeSheet shows the same values.

## Open the dialog {#dialog}

1. Select the group together with the shapes you want in it. Hold **Shift** or **Ctrl** while you click them. To put a group into another group, select the other group first.
2. Choose **Group**, then [Add to Group](ctl:ObjectsAddToGroup).


## Take a shape out of a group {#remove}

1. Click the group, then click the shape inside it, so that only that shape is selected.
2. Choose **Group**, then [Remove from Group](ctl:ObjectsRemoveFromGroup).


DiaCraft refuses these, and the status bar says why:

- A shape on a locked layer is not added or taken out, and a group that holds one does not change.
- A part that a stencil shape came with stays in it. A shape that you added yourself can be taken out again.
- A container that draws itself from parts keeps its parts. To put a shape in a container, see [Containers](topic:containers).
- A connector or a line cannot go into or out of a group that is flipped.

1. Turn on the Developer tab in the Options dialog, if it is not shown.
2. Select one or more shapes.
3. On the Developer tab, in the Shape Design group, choose [Behavior](ctl:ShapeBehavior).
4. Change the boxes you want, then choose **OK**.

The boxes are written to the shapes in one step, so one undo takes them all back. **Cancel** or **Esc** closes the dialog and changes nothing. A box that you did not change leaves each shape as it is.

When you select several shapes, a box shows a dash if the shapes differ. A press ticks it for all of them. A box that fits none of the shapes you selected is grey, and its tip says what it is for. A box that fits some of them is written to those shapes only.

The **Double-Click** tab is grey: it is not available yet.

## The boxes {#boxes}

| Group of boxes | Box | What it does |
|---|---|---|
| Interaction style | Line, Box | Shows what the shape is. DiaCraft does not turn one into the other |
| Selection highlighting | Show shape handles, Show control handles, Show alignment box | Which handles and which line a selected shape shows |
| Resize behavior | Use group's setting, Reposition only, Scale with group | How a shape follows the resizing of the group it is in |
| Connector splitting | Connector can be split by shapes, Shape can split connectors | Whether a shape dropped on a connector cuts it in two |
| Miscellaneous | Non-printing shape | Leaves the shape out of a printout |
| Miscellaneous | Add shape to groups on drop | The shape joins a group that takes drops when you let it go over the group |
| Group behavior | Selection | What a click on a group picks: the group only, the group first and then a member, or the members first |
| Group behavior | Group data | Where the group's own drawing stands: in front of its members, behind them or hidden |
| Group behavior | Edit text of group | Typing on the group goes to its own text and not to a member |
| Group behavior | Snap to member shapes | The members are targets for snap and glue, so a connector can join a member's connection point |
| Group behavior | Accept dropped shapes | The group takes the shapes you let go over it |

## Drop a shape into a group {#drop}

A shape joins a group when you let it go with the pointer inside the group's box, the group has **Accept dropped shapes** ticked, and the shape has **Add shape to groups on drop** ticked. This holds for a shape you drag on the page and for a master you drag from a stencil. The group is marked while the pointer is over it.

The shape joins as [Add to Group](ctl:ObjectsAddToGroup) adds it: it stays where you let it go, and the group's box grows to hold it. The move and the joining are one undo step. Pasting, duplicating, the arrow keys, typed positions and the commands of a program place a shape and never join it.

A member that you drag out of its group stays a member, and the group's box grows to hold it. Use [Remove from Group](ctl:ObjectsRemoveFromGroup) to take it out.

A connector, a line and a guide never join a group.

## Members that a drag does not move {#hold}

The ShapeSheet cell `DontMoveChildren` of a group keeps its members where they are: a drag that starts on a selected member moves nothing, and the status bar says why. The arrow keys, **Size & Position**, Align and every command still move the member. Drag the group to move it with its members. The dialog has no box for this cell.
