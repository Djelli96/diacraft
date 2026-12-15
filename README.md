# DiaCraft

![DiaCraft — diagramming software, with an engraved octopus connecting diagram shapes](assets/branding/diacraft-cover.png)

**[Watch the 5-minute overview of DiaCraft 0.2.6](https://youtu.be/OIVUibWJjSk)** on YouTube, or the [55-second Short](https://www.youtube.com/shorts/lcnmzfaxEDA). More videos, a short clip for each feature and deep dives into UML, BPMN and C4, are on the [DiaCraft YouTube channel](https://www.youtube.com/@DiaCraft-app).

DiaCraft is an open-source, pure-Rust diagramming application: stencils and masters, ShapeSheet formulas, smart connectors,
the VSDX file formats, draw.io diagrams, and the other diagram formats people commonly use alongside them. It targets macOS, Windows, Linux
and the web, and everything a person can do can also be driven by an agent through a CLI and an MCP server. An agent's files can be kept to the folders you grant
(`--automation-read-root` and `--automation-write-root`, for the MCP server and the app's control channel: [`docs/mcp.md`](docs/mcp.md)); with none given it reaches any file you can.

## File formats

DiaCraft opens and saves Visio drawings, stencils and templates (`.vsdx`, `.vsdm`, `.vssx`, `.vssm`, `.vstx`, `.vstm`),
OpenDocument drawings and templates (`.odg`, `.otg`, `.fodg`) and its own `.diacraft` files ([public specification](docs/diacraft-format.md)). It also:

- opens draw.io diagrams (`.drawio`, `.dio`, and inside `.drawio.svg` and `.drawio.png` images) as new drawings, with their pages, shapes, connectors, text, data, pictures, background pages and page colours, and saves them as `.drawio` files or images again, or in the formats above;
- opens Excalidraw drawings (`.excalidraw`, and scene and clipboard `.json`) as new drawings of editable shapes, text, groups and pictures ([mapping](docs/scene-json-import.md), [verification record](docs/scene-json-import-evidence.md));
- opens an SVG or SVGZ file as a new drawing holding one picture, or adds it to a drawing by Insert, a drop or a copied file; Convert to Group turns such a picture into a group of shapes;
- exports a page as PNG, SVG or PDF, or every page as one web page.

## Status

**0.2.7, an early release.** Many of the window's controls are drawn and not working yet; [`ROADMAP.md`](ROADMAP.md) says what comes next. What works:

- a window laid out like a diagramming app: ribbon, Shapes window, rulers and grid, page tabs, status bar and File view;
- opening `.vsdx` files, draw.io diagrams, Excalidraw drawings and OpenDocument drawings (`diacraft FILE`, or File, Open) and drawing every page;
- drawing by hand: drop shapes, move and resize them, join them with connectors, type labels, colour them, set fonts, turn, flip, align and reorder them;
- saving as `.diacraft` (a new drawing's format), `.vsdx`, `.drawio` or `.odg`; a drawing you opened keeps its own format unless you choose another;
- the ShapeSheet window, alt text with an accessibility check, and shape operations such as Union, Fragment and Fit Curve ([`docs/editing-commands.md`](docs/editing-commands.md));
- `diacraft-cli convert FILE --out PATH`, which writes the type that `PATH`'s extension names ([`docs/cli.md`](docs/cli.md));
- a command engine, a control channel, a CLI and an MCP server.

New in 0.2.7:

- shape effects (reflection, glow, soft edges, bevel and 3-D rotation) in the Format Shape pane, and the theme's effect and connector sets;
- data from a text file or a workbook: the External Data window, Link Data, Refresh, and data graphics with their gallery and a legend;
- Check Diagram, Compare Drawings, shape reports as CSV, Save as Web Page and Copy Page as Picture;
- KeyTips, the Help pane, ScreenTips, F1 help and a search box in the title bar;
- a hand-drawn look, Edit Points, and draw.io's library shapes opened as DiaCraft's own;
- recovery copies of unsaved drawings, printed headers and footers, and a drawing's properties on the Info page;
- stencils on demand: the browser version fetches a stencil when you open it.

More to read:

- [The stencil list](docs/stencils.md): 275 built-in stencils with 6,883 masters, and the 95 templates of File, New.
- [Interface language](docs/localization-parity.md#interface-language): the ribbon's tab names and four of its controls in Danish, French, German, Italian, Spanish or Swedish.
- [Connector labels](docs/file-format-parity.md#connector-labels): how a label moves and turns with its connector, drawn or from a draw.io, VSDX or `.odg` drawing.
- [The window's look](docs/ui-parity.md) and [the octopus icon](docs/branding.md).

## In the browser

The web build runs the same window in a browser tab, and the site's "Open DiaCraft in your browser" page says what it leaves out. It opens, saves and exports files on the reader's computer (the file chooser or a drop, a download or a write to the file the reader chose). Everything stays on your own computer, and DiaCraft sends none of it anywhere; it refuses in words a drawing too large for the browser's memory, and has no printer, only a PDF ([`docs/website.md`](docs/website.md), "The web app").

## Install

Each release on the project's GitHub releases page has downloads for Linux, Windows and macOS, with a `SHA256SUMS.txt` file to check them against. Each holds the app (`diacraft`) and the command line tool (`diacraft-cli`); [`docs/releasing.md`](docs/releasing.md) says what else. **The downloads are not signed in 0.2**, so Windows and macOS ask you to confirm the first time you open the app ([how](docs/releasing.md#opening-an-unsigned-download)).

| System | Download | Needs |
|---|---|---|
| Linux, Intel/AMD (x86_64) and ARM64 | `diacraft-<version>-linux-<arch>.AppImage` (make it executable and run it), `.deb` (`sudo apt install ./file.deb`), `.rpm` (from 0.2.4; `sudo dnf install ./file.rpm`) or `.tar.gz` (unpack it and run `./diacraft`, or `./install.sh` to add it to your menu); `<arch>` is `x86_64` or `aarch64` | glibc 2.35 or newer (Ubuntu 22.04, Debian 12), Wayland or X11, a Vulkan or OpenGL driver |
| Windows, Intel/AMD (x64) and ARM64 | `diacraft-<version>-windows-<arch>.msi` (installs for you alone, no administrator rights) or `-portable.zip` (unpack it and double-click `diacraft.exe`); `<arch>` is `x64` or `arm64` | Windows 10 or 11, a DirectX 12, Vulkan or OpenGL driver |
| macOS, Apple silicon and Intel | `diacraft-<version>-macos-<arch>.dmg` (drag `DiaCraft.app` onto Applications) or `.zip`; `<arch>` is `arm64` (Apple silicon) or `x86_64` (Intel) | macOS 11 or newer |
| Any system, on a web server of your own | `diacraft-<version>-web.zip` (from 0.2.6): the browser version as plain files; unpack it into a folder of a web server and open that folder's address (its `README.txt` says what the server must send) | a web server that sends files, and HTTPS or `localhost` for what a browser keeps for secure pages |

Each release also has MCP bundles (`diacraft-mcp-<version>-<system>-<cpu>.mcpb`) for an app that installs MCP servers ([`docs/mcp.md`](docs/mcp.md), "Installing it from a bundle or a directory"). To build from source, see [`CONTRIBUTING.md`](CONTRIBUTING.md).

## How it is built

Most of DiaCraft's code and documentation is written by AI coding agents, and the human maintainer decides what is built, in what order, and what ships. The agents follow the rules in [`AGENTS.md`](AGENTS.md):

- DiaCraft is written from public information only. Nothing from another vendor's program is used (no binaries, stencils, templates, fonts or help files), and no code under a copyleft licence is copied.
- The desktop application whose files DiaCraft opens and saves, which the docs call the reference app, is never taken apart: how it behaves comes from its public documentation and public sample files, and claims about that stay marked unverified.
- Lints refuse `unsafe`, `unwrap`, `expect` and `panic` in shipped code, the file readers are fuzzed, more than 750 properties are proved with Kani, and a full gate of more than 33,000 tests passes before anything is pushed.
- Code copied from other projects is listed in [`docs/provenance.md`](docs/provenance.md) and every asset in [`ATTRIBUTION.md`](ATTRIBUTION.md); the branding art is AI-assisted, as [`NOTICE`](NOTICE) says.

**The files DiaCraft writes are being tested by opening them in the reference app, in LibreOffice Draw and in draw.io.** If a DiaCraft file does not open as you expect in one of them, a public issue saying what happened helps a lot.

The architecture and standards follow the [storytold craft apps](https://github.com/storytold/vectorcraft), and some of their permissively licensed code is reused with attribution. DiaCraft is an independent project; the trademarks it names, and the owners it is not affiliated with or endorsed by, are in [`NOTICE`](NOTICE).

## License

Code and original assets are licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

The licences of the libraries DiaCraft is built from are in [`THIRD-PARTY-LICENSES.txt`](THIRD-PARTY-LICENSES.txt). Every download carries it beside [`NOTICE`](NOTICE) and [`ATTRIBUTION.md`](ATTRIBUTION.md) (the fonts and the pictures), and the window shows it under File, About, Third-party licences. The web build has a list of its own, [`THIRD-PARTY-LICENSES-WEB.txt`](THIRD-PARTY-LICENSES-WEB.txt), which the web app's window shows.

## Forked dependencies

Some libraries DiaCraft is built from come from forks in the [`intergrado`](https://github.com/intergrado) organisation, each pinned in [`Cargo.toml`](Cargo.toml) at a full revision. [`docs/forked-dependencies.md`](docs/forked-dependencies.md) lists each fork, why it is kept, its upstream pull requests and when it goes back to the official version.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-15 | major | A short README; the stencil list moves to docs/stencils.md, the connector-label notes to docs/file-format-parity.md and the build notes to CONTRIBUTING.md (the owner, 2026-12-15) |
| 2026-12-15 | minor | The forked dependencies are listed in docs/forked-dependencies.md, which the README links (the owner, 2026-12-15) |
| 2026-12-14 | minor | The video line points to the overview of 0.2.6 and the channel's other videos (the owner, 2026-12-14); the web build fetches the help topics and the stencils too |
| 2026-12-13 | minor | The status is 0.2.7; the list of what is new names recovery copies, printed headers and footers and the Info page |
| 2026-12-12 | minor | A list of what 0.2.7 adds; the web module's size is left to the hardware parity page |
| 2026-12-06 | minor | Describe editable scene JSON import and link its mapping and verification evidence |
