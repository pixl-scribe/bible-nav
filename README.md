# Bible Nav

Bible Nav is a cross-platform Bible desktop application built to be
- :compass: easy to use and navigate
- :rocket: modern
- :racing_car: high performant
- :footprints: with a small footprint

## Purpose

Bible Nav is an opinionated Bible platform, devoted to the preservation
of the traditional Reformation text of Christian Scripture (i.e., the
Masoretic Text of the Hebrew Old Testament and Received Text of the Greek
New Testament), with the King James Version as the default English
text. It exists to make that text easy to read and study. Its texts are
signed and checked, so a copy passed from hand to hand can be verified,
with no internet needed.

- [Goals and priorities](GOALS.md)
- [Roadmap](ROADMAP.md)
- [Contributing](CONTRIBUTING.md)

## Dev Steps

```
npm run tauri dev    # runs app in dev mode
npm run lint         # lints the typescript
npm run pseudolocale # regenerate the locales/en-XA.json pseudo locale file for i18n testing
npm run copy-db      # copy and compress default kjv sqlite DB to resources folder
```

## Build Steps

```
NO_STRIP=true npm run tauri build
```

The compiled executable can be found in `src-tauri/target/release`

## Run Steps

## License

Bible Nav is freely given ("freely ye have received, freely give", Matthew 10:8).
It is licensed under [MIT No Attribution (MIT-0)](https://choosealicense.com/licenses/mit-0/),
so you can copy, translate, modify, and distribute it without restriction
and without needing to ask permission. See [LICENSE](LICENSE).

In the spirit of [Let's copy, church](https://copy.church/dedicate/), this
project is offered for the free use of the church.
