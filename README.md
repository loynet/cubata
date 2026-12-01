# cubata

**cubata** is a small static site generator for [Neocities](https://neocities.org/) blogs. You keep
your pages in a plain source folder (also called a *cubata*), run one command, and it assembles a
complete static site — site-wide header/footer, dated posts, a post archive, and an RSS feed — ready
to publish.

## Features

- Pages in Markdown (via `comrak`: CommonMark plus tables, footnotes, task lists, strikethrough,
  autolinks, superscript, description lists, and `$math$`) or plain HTML.
- A shared header and footer wrapped around every page, with one shared stylesheet.
- Dated posts: automatic titles, newest-first ordering, previous/next navigation, and a
  `<archive>` tag you can drop into any page.
- An RSS 2.0 feed built from your posts.
- One-command publishing to Neocities, including a `--recent` mode that uploads the two newest
  posts by default, plus their images and the index/archive/about/feed files.

## Requirements

A Rust 1.88 or newer toolchain; the crate targets edition 2021. HTTP is built on `rustls`,
so no OpenSSL installation is needed.

## Build and install

```sh
cargo build --release        # binary at ./target/release/cubata
cargo install --path .       # or install `cubata` into ~/.cargo/bin
```

## Quick start

A minimal cubata looks like this:

```text
site/
├── index.md
├── archive.md
├── header.md
├── footer.md
├── style/
│   └── style.css
├── posts/
│   └── 03-10-2025-Hello-World.md
└── images/
```

Pages, headers, and footers may use any supported extension (`.md`, `.txt`, `.htm`, `.html`, or
`.htmls`).
This example is Markdown. You can change any of the files to your language or linking.

The result is written to a **sibling** directory named after the source, with `-built` appended:

```text
site-built/
├── index.html
├── archive.html
├── feed.xml
├── posts/
│   └── 30-11-2026-Hello-World.html
├── style/
│   └── style.css
└── images/
```

Add `images/favicon.png` (or `favicon.ico`) if you want a favicon; otherwise the build prints a
warning and omits the icon link.

## The cubata format

A source directory **must** contain:

| Path | Purpose |
| --- | --- |
| `index.*` | Mandatory landing page. |
| `header.*` | Site header markup, wrapped in `<header id="header">`. |
| `footer.*` | Site footer markup, wrapped in `<footer id="footer">`. |
| `style/style.css` | The site stylesheet. |

It **may** contain:

| Path | Purpose |
| --- | --- |
| `images/` | Images, copied flat into the build. Holds the favicon; the icon link points at whichever of `favicon.png` or `favicon.ico` is present. |
| `posts/` | Dated posts (see below). |
| Any other root file | An ordinary page, e.g. `about.md`, `contact.html`. |

Rules:

- Supported extensions, for pages, headers, and footers alike: `.htm`, `.html`, `.htmls`, `.md`, `.txt`.
- Files and directories starting with `.` are hidden and skipped.
- `images/` and `style/` are copied **flat**, not recursively — subfolders are not copied.
- Root-level pages are written to `<name>.html` at the build root. Pages in subdirectories are
  always written under `posts/`, so keep nested content in `posts/`.
- A `_` in a filename marks where the output name stops (`about_me.md` builds to `about.html`); on
  posts it also selects the dated-only form described below.
- A file that fails to build prints an `ERROR:`/`WARNING:` and the build continues. A missing
  required file aborts the build.

## Pages

Root pages are free-form; any supported extension works. The `<title>` comes from the filename:
hyphens become spaces and each word is capitalised (`about-me.md` → `About Me`). Posts additionally
get an automatic `<h1>` and date line. The page body is inserted into `<article id="content">`,
between the header and the footer.

Markdown links written as `./page` or `../page` are rewritten to the root-absolute `/page.html`
(targets that already end in `.html` are left alone); raw HTML `href="./…"` and `href="../…"` are
flipped between root and nested depth. Writing links as if from the site root
(`./images/photo.jpg`, `./archive.html`) is therefore the safe default — they are adjusted
automatically for posts.

## Posts

Posts live in `posts/` and their filenames must begin with a zero-padded `dd-MM-yyyy` date followed
by `-` or `_`. Anything after the separator is the name. Subdirectories are allowed; output is
flattened, so `posts/2025/03-10-2025-x.md` builds to `posts/03-10-2025-x.html`.

| Filename | Output | Title |
| --- | --- | --- |
| `posts/03-10-2025-Hello-World.md` | `posts/03-10-2025-Hello-World.html` | `Hello World` |
| `posts/03-10-2025_hello-world.md` | `posts/03-10-2025.html` | `Hello World` |
| `posts/03-10-2025_hello_My Fancy Title.md` | `posts/03-10-2025.html` | `My Fancy Title` |

- The second form gives you a clean, dated-only URL: everything before the first `_` becomes the
  output filename.
- The third form sets an **exact** title: the segment after the first `_` is used verbatim, which
  preserves capitalisation and punctuation.
- A post filename containing `_None` (for example `posts/03-10-2025-notes_None.md`) is rendered
  without the automatic `<h1>` and date line, for content that brings its own heading.

Posts normally show the title, the date (`3 outubro 2025`), and a previous/next nav:

```html
<nav id="nextprev">« Anterior | <a href="../index.html">Início</a> | Próximo »</nav>
```

Posts are sorted newest first; `« Anterior` goes to the older post and `Próximo »` to the newer one.
A post without a valid `dd-MM-yyyy` date and `-`/`_` separator, or whose name is empty, is skipped
with a warning.

## Header and footer tags

These custom tags are read out of `header.*` and removed from the emitted markup.

| Tag | Behaviour |
| --- | --- |
| `<rss-title>` | Feed channel title. |
| `<rss-description>` | Feed channel description. |
| `<rss-link>` | Site base URL. Item links are built as `<rss-link>/posts/<file>`; a trailing `/` on the base is optional. |
| `<rss-language>` | Channel language, default `en`. |
| `<rss-ttl>` | Channel TTL in minutes, default `1440`. |

A feed is generated only when `<rss-title>`, `<rss-description>` and `<rss-link>` are **all**
present. Each post becomes an `<item>` whose description is that post's article HTML (minus the
generated title, date, and nav). If any of the three is missing, no feed is produced — and the tags
are left in the markup, so make sure the set is complete.

