3. Read the card over the drawing. It counts what was approximated or left out.


| In the graph | In the drawing |
|---|---|
| Node shapes | Boxes, ellipses, circles and diamonds. Any other shape opens as the nearest of these, and the card counts it. |
| Groups | [Containers](topic:containers) with the group's label as the heading and its nodes as members. A closed group opens with its members shown. |
| Data | [Shape Data](topic:shape-data) fields on the node's or the edge's shape, as text, numbers or yes and no. |


| In the model | In the drawing |
|---|---|
| Tasks, sub-processes and call activities | The shapes of the BPMN stencil, with their type, loop and other markers in Shape Data. |
| Pools and lanes | Pools whose lanes hold their shapes. A pool with no process of its own is as long as the longest pool of the page. |
| Data objects, data stores, messages, groups and notes | Their BPMN shapes, with the text. |
| Sequence flows, message flows and associations | The BPMN connectors, with their names, conditions and the mark of a default flow. |

The id, the documentation and other details of an element are in the Shape Data of its shape.


| In the text | In the drawing |
|---|---|
| Nodes | Flowchart shapes: boxes, decisions, circles, cylinders, documents and more, large enough for their labels. |
| Labels | Text you can edit. `<br>` and `\n` start a new line, and codes such as `#35;` become characters. |
| Links | Connectors with their arrowheads and labels, dotted, thick or invisible. |
| Classes and styles | Colours, line widths, dashes, and bold, italic and large text. |

- A subgraph opens without its frame. Its nodes are there, and a link to the subgraph itself is not drawn.
- A shape DiaCraft does not have opens as a box or as the nearest shape.
- A cross at the end of a link opens as a slanted stroke.
- `\n` always starts a new line, so a label with a path such as `C:\new` breaks there.
- HTML tags and the names of icons stay in the label as text.
