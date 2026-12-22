---
id: group-members
title: Add shapes to a group, or take them out
summary: Add a shape to a group or take one out without ungrouping it.
keywords: group, add to group, remove from group, member, take out of a group, ungroup, arrange
site: no
---
The [Group](ctl:ObjectsGroupMenu) menu on Home, Arrange changes which shapes belong to a group. The **Group** menu of a shape's right-click menu has the same rows.

## Add a shape to a group {#add}
Each shape stays where it is. It becomes a part of the group, in front of the other parts, and the box of the group grows to hold it. When more than one group is selected, the first group you selected takes all the others, and they keep their own parts, even when you selected a shape before that group. The row is grey unless a group is selected with at least one other shape beside it.
The shape stays where it is, just in front of the group it left, and the box of the group fits what is left. When the group is itself a part of another group, the shape moves up into that one.

A group with one shape left is still a group. When you take out the last shape of a group, or all its shapes together, the group goes: its shapes stand where it stood, in their order, and one step of Undo brings the group back.

## What does not change {#refused}
- A group locked against changes to its parts takes no shape and gives none up (see [Shapes locked against changes](topic:locked-shapes)).