`<archive>` is expanded anywhere on a page. `<style>` is a directive only in the header/footer; a
`<style>` block in page content is left as CSS.

| Tag | Behaviour |
| --- | --- |
| `<style>name</style>` | In the header/footer, uses `style/name.css` as the page stylesheet instead of `style.css`. The `.css` extension is optional. |
| `<archive count="N" more="page">` | Replaced by a `#postlistdiv` list of posts. `count` limits how many (absent or `0` means all); `more` adds a “mais publicações” link to `page.html` when the list is truncated. On a page named `archive`, the list is grouped under `<h3>` year headings. |

`<style>name</style>` points the page's stylesheet link at `style/name.css`, with or without a
favicon. A `<style>` block that isn't a bare filename (inline CSS) is left untouched, whether it
appears in the header/footer or in page content.

`<rss>…</rss>` is a wrapper for your feed link (for example
`<rss><a href="./feed.xml">RSS</a></rss>`): it is stripped from every page when no feed was
generated, so no page carries a dead feed link.

## Command line

```text
cubata <path-to-cubata> [flags]
```

| Flag | Effect |
| --- | --- |
| `--upload` | Upload the build directory to Neocities. Requires a stored API key; without one it stops before building. |
| `--recent[=N]` | With `--upload`, upload only the N newest posts (default `2`), the images they reference, and the index/archive/about/feed files. |
| `--no-index`, `--no-archive`, `--no-about`, `--no-rss` | Leave those files out of the `--recent` upload set. |
| `--upload-config` | Prompt for and store a Neocities API key. No build is run. |

`--recent` affects **uploads only** — a build always produces every page, and `--recent` without
`--upload` has no effect. An invalid `--recent=N` prints a warning and falls back to `2`.

## Publishing to Neocities

Get an API key from <https://neocities.org/settings#api>, then store it:

```sh
cubata --upload-config
```

It is written to `~/.config/cubata/neocities.json` (`%USERPROFILE%\.config\cubata\neocities.json` on
Windows) as `{"ApiKey": "…"}`. The key name is PascalCase so existing config files keep loading.
If no key is stored, `--upload` stops before building and points you at `--upload-config`.

Then build and publish:

```sh
cubata ./my-site --upload              # every file in the build
cubata ./my-site --upload --recent     # two newest posts, their images, index/archive/about/feed
cubata ./my-site --upload --recent=3 --no-about
```

