---
id: open-bpmn-models
title: Open a BPMN model
summary: Open a BPMN 2.0 process model as an editable drawing of BPMN shapes, pools and connectors, and see what is approximated or left out.
keywords: bpmn, process, model, open, import, drawing, pool, lane, task, gateway, event, sequence flow, message flow, workflow
site: no
---
A BPMN 2.0 model (`.bpmn`) opens as a new drawing, on the desktop and in the browser. Tasks, events, gateways and data become shapes of the BPMN stencil. Flows become connectors glued to them. The model's file stays as it was.

## Open the file {#open}

1. Choose [Open](cmd:file.open).
2. On the desktop, choose **BPMN process models** in the list of types. In the browser, choose the file.
3. Read the card over the drawing. It counts what was approximated or left out.

DiaCraft tells a BPMN model by the end of its name, `.bpmn`. A model in a file with another name opens once the name ends that way.

## Where the shapes go {#layout}

Most tools save a diagram with the model: the place and size of each shape, and the bends of each flow. DiaCraft keeps them. Each diagram in the file becomes a page with the diagram's name.

A diagram counts in units, and says how many make an inch. When it says nothing, or a number that cannot be right, DiaCraft takes 96. The card names the number it used.

A model with no diagram is laid out when it opens, and the card says so. The page leaves half an inch of white space on every side. Steps run from left to right in the order of the flows. With pools and lanes, each step stands in its own lane. You can lay a page out again with [Re-Layout Page](cmd:page.relayout).

## What is kept {#kept}

| In the model | In the drawing |
|---|---|
| Tasks, sub-processes and call activities | The shapes of the BPMN stencil, with their type, loop and other markers in Shape Data. |
| Events and gateways | The event or gateway with its trigger or type. An event on the edge of an activity stands there, and stays behind when you move the activity. |
| Pools and lanes | Pools whose lanes hold their shapes. A pool with no process of its own is as long as the longest pool of the page. |
| Data objects, data stores, messages, groups and notes | Their BPMN shapes, with the text. |
| Sequence flows, message flows and associations | The BPMN connectors, with their names, conditions and the mark of a default flow. |

The id, the documentation and other details of an element are in the Shape Data of its shape.

## What is left out {#left-out}

When lanes hold other lanes, the innermost ones become the lanes of the pool. The card names the others. A sub-process that the diagram shows closed opens closed, without the steps inside it. Conditions of loops, the settings of other programs and diagrams of a choreography are left out and counted. Files that a model names are never opened.

## Save the drawing {#save}

Choose [Save As](cmd:file.save_as) to give the new drawing a file. DiaCraft does not write BPMN files.

## When a file is refused {#refused}

A file that is not a BPMN 2.0 model, or has a mistake in its XML, is refused in words, and the drawing you had open stays.
