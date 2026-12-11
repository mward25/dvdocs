# Roadmap

## CLI Story

- [x] The user can use `dvdoc` to add, view, and open sources.

- [x] `add` source (to config file)
  - [x] `open` a source.
  - [x] `index` an existing source
      - [x] Index writes to sources.toml under indexes.
      - [x] Index stored under `~/.cache/dvdoc/index/`
      - [x] `open` a page (depends on index to get page names)
  - [x] `search` existing source
