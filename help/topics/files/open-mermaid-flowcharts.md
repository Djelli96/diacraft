---
id: open-mermaid-flowcharts
title: Open or paste a Mermaid flowchart
summary: Open a Mermaid flowchart file or paste its text as editable shapes and glued connectors, and see what is approximated or left out.
keywords: mermaid, mmd, flowchart, graph, text, open, paste, import, drawing, nodes, links, subgraph, class, style
site: no
---
Mermaid writes a flowchart as text. Such a file (`.mmd` or `.mermaid`) opens as a new drawing, on the desktop and in the browser, and the text pastes as shapes. Each node becomes a shape you can edit, and each link a connector glued to its two shapes.

## Open the file {#open}

1. Choose [Open](cmd:file.open).
2. On the desktop, choose **Mermaid flowcharts** in the list of types. In the browser, choose the file.
3. Read the card over the drawing. It counts what was approximated or left out.

DiaCraft tells a flowchart file by the end of its name. The file stays as it was.

## Paste the text {#paste}

Copy the text of a flowchart from an editor or a web page, and choose [Paste](ctl:PasteMenu). The shapes are one step you can undo.

The text must start with the flowchart's first line: `flowchart` or `graph`, with a direction such as `LR` or with nothing after it. Settings and comments may stand before that line. Any other text pastes as text. To paste the words of a flowchart as text, use [Paste Special](topic:paste-special) and choose the text. A block of a Markdown page is one, when you copy the three backticks round it too.

## Where the shapes go {#layout}

The text holds no places, so DiaCraft lays the drawing out in the direction the text asks for, and fits the page round it. The result is not the same as the picture another program draws. You can lay the drawing out again at any time with [Re-Layout Page](cmd:page.relayout).

## What is kept {#kept}

| In the text | In the drawing |
|---|---|
| Nodes | Flowchart shapes: boxes, decisions, circles, cylinders, documents and more, large enough for their labels. |
| Labels | Text you can edit. `<br>` and `\n` start a new line, and codes such as `#35;` become characters. |
| Links | Connectors with their arrowheads and labels, dotted, thick or invisible. |
| Classes and styles | Colours, line widths, dashes, and bold, italic and large text. |
| The accessible title and description | The [alt text](topic:page-setup-dialog#alt-text) of the page. |

## What is read differently {#left-out}

- A subgraph opens without its frame. Its nodes are there, and a link to the subgraph itself is not drawn.
- A shape DiaCraft does not have opens as a box or as the nearest shape.
- A cross at the end of a link opens as a slanted stroke.
- `\n` always starts a new line, so a label with a path such as `C:\new` breaks there.
- HTML tags and the names of icons stay in the label as text.
- Themes, settings, click actions, icons and pictures are left out. Nothing the text names is opened.

The card counts all of these but the `\n`, and names the first few of each. A paste tells them in its message.

## Save the drawing {#save}

Choose [Save As](cmd:file.save_as) to give the new drawing a file. DiaCraft does not write Mermaid files.

## When a text is refused {#refused}

DiaCraft opens flowcharts only: a sequence diagram, for example, is refused by its name. A flowchart with a mistake is refused too, and the message names the line. The drawing you had open stays, and nothing is pasted.
