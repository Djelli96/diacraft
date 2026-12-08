---
id: data-graphics
title: Show a shape's data as a graphic
summary: Put one of 16 data graphic styles under a shape. Five follow a Shape Data field and change as you change it; eleven show sample values.
keywords: data graphic, data bar, gauge, thermometer, progress ring, dial, tag, shape data, indicator, status, chart
site: no
---
A data graphic is a small drawing under a shape. DiaCraft has 16 of its own styles. Each is made of ordinary shapes, so you can recolour or reshape any part of it.

## Put a graphic on a shape

1. Select one shape, or several.
2. Choose Data, then [Data Graphics](ctl:DataGraphicCalloutsGallery).
3. For a style that follows data, choose the field under **Field the linked styles follow**. The list shows the Shape Data of the first shape selected.
4. Choose a style.

The graphic appears under each selected shape. One undo step takes it back. A shape has one graphic: a new style takes the place of the old one. The shape and its data stay as they were.

## Styles that follow data {#linked}

Five styles read a field of the shape. They change when you change the value in the [Shape Data Window](ctl:ShapeDataWindowShowHide).

| Style | Shows |
|---|---|
| Estuary Gauge | a bar filled to the value, with a fixed notch at 80% of the bar |
| Ink Reservoir | a thermometer filled to the value |
| Tidal Orbit | a ring filled clockwise to the value |
| Harbor Dial | a needle that turns from the left to the right |
| Sail Tag | the text of the field on a tag |

The first four need a number field or a currency field. Their minimum is empty and their maximum is full. The minimum is 0 and the maximum 100, or 0% and 100% for a percentage. A number field with no value counts as 0. To change the ends, use [Data Graphics](cmd:data_graphic.apply) from a program with a minimum and a maximum, or edit `User.DataMin` and `User.DataMax` of the graphic in the ShapeSheet.

## Styles that show sample values {#samples}

Reef Beads, Lantern States, Salt Horizon, Shingle Stack, Quill Tally, Sedge Flags, Pearl Steps, Kelp Spark, Cove Signal, Mica Meter and Current Split show fixed sample values. They read no field. Edit their shapes to change what they show.

## Move, copy and delete

A graphic follows its shape when you move or resize the shape, and it is copied and deleted with it. A graphic that you move on its own stays where you put it.

A drawing saved as a DiaCraft drawing or as a VSDX file keeps all of this. After you open an OpenDocument drawing again, the linked styles still follow their field, but a graphic no longer follows its shape when you move it. The save tells you which formulas it did not keep.

## Take a graphic off {#remove}

Select the shape, open Data Graphics and choose **No Data Graphic**. The shape and its data stay.

## What is not available yet

Importing and linking data, a legend, new graphics of your own, several fields on one graphic and the settings dialog are not available yet. A program can list the styles with [Data Graphic Styles](cmd:data_graphic.designs).
