---
id: open-graphml-files
title: Open a GraphML file
summary: Open a GraphML graph, such as one drawn in yEd, as an editable drawing of shapes, containers and glued connectors, and see what is approximated or left out.
keywords: graphml, graph, yed, open, import, drawing, nodes, edges, groups, layout, shape data, keys
site: no
---
A GraphML file (`.graphml`) opens as a new drawing, on the desktop and in the browser. Each node becomes a shape you can edit, and each edge a connector glued to its two shapes. The GraphML file stays as it was.

## Open the file {#open}

1. Choose [Open](cmd:file.open).
2. On the desktop, choose **GraphML graphs** in the list of types. In the browser, choose the file.
3. Read the card over the drawing. It counts what was approximated or left out.

A file with several graphs opens with a page for each.

## Where the shapes go {#layout}

A file that gives every node a place, as yEd writes it, keeps its layout: the place and size of each node and the path of each edge. A file with no layout is laid out when it opens, down the page, and the page is fitted round it with half an inch of white space on every side. When only some of the nodes have a place, the whole graph is laid out again and the card says so.

You can lay the drawing out again at any time with [Re-Layout Page](cmd:page.relayout).

## What is kept {#kept}

| In the file | In the drawing |
|---|---|
| Nodes | Shapes with the outline, colours, line and text the file gives. An outline DiaCraft has no match for opens as a box or a similar shape, and the card counts it. A node with no label shows its name. |
| Edges | Connectors with their path, line, arrowheads and label. A path keeps its bends when you move a shape it joins. A curved path opens with straight lines. A loop that starts and ends at one connection point gets a second point beside it. The second point keeps the arrowhead. |
| Groups | [Containers](topic:containers) with the group's label as the heading and its nodes as members. A closed group opens with its members shown. |
| Data | [Shape Data](topic:shape-data) fields on the node's or the edge's shape, as text, numbers or yes and no. |

Pictures are not drawn, and an address the file names is never opened.

## Save the drawing {#save}

Choose [Save As](cmd:file.save_as) to give the new drawing a file. DiaCraft does not write GraphML files: Save asks for a new file too, and the GraphML file stays as it is. The card says so first.

## When a file is refused {#refused}

A file that is not GraphML, or has a mistake in its XML, is refused, and the drawing you had open stays. The message for a mistake names its line. A compressed file (`.graphmlz`) is refused too: save it as `.graphml` in the program that made it, and open that.
