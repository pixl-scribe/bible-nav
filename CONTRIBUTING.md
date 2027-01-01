# Contributing to Bible Nav

Thank you for wanting to help. Bible Nav exists to preserve the
traditional text of Holy Scripture and make it easy to read and study, so
contributions are judged first by whether they serve that purpose. Please
read [GOALS.md](GOALS.md) before starting on anything large, and
[ROADMAP.md](ROADMAP.md) to see what's planned.

## Doctrinal basis

Bible Nav is a project for the church. All code and module contributors
should be able to affirm the doctrines of the **infallibility of Holy
Scripture** and its **providential preservation**, as stated in
[the Westminster Confession of Faith, Chapter 1, "Of the Holy Scripture"](https://opc.org/wcf.html#Chapter_01).

All code and module contributors should also subscribe to one of the
following confessions of faith:

- the Westminster Standards
- the Three Forms of Unity
- the Second London Baptist Confession
- the Savoy Declaration
- the Formula of Concord
- the Thirty-Nine Articles

Contributing code or modules is taken as your affirmation of these. No
list will be kept of contributors' beliefs, for privacy reasons.

These requirements apply to this project's own repositories and the
modules it signs. We understand that our goals and contributor
affirmation requirements are restrictive. If you disagree, you are welcome
to fork the project under the [MIT-0](LICENSE) license.

## Ways to help

- **Report a text error.** Accuracy comes first: a dropped or altered word
  is a serious bug. Please name the module and version, the verse, what
  you expected, and your evidence, ideally the page of a printed edition
  or a scan of it.
- **Report a bug or suggest a feature** in the issue tracker. Check
  [GOALS.md](GOALS.md) first: features that make the app slower, larger,
  or dependent on the internet are unlikely to be accepted.
- **Translate the interface.** All text the app shows is in
  `src/locales/en-US.json`. A new language starts as a copy of that file.
- **Contribute code.** For anything beyond a small fix, open an issue
  first so the design can be agreed before you spend time on it.

## Code

Read [docs/architecture.md](docs/architecture.md) and
[docs/style-guide.md](docs/style-guide.md) first: they give the rules the
app is built by, each with its reason.

- The app is Tauri 2 with SvelteKit, Tailwind and DaisyUI, and a slim Rust
  backend. Modules are built by the separate
  [bible-nav-modules](https://github.com/pixl-scribe/bible-nav-modules)
  project; the module format is shared by both, so a change to it needs
  both projects changed together.
- Before sending a change, run `npm run check`, `npm run lint` and
  `npm test`, and `cargo clippy --workspace --all-targets` and
  `cargo test --workspace`.
- Every piece of text the app shows goes through the translation files,
  never written directly in a component.
- Keep dependencies few and small, and measure what a change costs in app
  size, memory, and speed on modest hardware.

## License of contributions

By contributing, you agree that your contribution is licensed under
[MIT No Attribution (MIT-0)](LICENSE), like the rest of the project:
freely given for the free use of the church.
