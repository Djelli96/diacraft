---
id: theme-colour-sets
title: Choose a theme colour set
summary: Give a page one of 24 colour sets, keep the theme's formats and fonts, preview a set under the pointer, and undo.
keywords: theme, colour, color, palette, set, scheme, accent, background, design, variant, colors
site: no
---
A theme has two parts that you can choose apart. A **theme** gives a page its formats and fonts, and its own colours. A **colour set** gives the page colours only: six accents, a light and a dark background, and the text colour that goes on each.

## Choose a theme first

The [Variants](ctl:ThemeVariantsGallery) gallery, and the colour sets under its Colors menu, work only on a page that has a theme. On a page with no theme the gallery is greyed: apply a theme from the [Themes](ctl:ThemesGallery) gallery first.

A set then changes the page's colours and keeps the theme's line weights, shadows, corners and fonts.

## Give a page a colour set

1. Open the **Design** tab.
2. Open the arrow at the end of the [Variants](ctl:ThemeVariantsGallery) gallery.
3. Choose [Colors](ctl:ThemeColorsGallery).
4. Under **Color Sets**, choose a set. Each row shows the set's name, a small landscape in its colours, its six accents, and its two text and background pairs.

The page takes the set in one step, and [Undo](cmd:edit.undo) takes it back. The set of the page is marked in the list.

A set begins on the page's first colour variant. The [Variants](ctl:ThemeVariantsGallery) gallery and the colour variants at the top of its Colors menu still pick among the set's four variants, as they do for a built-in theme.

## See a set before you choose it

Move the pointer over a row. The page shows what a press would make, and goes back when the pointer leaves. A preview changes nothing: no undo step and no unsaved mark. A page with very many shapes has no preview, and a note says why.

## What stays as you set it

A colour that you chose from the standard colours, or as a fixed colour, stays. A colour picked from the theme's colours follows the set. On a themed page, a shape that does not follow the theme keeps its look. A shape on a locked layer is not changed. When the locks leave a change nothing to do, DiaCraft refuses it and the status bar says why. A shape that holds a colour scheme of its own takes the page's, unless its theme colour lock is on.

## Go back to the theme's colours

Choose the theme again in the [Themes](ctl:ThemesGallery) gallery. That also sets the theme's first style variant.

## What is not available yet

- Choosing a colour set for every page at once from the window is not available yet. The [Theme Color Set](cmd:theme.color_set) command takes a scope for all pages.
- Making your own colour set is not available yet.
- The dark background and its text colour are held in the drawing. Switching a page to the dark pair is not available yet.

A saved drawing keeps the set: its colours and the page's choice, in a DiaCraft, VSDX or OpenDocument drawing.
