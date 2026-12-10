# Roadmap

## CLI Story

- [ ] The user can use `dvdoc` to add, view, and open sources.

- [x] `add` source (to config file)
  - [x] `open` a source.
  - [ ] `index` an existing source
      - [x] Index writes to sources.toml under indexes.
      - [x] Index stored under `~/.cache/dvdoc/index/`
      - [ ] `open` a page (depends on index to get page names)
  - [ ] `search` existing source
