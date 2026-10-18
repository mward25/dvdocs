# Philosiphy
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
docy add [--index] '[<source>]'

# Indexes source
docy index '[source]'
# Shows all pages indexed in a source
docy view '[source]'
# Prints out the page of that source
docy view '[source]' -p/--page [page]

# Opens source or page in dedicated tool
# (depends on uri, config holds mappings:
# uri => tool, src => tool, src supersedes uri. Anyway,
# open opens the page or source root in the dedicated tool
# defined by config)
docy open '[source]' [-p/--page [page]]

# Simple tui: Implement last.
# Shows the source. Shows a description too for said source.
docy ui '[source]'
```

#### Commands

### Secondary
Offline download (ie, devdocs, dasht, zeal).

**Wishlist:** (in order of priority)
 - Website cloner (clones website, has built-in webserver to serve documentation).
 - MCP Server
 - GUI

## Rant
Some context too. It feels dumb to have /usr/share/doc just sit there, then to download a whole seperate sqlite docs... There's wikiman, but that doesn't support cli scripting or mcp very easily. There's context 7, but that's just for ai's, not humans. There's dedocs, but it only display's one page; no preview; and you cannot open docs in a web browser without a custom script; also, no importing from other sources..

Also, why can't I just clone a websites front-end, js-and-all and view it?

Kiwix is cool, but I can't navigate from cli easily or grep.

What I want is primarily an aggregator, not a cloner.

Something that can take all the docs I already have on my computer and copy or symlink, then let me search/index through them for what I want. I want something that cli-stable enough to be used in scripts and applications.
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
- `docy web` Launch webui (NOTE: Just graphical app as website)
- `docy gui` Launch graphical app.

## Stack

- Primary language: `rust`.
- Dependencies: `cargo`.
- Optional Dependencies: `httrac` for cloning websites, `pandoc` for rendering to markdown.
- Possible other deps: `fzf`.

### Config:

Whatever config is default, probably `~/.config/docy/docy.toml` on GNU/Linux.

### Data Storage

No databases, data is stored in .toml's.

Data storage locations shall be configurable, but by default, it should be in `~/.local/share/docy/...`

Directory layout:

```
| ~/.local/share/docy
|--------------------/index.toml (Maybe)
|--------------------/<docset-name>
|----------------------------------/info.toml
|----------------------------------/data
|---------------------------------------/<docset-data>
```

`info.toml` stores how the data was cloned/stored so it can be updated.

`index.toml` will be used to store global docy-data if needed.

## Graphical 

Stack:
[electron forge](https://github.com/electron/forge)

Why? Because I wanted to learn how to use electron.

Data: Uses cli for data & updates.
