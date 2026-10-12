# Philosiphy

 - Graphical tools,
 - CLI First

## Purpose

Provide easy ways to mirror and view online documentation locally.

## Commands

- `docy list` Lists all docs that have been cloned in the format `doc-name	doc-source`
- `docy clone <name> <source>` Clones docs from a website, or from a dedicated source. Writes docinfo.toml that describes sourcing
 - By default, assumes it's `http://`, however, other uri types may be specially supported. For example:
  - `file://` Docs from a local file/directory, ie, those in `/usr/share/docs`
  - `devdocs://` Download from devdocs
- `docy update [<name>]` Updates docs & re-clones
- `docy remove <name>` Remove a doc
- `docy render <name>` Render docs to markdown for easy grepping
- `docy view <doc-name>` Prints all pages in a docset
- `docy view <doc-name> -p/--page <page` Views a specific page
- `docy ui` Fuzzy search for docsets
- `docy ui <source-name>` Fuzzy search & view files in a specific docset

## Stack

- Primary language: `rust`.
- Dependencies: `cargo`.
- Optional Dependencies: `httrac` for cloning websites, `pandoc` for rendering to markdown.
- Possible other deps: `fzf`.

## Graphical 

Stack:
[electron forge](https://github.com/electron/forge)

Why? Because I wanted to learn how to use electron.

Data: Uses cli for data & updates.
