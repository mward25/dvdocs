# Release checklist

- [ ] Cargo.toml version updated, and `cargo build` was run so `Cargo.lock` is updated.
- [ ] `gui/dvdocs-gui/package.json`'s version was updated and `npm install` was run so `package-lock.json` is updated.
- [ ] Final publishing steps
  - [ ] Run `VERSION=v<your version> git tag $VERSION -m "$(git cliff -ut $VERSION)" && git push origin $VERSION`.
  - [ ] Run `cargo publish`.
