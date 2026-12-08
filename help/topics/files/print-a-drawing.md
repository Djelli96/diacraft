---
id: print-a-drawing
title: Print a drawing
summary: Print every page, the page on view, the part of it in view, the shapes selected or a range of pages, to a printer or as a PDF.
keywords: print, printer, pdf, pages, page range, current view, selection, custom print, copies, collated, uncollated, preview, paper
site: no
---
The Print view shows what a print puts on paper before anything is sent. Open it from the File view with Print, or press [Ctrl+P](key:Cmd+P). The settings are at the left and a preview of one sheet of paper is at the right.

## Choose what to print {#what}

The list under Settings chooses what the print holds:

| Choice | Prints |
|---|---|
| Print All Pages | Every page in the order of the page tabs, but not a background page on its own or a hidden page. This is the choice when the view opens. |
| Print Current Page | The page on view. |
| Current View | The part of the page on view that the window shows. Zoom in on the drawing first to print a part of a page. |
| Print Selection | The shapes selected, at their places on the page, with nothing else and no background page. It is greyed when nothing is selected. A shape inside a group prints with its group. |
| Custom Print | The pages from the number in Pages to the number in to, counted along the page tabs from 1. |

Pages and to are both 1 when the view opens. Changing either one chooses Custom Print. Raising Pages past to raises to with it, and neither goes past the number of pages the drawing has.

The preview follows the choice at once. Use the arrows under it, or [Page Down](key:PageDown) and [Page Up](key:PageUp), to see each sheet.

## Choose the printer and the copies {#printer}

1. Choose a printer in the Printer list, or Save as PDF to write what a printer would be given to a file.
2. Set Copies with its buttons.
3. With several copies, choose Collated to get each copy whole, one after the other (1,2,3 1,2,3), or Uncollated to get the copies of each sheet together (1,1,1 2,2,2).
4. Choose the two-sided setting and Color or Black and white.
5. Choose Print, or Save as PDF.

## What is not available yet {#not-yet}

These are shown but greyed, and their tips say why:

- **Edit Header & Footer**: DiaCraft does not print headers or footers yet.
- **Add Printer...** in the Printer list: DiaCraft does not add printers. Add one in the system's settings, then choose Refresh.
- **Print to File** in the Printer list: not available yet. Save as PDF writes what a printer would be given.

## Paper and margins {#paper}

The paper and the way it is held belong to each page. The Print view shows them under Paper, and Page Setup... changes them. The margins and the print zoom belong to the page too, but Page Setup cannot change them yet: it shows them as the page holds them.

## Print from a program {#programs}

The command [file.print](cmd:file.print) writes the PDF a printer would be given, and [file.print_preview](cmd:file.print_preview) says what a print puts on paper. Both take `scope`: `all`, `current`, `view`, `selection` or `custom`, with the page, the part in view, the shapes or the first and last page that the scope needs. They never open the Print view. In the window, [print.set](cmd:print.set) makes the same choices as the controls.
