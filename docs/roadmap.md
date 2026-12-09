# Roadmap

## CLI Story

- [ ] The user can use `dvdoc` to add, view, and open sources.

- [x] `add` source (to config file)
  - [x] `open` a source.
  - [ ] `index` an existing source
      - [ ] Index writes to sources.toml under indexes.[source-slug]
      - [ ] Index stored under `~/.cache/dvdoc/index/<source-name>`
      - [ ] `open` a page (depends on index to get page names)
  - [ ] `search` existing source
