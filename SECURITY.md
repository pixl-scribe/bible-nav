# Security

Bible Nav is meant to be safe to use even where reading the Bible is
dangerous, and to let anyone check that a copy of the Scriptures hasn't
been tampered with ([GOALS.md](GOALS.md)). Security problems are taken
seriously.

## Reporting a vulnerability

**Please don't report a vulnerability in a public issue.** Report it
privately through GitHub: on this repository's **Security** tab, choose
**Report a vulnerability**. The same applies to
[bible-nav-modules](https://github.com/pixl-scribe/bible-nav-modules),
which builds and signs the modules.

Please include what you found, how to reproduce it, and what you think an
attacker could do with it. Bible Nav is maintained by volunteers, so
replies may take a little while, but every report is read.

## What counts

For example:

- a way to make Bible Nav open a module whose signature, file hash or
  text doesn't check out, or to replace a pinned text;
- a way for a module, a download or the module catalog to run code, read
  or write files it shouldn't, or reach the network without the reader
  asking;
- anything that leaves a record of what someone has read, or sends it
  anywhere;
- a weakness in how modules or key statements are signed and checked
  ([integrity spec](https://github.com/pixl-scribe/bible-nav-modules/blob/master/docs/integrity-spec.md)).

A mistake in a text (a wrong word or reading) isn't a security problem
unless you think it was put there deliberately: please report it in a
public issue, with your evidence, as described in
[CONTRIBUTING.md](CONTRIBUTING.md).

## Supported versions

Fixes go into the next release. Use the latest release of Bible Nav, and
check a download as described in its release notes.

## How dependencies are kept safe

See "Dependencies and security" in
[docs/architecture.md](docs/architecture.md).
