# CLAUDE.md

Guidance for Claude Code (and anyone else) working on the Bible Nav app.
It's public and shared with every contributor; keep it short, and put the
detail in the documents it imports.

@GOALS.md
@docs/architecture.md
@docs/style-guide.md

Also read when relevant: [CONTRIBUTING.md](CONTRIBUTING.md),
[docs/search-index.md](docs/search-index.md) (Greek search), and, in
[bible-nav-modules](https://github.com/pixl-scribe/bible-nav-modules),
`docs/integrity-spec.md` (signing and checking modules).

## Commands

```
npm i
npm run tauri dev       # run the app in development
npm run check           # svelte-check type checking
npm run lint            # ESLint and Prettier
npm test                # Vitest
npm run pseudolocale    # regenerate src/locales/en-XA.json after changing en-US.json
npm run copy-db         # bundle a module built by bible-nav-modules into src-tauri/resources/
NO_STRIP=true npm run tauri build

# Rust, from this folder (a Cargo workspace: crates/core and src-tauri)
cargo clippy --workspace --all-targets
cargo test --workspace --lib
cargo test --workspace --release --lib   # a release build opens the bundled modules and ignores development keys
```

## Working rules

- Text accuracy comes first: a dropped or altered word is a serious bug.
- Change the module format only together with `bible-nav-modules`.
- Commit or push only when the maintainer asks.
- Never commit secrets or private keys. Release builds trust only the
  maintainer's public keys (`crates/core/src/integrity/keys.rs`).
- Prefer permissively licensed dependencies (MIT, Apache-2.0, BSD, Zlib,
  MIT-0), and fonts under the SIL Open Font License; check each licence
  before adding one.
- Every piece of text the app shows or speaks is translated, but module
  data isn't. See "Translation (i18n)" in `docs/style-guide.md`.
- Before finishing: the checks above pass, and the style guide's
  checklist is met.
