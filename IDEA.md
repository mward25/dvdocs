# Dive Docs (`dvdoc`)

## !Warning!

This document does not reflect current development, especially the technical side. It's just my (Miles) notes I made before I started writing this project.

# Philosophy
 - Graphical tools,
 - CLI First

## General Plan Roadmap 
Ok, so here's our approximate plan:

### Primary

#### Description
Indexer for existing documentation sources:
(ie, /usr/share/doc, some-website). These tools already
exist, they just don't do what I want in this way, so
implementation shouldn't be from-scratch.

```bash
# Adds source to ~/.config/sources.toml
# Source is one of 'file://', 'http[s]://'
dvdoc add [--index] '[<source>]'

# Indexes source
dvdoc index '[source]'
# Shows all pages indexed in a source
dvdoc view '[source]'
# Prints out the page of that source
dvdoc view '[source]' -p/--page [page]

# Opens source or page in dedicated tool
# (depends on uri, config holds mappings:
# uri => tool, src => tool, src supersedes uri. Anyway,
# open opens the page or source root in the dedicated tool
# defined by config)
dvdoc open '[source]' [-p/--page [page]]

# Simple tui: Implement last.
# Shows the source. Shows a description too for said source.
dvdoc ui '[source]'
```

#### Commands

### Secondary
Offline download (ie, devdocs, dasht, zeal).

**Wishlist:** (in order of priority)
 - Website cloner (clones website, has built-in webserver to serve documentation).
 - MCP Server
 - GUI

## Rant
Some context too. It feels dumb to have /usr/share/doc just sit there, then to download a whole separate sqlite docs... There's wikiman, but that doesn't support cli scripting or mcp very easily. There's context 7, but that's just for ai's, not humans. There's dedocs, but it only display's one page; no preview; and you cannot open docs in a web browser without a custom script; also, no importing from other sources..

Also, why can't I just clone a websites front-end, js-and-all and view it?

Kiwix is cool, but I can't navigate from cli easily or grep.

What I want is primarily an aggregator, not a cloner.

Something that can take all the docs I already have on my computer and copy or symlink, then let me search/index through them for what I want. I want something that cli-stable enough to be used in scripts and applications.
## Purpose

Provide easy ways to mirror and view online documentation locally.

## Commands

- `dvdoc list` Lists all docs that have been cloned in the format `doc-name	doc-source`
- `dvdoc clone <name> <source>` Clones docs from a website, or from a dedicated source. Writes docinfo.toml that describes sourcing
 - By default, assumes it's `http://`, however, other uri types may be specially supported. For example:
  - `file://` Docs from a local file/directory, ie, those in `/usr/share/docs`
  - `devdocs://` Download from devdocs
- `dvdoc update [<name>]` Updates docs & re-clones
- `dvdoc remove <name>` Remove a doc
- `dvdoc render <name>` Render docs to markdown for easy grepping
- `dvdoc view <doc-name>` Prints all pages in a docset
- `dvdoc view <doc-name> -p/--page <page` Views a specific page
- `dvdoc ui` Fuzzy search for docsets
- `dvdoc ui <source-name>` Fuzzy search & view files in a specific docset
- `dvdoc web` Launch webui (NOTE: Just graphical app as website)
- `dvdoc gui` Launch graphical app.

## Stack

- Primary language: `rust`.
- Dependencies: `cargo`.
- Optional Dependencies: `httrac` for cloning websites, `pandoc` for rendering to markdown.
- Possible other deps: `fzf`.

### Config:

Whatever config is default, probably `~/.config/dvdoc/dvdoc.toml` on GNU/Linux.

### Data Storage

No databases, data is stored in .toml's.

Data storage locations shall be configurable, but by default, it should be in `~/.local/share/dvdoc/...`

Directory layout:

```
| ~/.local/share/dvdoc
|--------------------/index.toml (Maybe)
|--------------------/<docset-name>
|----------------------------------/info.toml
|----------------------------------/data
|---------------------------------------/<docset-data>
```

`info.toml` stores how the data was cloned/stored so it can be updated.

`index.toml` will be used to store global dvdoc-data if needed.

## Graphical 

Stack:
[electron forge](https://github.com/electron/forge)

Why? Because I wanted to learn how to use electron.

Data: Uses cli for data & updates.