Uploads go one file per request, 100 ms apart, and each file is reported as it completes. Files
missing from the `--recent` set are skipped with a warning. The Neocities API only creates or
replaces files, so **deletions are not propagated** — remove retired pages through the Neocities
dashboard.

## Output

- The build directory is `<source-name>-built`, next to the source, and is **never cleaned**. Stale
  pages stay behind (and are uploaded by a plain `--upload`), but handmade HTML pages dropped into
  the directory survive rebuilds.
- Root pages, `posts/`, `images/`, `style/` and `feed.xml` are written there; the site is complete
  and static, with no runtime dependencies.

## How it works

`process_zone` in `src/build.rs` walks the source, loads the header and footer, renders each page,
post-processes the markup, then writes the output. The modules:

| File | Responsibility |
| --- | --- |
| `src/main.rs` | CLI parsing, Tokio runtime, `build_once`. |
| `src/build.rs` | Orchestration: walk the cubata, assemble pages, write output, compute the `--recent` set. |
| `src/html.rs` | `lol_html` stream rewrites and `scraper` queries: header/footer tags, `<archive>`, `<rss>`, `<style>`. |
| `src/markdown.rs` | Markdown → HTML via `comrak`, plus relative-link rewriting. |
| `src/dates.rs` | pt-PT page dates and English RFC 822 feed dates. |
| `src/paths.rs` | Filename constants, naming rules, depth-aware path rewriting. |
| `src/rss.rs` | Feed `<item>` generation. |
| `src/neocities.rs` | Neocities client, upload glue, and API-key config. |

## Development

```sh
cargo build
cargo clippy
cargo test
cargo run -- ./my-site
```

Run the suite with `cargo test`. Unit tests sit next to each module; the end-to-end build tests
(which assemble throwaway cubata directories and inspect the `*-built` result) are in
`src/build.rs`. Fork-only GitHub Actions uses each runner’s default Rust/Cargo toolchain to test on Linux,
macOS, and Windows, and checks formatting, Clippy, and dependencies. For changes that affect generated markup,
also build a sample cubata and inspect the output. Detailed behavioural rules and conventions live in
[AGENTS.md](AGENTS.md); treat output naming, stdout wording, and the `///`-annotated functions as a
contract rather than incidental code.

Dependency checks (install the corresponding Cargo subcommands first):

```sh
cargo machete
cargo audit --deny warnings
cargo deny --locked check advisories bans sources
cargo outdated --root-deps-only
```

`cargo deny` currently uses its default advisory, duplicate-version, and source checks.
License approval needs a project license and an explicit license policy first.
The newer `comrak` and `reqwest` major versions need separate review because they change
heading markup and TLS configuration, respectively. Their current versions are retained;
unused Markdown and HTML-parser default features are disabled.


### Golden-site tests

`cargo test --test golden` builds the fixture in `tests/fixtures/site/` and compares
its generated pages, feed, stylesheets, and image against a checked-in snapshot.
The comparison normalizes line endings, HTML attribute order, and the RSS build
time. It preserves text, links, element order, and preformatted indentation.

Intentional output changes produce a `.snap.new` file. Install the review tool
with `cargo install cargo-insta --locked`, then run `cargo insta review` to inspect
and accept the changes. Review the snapshot diff before committing it; CI never
updates snapshots automatically.

### Fork-only CI and upstream contributions

The workflow and golden-test infrastructure are maintained on `loynet/cubata`'s
`main` branch. Pushes to that branch, including merges, run the full pipeline.
Manual runs are available, and a weekly schedule runs dependency checks only.
GitHub Actions must be enabled on the fork; no publishing credentials are needed.
Jobs are restricted to `loynet/cubata`.

Create upstream contribution branches from `upstream/main`, rather than the
fork's `main`, so fork-only CI commits stay out of upstream pull requests:

```sh
git fetch upstream
git switch -c loynet/change-name upstream/main
# Make and commit the contribution.
git push -u origin loynet/change-name
```

Open the upstream pull request from that contribution branch. To run the fork's
pipeline against the change, merge the same branch into the fork's `main` and
push `main` to `origin`. This does not add fork-only commits to the contribution
branch. When updating the fork from upstream, merge `upstream/main` into the
fork's `main` so its CI commits are retained.
