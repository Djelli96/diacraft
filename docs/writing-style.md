# How DiaCraft writes

Say the point first, in plain words, then stop. Detail goes to the one page that owns it.

This guide is for the text you add or write again. Leave other text alone: 0.3.0 brings the existing pages to it ([roadmap](../ROADMAP.md)). [`help/README.md`](../help/README.md) holds the format of help topics, and [progress-doc-templates](progress-doc-templates.md) how the scored pages are kept.

## 1. Know the reader

Each page has one kind of reader. The reader sets the limits.

| Kind | Pages | Sentence | Paragraph or list item | Table cell |
|---|---|---|---|---|
| Plain | `README.md`, `ROADMAP.md`, `SECURITY.md`, `CONTRIBUTING.md`, the website, help topics, release notes | aim for 20 words; never over 30 | 60 words, 4 sentences | 25 words |
| Tooltip | `help/tips.tsv` | aim for 20 words | 1 or 2 sentences, 200 characters | none |
| Reference | `docs/cli.md`, `docs/mcp.md`, `docs/scene-json-import.md` | aim for 25; never over 40 | 80 words | 40 words |
| Status | `docs/roadmap.md`, `docs/gaps.md`, `docs/target-app-parity.md`, `docs/file-format-parity.md`, the other `*-parity.md` and `parity-*.md` pages | aim for 25; never over 40 | 80 words | 40 words; evidence cells 80, with links |
| Contributor | `docs/development.md`, `docs/releasing.md`, `docs/website.md`, `docs/branding.md`, `docs/provenance.md`, `docs/code-conventions.md`, `help/README.md`, this page | aim for 25; never over 40 | 100 words | 60 words |
| Low-level | `docs/architecture.md`, `docs/control-protocol.md`, `docs/diacraft-format.md`, the command reference (`docs/editing-commands.md`), crate READMEs after their first paragraph | never over 40 | 150 words | 80 words |

Low-level pages may carry exact detail: field names, limits, byte layouts, code paths. Every other rule here still applies to them.

A crate README opens with one plain paragraph: what the crate does and who uses it.

## 2. Shape the text

- **Point first.** The first sentence of a page, a section and a paragraph says what the reader gets. A condition comes before its instruction: "To delete a page, ...".
- **One idea per paragraph.** A new idea starts a new paragraph.
- **One fact per sentence.** No parenthesis inside a parenthesis. No chains of semicolons. If a sentence needs "and" three times, make a list.
- **Lists and tables over prose.** Three or more parallel items make a list. Options, parameters, limits and file types make a table.
- **Headings say the point.** A task is a verb ("Put shapes on a layer"). A concept is a noun phrase ("Layers"). Use sentence case.
- **Keep the grammar whole.** Short is not broken. Keep articles, verbs and subjects.
- **Exceptions go last, or go to the owner page.** A plain page names the rule and links the edge cases.

## 3. Choose the words

Use the reader's words, and the same word for the same thing every time.

