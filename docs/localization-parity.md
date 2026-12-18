# Localization parity

> **Last reviewed:** 2026-12-17

The target is the reference app's desktop edition, and M1 sets which release. The reference app was never taken apart: what it does comes from public documentation and public sample files, and the files DiaCraft writes are being tested by opening them in it, in LibreOffice Draw and in draw.io.

**Headline:** English is the default (measured). What the reference app ships in which languages is looked into later, from public sources only. Three designs and their plans were approved by the owner on 2026-11-26: translating the interface and the website, the language of text with spelling and proofing and in-app help, search and contextual help. Built so far: right-to-left text and its editing; the language of each run of text, a language tag read, kept and written in VSDX, `.odg` and `.diacraft` files; the settings file (`config.toml`, which the desktop programs write at their first start, holding the text's editing language taken from the system) and the language data tables; the help crate with its topics and check, which the command line and the MCP server use for `help.search`, `help.topic` and `help.topics`, and the Help pane that shows them in English. File, Options, Language chooses the display language (see "Interface language" below). The ribbon, the mini toolbar, the right-click menu of the drawing, the Language and Proofing pages of Options and some dialogs are translated into the seven languages of the table; the rest of the window, the command line and the site are in English. A program can check spelling by command (`spelling.next`, `spelling.check`, `spelling.check_text`, corrections, custom dictionaries and `proofing.options`), and the window marks a misspelled word while its text is edited, goes through a drawing's words in the Spelling window (F7) and keeps the person's dictionaries in Options, Proofing; [gaps](gaps.md) F248 says what the check leaves out. Planned: the rest of the window, the command line's help, the help topics and the website translated with AI, into German, French, Spanish, Brazilian Portuguese, Japanese and Simplified Chinese first, and AutoCorrect. In-app help is built in English in 0.2.7: the Help pane, ScreenTips, F1 help, the title bar's search and the Help tab.

| Language | UI strings translated | Status |
|---|---|---|
| English | Source language | Default and fallback |
| Danish | The ribbon, the mini toolbar, the right-click menu of the drawing, the Language and Proofing pages of Options and some dialogs: [catalog](../i18n/app/locales/da/diacraft.tsv), [style note](translating.md#danish-style-note), [glossary](../i18n/app/locales/da/glossary.tsv) | Partial |
| French | The ribbon, the mini toolbar, the right-click menu of the drawing, the Language and Proofing pages of Options and some dialogs: [catalog](../i18n/app/locales/fr/diacraft.tsv), [style note](translating.md#french-style-note), [glossary](../i18n/app/locales/fr/glossary.tsv) | Partial |
| German | The ribbon, the mini toolbar, the right-click menu of the drawing, the Language and Proofing pages of Options and some dialogs: [catalog](../i18n/app/locales/de/diacraft.tsv), [style note](translating.md#german-style-note), [glossary](../i18n/app/locales/de/glossary.tsv) | Partial |
| Italian | The ribbon, the mini toolbar, the right-click menu of the drawing, the Language and Proofing pages of Options and some dialogs: [catalog](../i18n/app/locales/it/diacraft.tsv), [style note](translating.md#italian-style-note), [glossary](../i18n/app/locales/it/glossary.tsv) | Partial |
| Portuguese (Brazil) | The ribbon, the mini toolbar, the right-click menu of the drawing, the Language and Proofing pages of Options and some dialogs: [catalog](../i18n/app/locales/pt-br/diacraft.tsv), [style note](translating.md#brazilian-portuguese-style-note), [glossary](../i18n/app/locales/pt-br/glossary.tsv) | Partial |
| Spanish | The ribbon, the mini toolbar, the right-click menu of the drawing, the Language and Proofing pages of Options and some dialogs: [catalog](../i18n/app/locales/es/diacraft.tsv), [style note](translating.md#spanish-style-note), [glossary](../i18n/app/locales/es/glossary.tsv) | Partial |
| Swedish | The ribbon, the mini toolbar, the right-click menu of the drawing, the Language and Proofing pages of Options and some dialogs: [catalog](../i18n/app/locales/sv/diacraft.tsv), [style note](translating.md#swedish-style-note), [glossary](../i18n/app/locales/sv/glossary.tsv) | Partial |

## Interface language

Choose the display language in **File, Options, Language**, under **Display language**. The list has **Use the system's language** and each offered language by its own name: English, Dansk, Deutsch, Español, Français, Italiano, Português (Brasil) and Svenska. The start choice follows the system and shows English when none of its languages is offered; a system in any Portuguese gets Brazilian Portuguese. OK applies the choice at once, with no restart, on the desktop and in the browser, and keeps it with your settings (`[interface] language`).

The command `window.displayLanguage {code}` does the same for a program. For one run, `--lang <code>`, the variable `DIACRAFT_LANG` and, in the browser, `?lang=<code>` choose a language without saving it. Under **Regional format**, you choose whether the dates of print headers and footers follow the system or the display language (`window.regionalFormat`).

The catalogs are `i18n/app/locales/<code>/diacraft.tsv`: UTF-8 rows of a context, the English text and the translation, separated by tabs. The ribbon's rows have the context `ribbon`, or a context that names a place of it (`ribbon.fill`), and a dialog's rows have none. `i18n/languages.toml` lists the languages. A label with no row shows in English. Every ribbon label is looked up this way, so a row translates it. Tests check that every catalog reads with no row left out, that it names every tab of the ribbon, and that the window's faces have a glyph for each of its characters. `DIACRAFT_I18N_DIR` shows a correction before it is built in: see [translating](translating.md).

The setting does not change document text or its editing language.

These parts of the window are translated:

- the ribbon, the mini toolbar and the right-click menu of the drawing, with the spelling rows of an open text's menu;
- the line under an open text that says a spelling dictionary is loading;
- the frame of the Options dialog (its title, the names of its pages, OK and Cancel) and its Language and Proofing pages;
- the Spelling and Custom Dictionaries windows;
- the Distribute Shapes, Move Shapes and Array Shapes dialogs.

The rest of the window, the command line and the website are in English. Each catalog has a row for every row of the [list of the texts](../i18n/app/source.tsv), and a test holds it so: a text added to the window fails the test until the seven languages have it. `cargo xtask i18n report` says which rows a catalog lacks. A text that means two things on the ribbon has a row for each place: see [translating](translating.md#one-english-text-two-meanings).

## Document language and help

DiaCraft edits right-to-left text, reads and writes language tags on text runs in VSDX, `.odg` and `.diacraft` files, and seeds the profile's editing language from the system. The language data tables and the help crate exist, and the Help pane shows the help topics in English. The spelling check and what it leaves out are in [gaps](gaps.md) F248. A printed header or footer writes its date and time in the formats of the system's region, from CLDR's data (the `DateFormat` of `craft-i18n`); a date in the Shape Data window is still written in the US form.
