---
id: export-a-presentation
title: Export the drawing as a presentation
summary: Write every page of the drawing as a slide of a presentation (.pptx), with the page's name as the title, without changing the drawing.
keywords: export, presentation, pptx, slides, slide, deck, slide show, present, page, title, hidden page, hidden slide, widescreen, 16:9, meeting, share
description: Export a DiaCraft drawing as a widescreen presentation (.pptx): one slide for each page, the page's name as its title and the page as a picture under it.
---
Export as a presentation writes the drawing as a .pptx file that presentation programs open. Each page is a wide slide with the page's name at the top and the whole page under it. The drawing, its file and its unsaved changes stay as they were.

## Export a presentation {#export}

1. Choose **Export** in the File view, or [Picture](ctl:ExportPicture) in the Export group of the View tab. Both run [Export](cmd:file.export).
2. In the Export dialog, choose **Presentation (.pptx)**, give a name, and choose **Save**.

While the file is made, the window says that it is exporting, and you can go on working. When it is done, the window says *Exported* and the file's name.

## What is on the slides {#slides}

- **One slide for each page**, in the order of the page tabs, whichever page is on view. A page with nothing on it has a slide too.
- **The title** is the page's name. A long name is set smaller, so that it fits above the picture.
- **The picture** is the page on white paper, as large as fits under the title and never stretched. Its background pages are drawn behind it, and have no slides of their own.
- **The alt text** of the picture is the page's alt text, or its name when it has none. See [Alt Text](topic:page-setup-dialog#alt-text).
- **A page marked hidden** has a hidden slide: it is in the file, and is skipped when you present. A page is marked by the `UIVisibility` cell of its ShapeSheet. The window names the pages when it is done.

Each slide is a picture. The shapes, links and shape data of the page cannot be used in the presentation program, so keep the drawing to make changes, and export it again.

## What the file says about the drawing {#properties}

The presentation holds the drawing's document properties: its title, subject, author, last editor, manager, company, category, keywords, comments, dates and custom properties. A few kinds of custom property have no place in a presentation, and the window says how many were left out.

> Read the properties before you send the file to other people. See [Edit the drawing's properties](topic:reopen-drawings#properties).

## More ways {#more}

The command line writes the same presentation, every page or one of them:

```sh
diacraft-cli export plan.diacraft --out plan.pptx
diacraft-cli export plan.diacraft --page 2 --out page2.pptx
```

See [Convert drawings from the command line](topic:command-line#export-a-page).

In the browser version the file is downloaded, or written where you choose, as any export is. See [Files in the browser version](topic:files-in-the-browser#export).

DiaCraft writes presentations and does not open them.