| Write | Not |
|---|---|
| drawing | document, model (in user text) |
| shape, connector, page, stencil, master | object, entity, node |
| open, save, export | read, write, serialize (in user text) |
| the command line (`diacraft-cli`) | the CLI binary |
| DiaCraft | the engine, the registry, the model writer (in user text) |
| VSDX drawing, OpenDocument drawing | package, OPC, ODF parts (in user text) |
| "does not do X" | "does not do X yet" (the roadmap says when; a help topic repeats the control's tip, "not available yet") |

Leave out:

- **Time words in reference text**: now, no longer, since, yet, currently, new. They go stale.
- **Internal ids**: the ids of tasks, decisions and findings, commit hashes, and quotes with a date. A crate path belongs on contributor and low-level pages only.
- **Project tics**: "its own", "the one", "as it is".
- **Filler**: please, simply, just, easily, very, note that, in order to.

**The terms of the reference app are fine.** ShapeSheet, master, stencil, Shape Data, Data Graphics, KeyTips and cell names are the reader's own words. Explain a cell name once in a help topic.

**Naming another product.** [`AGENTS.md`](../AGENTS.md), "Assets", says where the reference product's name may stand: file-type labels, the lists of formats, the trademark notice and the website's pages. Elsewhere name the file type ("VSDX drawings") or say "the reference app". The exact texts are `PRODUCT_USES` in `xtask/src/brands.rs`.

**Other programs in help topics.** A topic may name a program, or speak of "another program", where the reader hands something over: a file opened or saved, the clipboard, or a file that something else changed.

- Name only these programs: Excalidraw, LibreOffice Draw, draw.io and the reference app. `xtask/src/brands.rs` allows them. The names of draw.io and the reference app stand only in the texts of `PRODUCT_USES`, and `cargo xtask brands` refuses them anywhere else.
- Every other program is "another program". A name also stands where it is part of a format's name ("Graphviz DOT file").
- Say what DiaCraft reads, and what it puts in the file or on the clipboard.
- You may warn that another program can drop or change that data. Say nothing more about how another program behaves: nobody tests that for every release.

| Write | Not |
|---|---|
| Paste the shapes in Excalidraw. | Paste the shapes in another program. |
| An `.odg` file holds the pattern as a picture of its tile. | Other programs show the pattern as a picture of its tile. |
| DiaCraft keeps the extra backgrounds in its own data. Another program that saves the file may drop them. | LibreOffice does not keep them when it saves the drawing again. |

## 4. Keep history out

Git and the release notes hold history. A reference or status page says what is true today.

- No page has a revision table or a list of its changes.
- Text about one release after another stands in the changelog only (`site/changelog.html`).
- A status cell gives the state. It does not tell how the state came about ("was ...", "after the fix of ...").
- The scored progress pages keep one line: `> **Last reviewed:** YYYY-MM-DD`.

## 5. One fact, one page

A fact that changes lives on one page. Other pages link to it or use a generated value. When the fact changes, change it on its owner page.

| Fact | Owner page |
|---|---|
| Counts of stencils, masters, templates and commands | `ROADMAP.md`, "Headline numbers" |
| Count of Kani proofs | `docs/development.md`, "Proved today" |
| Size of the web build | `docs/hardware-parity.md`, the "Builds" row |
| Rust version | `docs/development.md`, "Tools" |
| Downloads and system needs | the website's download section, for users; `docs/releasing.md`, for builders |
| File types that DiaCraft opens and saves | the help topic `guides/file-formats.md`, for users; `docs/file-format-parity.md`, for the status |
| Release history | `site/changelog.html` (the What's New topic of the help is made from it) |
| What a command does | `docs/editing-commands.md`; `docs/cli.md` and `docs/mcp.md` say only how to call it |

## 6. What is checked

| Check | What it holds |
|---|---|
| `cargo xtask docs` | only the scored progress pages have a status line, and it holds a date alone; no table row stands twice in a page |
| `cargo xtask help check` | the format of topics, tooltips and help tables, and their links; it refuses a tooltip over 400 characters, where section 1 asks for 200 |
| `cargo xtask brands` | the names of products |
| `cargo xtask site` | the website's links, metadata and generated parts |

No check measures the other limits of section 1: read your text against them. 0.3.0 plans checks of lengths, ids, history and facts that stand on two pages.

## Sources

- Google developer documentation style guide, "Paragraph structure": "avoid walls of text"; "put the most important information first in a paragraph". https://developers.google.com/style/paragraph-structure (read 2026-12-11)
- Same guide, "Sentence structure" (condition before instruction) and "Headings and titles" (sentence case; bare infinitive for tasks). https://developers.google.com/style/sentence-structure, https://developers.google.com/style/headings (read 2026-12-11)
- Same guide, "Voice and tone": avoid jargon and placeholder phrases like "please note". https://developers.google.com/style/tone (read 2026-12-11)
- ASD-STE100 Simplified Technical English, as summarised in Wikipedia. https://en.wikipedia.org/wiki/Simplified_Technical_English (read 2026-12-11)
  - At most 20 words in a procedure sentence, 25 in a descriptive one.
  - One topic per paragraph, at most six sentences.
  - Do not omit articles, verbs or subjects to make text shorter.
