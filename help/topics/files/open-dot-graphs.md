---
id: open-dot-graphs
title: Open a DOT graph
summary: Open a Graphviz DOT file as an editable drawing of shapes and glued connectors, and see what is approximated or left out.
keywords: dot, gv, graph, graphviz, open, import, drawing, nodes, edges, layout, cluster, record
site: no
---
A DOT graph (`.dot` or `.gv`) opens as a new drawing, on the desktop and in the browser. Each node becomes a shape you can edit, and each edge a connector glued to its two shapes. The graph file stays as it was.

## Open the file {#open}

1. Choose [Open](cmd:file.open).
2. On the desktop, choose **DOT graphs** in the list of types. In the browser, choose the file.
3. Read the card over the drawing. It counts what was approximated or left out.

DiaCraft tells a DOT graph by the end of its name, `.dot` or `.gv`.

## Where the shapes go {#layout}

A file that Graphviz has already laid out keeps its layout: the page, the place and size of each node, the path of each edge and the place of its label. A file with no layout is laid out when it opens, in the direction the graph asks for (`rankdir`). The page is fitted round it, with half an inch of white space on every side. The ranks stand at least as far apart as the graph says (`ranksep`), and farther where the label of an edge needs the room. When only some of the nodes have a place, the whole graph is laid out again and the card says so.

You can lay the drawing out again at any time with [Re-Layout Page](cmd:page.relayout).

## What is kept {#kept}

| In the graph | In the drawing |
|---|---|
| Node shapes | Boxes, ellipses, circles and diamonds. Any other shape opens as the nearest of these, and the card counts it. |
| Labels | Text you can edit, with its font, size, colour and alignment. A node with no label shows its name, and `\n` in the name starts a new line there. |
| Colours and styles | Line, fill and text colours with their transparency, dashed, dotted and bold lines, and rounded corners. |
| Edges | Connectors with their arrowheads, line and label. An edge that names a side of a node, such as `a:n`, is glued to that side. Edges between the same two nodes run beside each other. A loop from a side back to it keeps its arrowhead: with no path in the file its end moves to the next free side of the node, and with a path it gets a second connection point beside the first. The card counts the ends it moved. |

Record and HTML-like labels open as plain text, a line for each field or cell. An edge to a field of a record is glued to the whole shape. Clusters are opened without their frames: their nodes are there, and the card names the clusters. Pictures and files a graph names are never opened.

## Save the drawing {#save}

Choose [Save As](cmd:file.save_as) to give the new drawing a file. DiaCraft does not write DOT files: Save asks for a new file too, and the graph file stays as it is. The card says so first.

## When a file is refused {#refused}

A file that is not a DOT graph, or has a mistake in it, is refused, and the drawing you had open stays. The message for a mistake names its line. One graph opens from a file: when there are more, the first opens and the card counts the others.
