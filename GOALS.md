# Goals and priorities

Bible Nav is an opinionated Bible platform, devoted to the preservation
of the traditional Reformation text of Christian Scripture (i.e., the
Masoretic Text of the Hebrew Old Testament and Received Text of the Greek
New Testament).\* It exists to make that text easy to read and study, with
the King James Version as the default English text.

\* The words describing the text are those of the
[Reformation Bible Society's constitution](https://www.reformationbiblesociety.org/constitution/).

## 1. Preservation

If the Bible were ever outlawed or censored, Bible Nav should help the
church keep the sacred text, pass it from hand to hand, and know that a
copy hasn't been tampered with, with no internet and no one to ask.

This is one of the main reasons Bible Nav is a desktop app. Rather than
reading from a central server, which can be shut down, blocked or
changed, every reader keeps their own copy of the Scriptures on their own
computer, and so takes part in preserving them. Many copies in many hands
are far harder to lose or corrupt than one copy on a server. The more we
share and download signed and checksummed copies of the sacred canonical
texts (the Masoretic Text of the Hebrew Old Testament and the Received
Text of the Greek New Testament), the more resistant they become to censorship.

- Every module is signed, and the app checks its signature, its file hash,
  and the fingerprint of its text before opening it.
- The bundled texts are pinned: the app knows exactly which text each one
  must hold, so even a stolen signing key couldn't replace them.
- How the checks work is written down in a short public specification, so
  a copy can be verified without Bible Nav itself.
- Modules live in a visible folder, meant to be copied and shared.

## 2. Freely given

"Freely ye have received, freely give" (Matthew 10:8). The things of God
are not for sale. We follow the principles set out at
[Selling Jesus](https://sellingjesus.org/learn). Everything original to
Bible Nav, its code, its tools and its modules' own work, is given under
[MIT No Attribution (MIT-0)](LICENSE): anyone may copy, translate, change
and share it, without asking and without paying.

## 3. Trustworthy and accurate

A dropped or altered word is a serious bug, never a cosmetic one.

- Every text comes from a named, locked source, with its provenance
  written down: which edition, from where, and every step taken.
- Each text is checked word for word against its source by independent
  tools.
- Corrections are made only with evidence, such as a page of the printed
  edition, and each one is listed in the module's provenance notes.

## 4. Open to scrutiny

Errors in text or code are found by others looking. So the code, the
sources, the tools that build and check each module, and the reasons
behind each correction are all public, and reports of errors are welcome
(see [CONTRIBUTING.md](CONTRIBUTING.md)).

## 5. Lawful and ethical

Bible Nav offers only materials that are free to share: in the public
domain, or under licences that allow it (such as Creative Commons),
properly attributed, with every licence's terms kept. Nothing is offered
whose right to share it is unclear.

## 6. For every language

The Scriptures should be open to all, in any language. The interface is
translatable, including right-to-left languages, and Hebrew and Greek are
displayed exactly as their sources have them.

## 7. For the persecuted church

For believers who must read in secret, now or in the future:

- formats that are easy to hide and easy to share, such as a thumb drive;
- no tracking, no telemetry, no accounts;
- everything works with no internet; going online happens only when the
  reader asks, for example to download a module;
- the places someone has read are kept in memory only, never written to
  disk;
- planned: a portable edition that runs from a thumb drive without
  installing and leaves nothing on the computer, and later perhaps a
  private, bootable system in the spirit of Tails.

## 8. Runs on almost any hardware

Bible Nav should run on almost any computer: old and low-end machines,
the major desktop systems, and from a flash drive. So the app is kept
small and fast, and every dependency and feature is weighed against its
cost in size, memory and speed, measured rather than assumed.

## 9. The original languages, for every Bible student

Bible Nav gives Bible students without training in Hebrew or Greek tools
to learn from the original languages of the Bible: the dictionary form,
meaning and grammar of each word, and searches for every place a word is
used. So it avoids highly academic terms as much as possible, or explains
them, in plain words (such as "every form of this word"), making Bible Nav
easy to use for the everyday student of the Bible.

## 10. Beautiful, and a joy to use

Bible Nav should be beautiful: an elegant meeting of the historic and the
modern. The page carries the dignity of the early printed Bibles, while
the interface around it is clean, quiet and modern. Reading and study
should be a pleasure, even fun, so that people want to come back to the
Scriptures and explore them.

- The text is set with the care of a printed Bible: fine type, good
  spacing, versals and small capitals at chapter openings.
- The interface stays out of the way: flat, quiet, and with one colour,
  used sparingly.
- Using it should feel good: it answers quickly, scrolls smoothly, and
  rewards curiosity, with every word inviting a closer look.
- Beauty never comes at the cost of the other goals. Ornaments are drawn
  by the app and never added to the text (goal 3), and every font and
  flourish is weighed against size and speed (goal 8).

## 11. Open to AI assistants

We welcome AI assistants as a way into the Scriptures (agentic access).
Many people will soon ask an assistant to find, compare or explain a
passage, by text or by voice, and more and more operating systems are
built around them. When they do, the assistant should quote the real text
from a verified copy, not from memory, which often misquotes Scripture. So
Bible Nav lets assistants use what it does, through MCP, an open standard
for connecting applications to AI.

- **Anything a reader can do, an assistant can do too**, both without the
  window open (quick questions, gathering verses for a lesson) and by
  controlling the app itself, so readers who can't use a mouse or keyboard
  can read by voice.
- **Scripture is quoted, never invented.** Every passage an assistant
  receives is the exact text of a signed, verified module, with its
  reference, its module and version, and its licence, so its own words
  can't be mistaken for Scripture's.
- **It works offline.** With an assistant that runs on the computer
  itself, nothing leaves it. With an online assistant, what it reads goes
  to that company, and Bible Nav says so plainly.
- **Safe by design.** Assistants read; they can't change modules, download
  or delete anything. Controlling the app is off until the reader turns it
  on.
- **Free, like everything else** (goal 2).
- **The reading itself stays human.** Assistants handle the chores of
  study; reading and meditating on the Scriptures keeps its page
  (goal 10).
