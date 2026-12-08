---
id: paste-as-hyperlink
title: Paste a link with Paste as Hyperlink
summary: Make a text shape that links to the web, mail or file address you copied, or to the saved drawing you copied shapes from.
keywords: paste as hyperlink, hyperlink, link, address, URL, web, mail, mailto, file, drawing, source, clipboard, paste
site: no
---
Paste as Hyperlink makes a new text shape with one hyperlink, from what you copied. It is in the Paste menu: [Paste as Hyperlink](ctl:PasteAsHyperlink).

## Link to an address {#address}

1. Copy a web address (`http` or `https`), an FTP address, a mail address (`mailto:`) or a file address (`file:`) in any program.
2. In DiaCraft, choose **Paste as Hyperlink** in the Paste menu.

The new shape shows the address, and its hyperlink goes to it. Spaces before and after the address are left out. The clipboard must hold one address and nothing else: two words, or a line of text, make no link.

## Link to the drawing you copied from {#drawing}

1. In a drawing you have saved, select shapes and copy them.
2. In another drawing, choose **Paste as Hyperlink** in the Paste menu.

The new shape shows the name of the drawing's file, and its hyperlink is the file's full path. The shapes you copied are not pasted: use [Paste](ctl:PasteMenu) for that.

Shapes copied from a drawing you have never saved name no file, so they give no link: DiaCraft says so and pastes nothing. Save the drawing first, then copy the shapes again.

The path of the drawing goes only into DiaCraft's own form of the copy. The text, the pictures and the form a web page can read never hold it.

## Where it goes {#place}

The new shape goes to the middle of the page, a step further for each link to the same address, and it is selected. A shape you had selected is left as it was. Each paste is one step of Undo.

## When it is not available {#limits}

- While the Paste menu is open, **Paste as Hyperlink** is unavailable when the clipboard holds neither text nor DiaCraft shapes.
- Text that is not one address, and shapes that name no file, are found only when you choose the command: DiaCraft then says why and pastes nothing.
- It works in the desktop app. It is not available in the web app, and a program's call over the control channel does not read the system clipboard. A program can make the same link with the `edit.paste_hyperlink` command.

See [Copy and paste shapes](topic:copy-and-paste) for what Paste takes, and [Paste Special](topic:paste-special) to choose one form of what the clipboard holds.
