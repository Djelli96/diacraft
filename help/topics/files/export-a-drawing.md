
## Export {#export}

1. Show the page you want to export.
2. Choose **Export** in the File view, or [Picture](ctl:ExportPicture) in the Export group of the View tab. Both run [Export](cmd:file.export).
3. In the Export dialog, choose a type, give a name, and choose **Save**.

A name typed with no ending is saved as a PNG picture. While the file is made, the window says that it is exporting, and you can go on working. When it is done, the window says *Exported* and the file's name.

## The types {#types}

| Type | What you get |
|---|---|
| PNG image (.png) | A picture of the page on view, at 96 pixels to the inch of paper, on white paper. |
| The Excalidraw types | The page on view as an Excalidraw scene, alone or inside a PNG or SVG picture. See [Save a page as an Excalidraw scene](topic:save-excalidraw-scenes#export). |


## Replace a file {#replace}

When the name you chose is a file that is there already, the Export dialog asks before it replaces it. If DiaCraft adds the ending to a name you typed and a file of that name is there, DiaCraft asks: **Replace** or **Cancel**.

| **Page title** | The title of the page and its first heading. It starts as the drawing's name. |
| **Include shape data** | A closed **Shape data** table under each page that has shape data to show. Ticked at first. |
| **Open in browser after saving** | The desktop only. Ticked at first. |

The card keeps your choices, except the title, until you close DiaCraft.


- A heading with the title and, when there is more than one page, a list of links to the pages.
- Each page as a picture that shrinks to fit the window, with its background pages behind it. The alt text of the page and its shapes stays for screen readers.

- **One slide for each page**, in the order of the page tabs, whichever page is on view. A page with nothing on it has a slide too.
- **The title** is the page's name. A long name is set smaller, so that it fits above the picture.
- **The picture** is the page on white paper, as large as fits under the title and never stretched. Its background pages are drawn behind it, and have no slides of their own.

> Read the properties before you send the file to other people. See [Edit the drawing's properties](topic:reopen-drawings#properties).


```sh
diacraft-cli export plan.diacraft --page 2 --dpi 300 --out plan-page2.png
diacraft-cli export plan.diacraft --text outlines --transparent --out plan.svg
diacraft-cli export plan.diacraft --page 2 --out page2.pptx
```

