# Release checklist

- [ ] Cargo.toml version updated, and `cargo build` was run so `Cargo.lock` is updated.
- [ ] `gui/dvdocs-gui/package.json`'s version was updated and `npm install` was run so `package-lock.json` is updated.
- [ ] Final publishing steps
  - [ ] Run `export DVDOC_VER=v<your version>`.
  - [ ] Run `git tag $DVDOC_VER -m "$(git cliff -ut $DVDOC_VER)" && git push origin $DVDOC_VER`.
  - [ ] Run `cargo publish`.
