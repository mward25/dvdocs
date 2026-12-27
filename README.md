# ![dvdocs](header.png)

## Vision

Searching for documentation shouldn't be a hassle!
It should be easy, and accessible from the command line.
Adding new sources of offline documentation shouldn't be hard either!
You should just be able to add the web-docs of whatever library/program you are using.

## Installation

### Arch Linux
```sh
yay -S dvdoc
```

### Ubuntu 26.04

```sh
sudo apt install build-essential libssl-dev pkgconf libclang-dev rustup libbrotli-dev
# Setup rust toolchain
rustup toolchain install stable && rustup default stable
# Install dvdoc!
cargo install dvdoc
# NOTE: you may need to add ~/.cargo/bin/ to your path.
echo 'export PATH="$PATH:~/.cargo/bin/"' >> ~/.bashrc
```

### Windows

First, install scoop (https://scoop.sh/).

Then, run

```sh
scoop install openssl
cargo install dvdoc
```

## Bash Completion

In order to use bash completion, do the following:

```bash
source <(COMPLETE=bash dvdoc)
```

Personally, I've added a guard in my .bashrc to ensure that dvdoc is installed so I don't get an error:
```bash
which dvdoc &>/dev/null && eval "$(COMPLETE=bash dvdoc)"
```

## Showcase/Tutorials

### CLI Tutorial

[![CLI Tutorial](https://img.youtube.com/vi/GtF7cjdt300/0.jpg)](https://www.youtube.com/watch?v=GtF7cjdt300)

## TUI Showcase

### Adding Sources

![Demo of adding a source](docs/add.gif)
### Indexing Sources (GIF may not display in browser due to size)

![Demo of indexing a source](docs/index.gif)

### Cloning Sources

![Demo of cloning a source](docs/clone.gif)
### Search Sources

![Demo of searching in a source](docs/search.gif)
### Search *All* Sources

![Demo of searching in all sources](docs/global-search.gif)
## Currently,

Dive docs is a simple CLI documentation program that utilizes the documentation you already have!

### Features

#### Adding Docs

Add docs from either local files with `dvdocs add <url>`
where URL is either `file://some-path-to-local-file`, or
`http(s)://some-website/`. For convenience, you can add it with a name by
using the `-n/--name` flag. If you do not specify a name, the name will be set
to the contents of the URL.

### Indexing Docs

You can then build an index by running `dvdocs index <source name>`

### Searching Docs *(Must Build Index First)*

Run `dvdoc search <query>`, to filter by doc source, use the `-n/--name` flag.

### Opening Docs

After you search, you will be provided with a list of pages and source names.
You can use these to open the documentation source.

i.e.:
```
dvdoc add -n tantivy 'https://docs.rs/tantivy/0.13.3/tantivy/'
dvdoc index tantivy
dvdoc search -n tantivy 'query'
+------------+-----------------------------------------+-------------------------------------------------------------------------+---------+
| page index | title                                   | url                                                                     | source  |
+==========================================================================================================================================+
| 17         | tantivy::fieldnorm - Rust               | https://docs.rs/tantivy/0.13.3/tantivy/fieldnorm/index.html             | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 9          | tantivy::IndexWriter - Rust             | https://docs.rs/tantivy/0.13.3/tantivy/struct.IndexWriter.html          | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 20         | tantivy::Score - Rust                   | https://docs.rs/tantivy/0.13.3/tantivy/type.Score.html                  | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 4          | tantivy::SnippetGenerator - Rust        | https://docs.rs/tantivy/0.13.3/tantivy/struct.SnippetGenerator.html     | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 33         | tantivy::Searcher - Rust                | https://docs.rs/tantivy/0.13.3/tantivy/struct.Searcher.html             | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 13         | tantivy - Rust                          | https://docs.rs/tantivy/0.13.3/tantivy/index.html                       | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 0          | tantivy - Rust                          | https://docs.rs/tantivy/0.13.3/tantivy/                                 | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 22         | tantivy::collector - Rust               | https://docs.rs/tantivy/0.13.3/tantivy/collector/index.html             | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 45         | tantivy::DocSet - Rust                  | https://docs.rs/tantivy/0.13.3/tantivy/trait.DocSet.html                | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 37         | List of all items in this crate         | https://docs.rs/tantivy/0.13.3/tantivy/all.html                         | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 123        | tantivy::query::Explanation - Rust      | https://docs.rs/tantivy/0.13.3/tantivy/query/struct.Explanation.html    | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 171        | tantivy::query::Union - Rust            | https://docs.rs/tantivy/0.13.3/tantivy/query/struct.Union.html          | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 63         | tantivy::query::ConstScorer - Rust      | https://docs.rs/tantivy/0.13.3/tantivy/query/struct.ConstScorer.html    | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 66         | tantivy::query::AllScorer - Rust        | https://docs.rs/tantivy/0.13.3/tantivy/query/struct.AllScorer.html      | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 160        | tantivy::query::AllWeight - Rust        | https://docs.rs/tantivy/0.13.3/tantivy/query/struct.AllWeight.html      | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 187        | tantivy::query::TermQuery - Rust        | https://docs.rs/tantivy/0.13.3/tantivy/query/struct.TermQuery.html      | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 103        | tantivy::query::BoostQuery - Rust       | https://docs.rs/tantivy/0.13.3/tantivy/query/struct.BoostQuery.html     | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 82         | tantivy::query::QueryParserError - Rust | https://docs.rs/tantivy/0.13.3/tantivy/query/enum.QueryParserError.html | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 3          | tantivy::query - Rust                   | https://docs.rs/tantivy/0.13.3/tantivy/query/index.html                 | tantivy |
|------------+-----------------------------------------+-------------------------------------------------------------------------+---------|
| 114        | tantivy::query::Query - Rust            | https://docs.rs/tantivy/0.13.3/tantivy/query/trait.Query.html           | tantivy |
+------------+-----------------------------------------+-------------------------------------------------------------------------+---------+
# Now, pick one to open, for example, to open 'tantivy::query::Query - Rust', do:
dvdoc open tantivy -p 114
```

### Cloning Docs

A complete offline backup of documentation can be made by running `dvdoc clone
<doc-name>`. It can be opened by using `dvdoc open` without the `--online` flag.

### TUI

A fully-functional TUI is available. Simply run `dvdoc tui` to launch it.

## Visions for the Future

More will be added to DvDocs. Checkout the milestones in GitHub for future plans.
