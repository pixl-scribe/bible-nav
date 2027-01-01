<script lang="ts">
  import ModuleMessage from '$lib/components/modules/module-message.svelte';
  import { onMount, tick, untrack } from 'svelte';
  import { _ } from 'svelte-i18n';
  import BibleTextService, {
    type ScrollTarget,
  } from '$lib/services/reading/bible-text-service.svelte.js';
  import Paragraph from './paragraph.svelte';
  import Verse from './verse.svelte';
  import PaneHeader from '$lib/components/shared/pane-header.svelte';
  import FootnoteTooltip from './footnote-tooltip.svelte';
  import TipTooltip from '$lib/components/shared/tip-tooltip.svelte';
  import type { Beyond } from '$lib/model/search';
  import { strongNumbers } from '$lib/services/lexicon/lexicon-service';
  import { describeMorph } from '$lib/services/reading/morphology';
  import { glossOf } from '$lib/services/reading/word-gloss';
  import { moduleFolderService } from '$lib/services/modules/module-folder-service.svelte';
  import {
    appSettingsService,
    readingColumnWidth,
  } from '$lib/services/settings/app-settings-service.svelte';
  import {
    chapterOfSid,
    chapterVerses,
    firstVerseOf,
  } from '$lib/services/reading/chapter-text';

  /**
   * A reading pane: the search box and one text, scrolled through with the
   * mouse and the browser's own scroll bar. `service` is bound by the search
   * (search-view.svelte) so its parallel pane can read and steer this text.
   *
   * In chapters mode, chapters are loaded as the reader nears either end of
   * what's loaded: at least one each side of the chapter at the top, and
   * more until a full screen of text lies beyond the visible area each way
   * (so a run of short chapters, such as Psalm 117, still fills it).
   * Chapters more than two screens away, other than the current chapter's
   * neighbours, are dropped. When text comes or goes above the reading
   * point, the scroll position is corrected by its height, so the text
   * never jumps. The browser's own scroll anchoring is turned off
   * (`overflow-anchor: none`): older WebKitGTK lacks it, and newer versions
   * (2.54 has it) would correct the position a second time.
   */
  let {
    moduleId,
    // Assigned in onMount; the binding carries it to the parent, which ESLint
    // can't see.
    // eslint-disable-next-line no-useless-assignment
    service = $bindable(),
    showSearch = true,
    follows = false,
    startSid,
    selectorLabel,
    onModuleChange,
  }: {
    moduleId: string;
    service?: BibleTextService;
    /**
     * The main text, whose search is in the search bar above the panes: its
     * header shows the search's summary. A parallel text's shows its place.
     */
    showSearch?: boolean;
    /**
     * This text follows another (a parallel text): where the main text's
     * book isn't in this Bible, it waits with a note.
     */
    follows?: boolean;
    /** Where to start, such as the main text's verse for a parallel text. */
    startSid?: string;
    /** What the selector chooses for, such as "Bible for this search". */
    selectorLabel: string;
    /** The reader picked another module in the selector. */
    onModuleChange: (moduleId: string) => void;
  } = $props();

  let bibleTextService = $state<BibleTextService | undefined>();
  let summary = $state<HTMLElement | undefined>();
  /**
   * What a word search looks for, for the summary: in a Greek Bible each
   * term in words ("every form of λόγος", "exactly “λόγον”"), joined by
   * "and"; otherwise the words typed, in quotes.
   */
  const searchWords = $derived.by(() => {
    const terms = bibleTextService?.searchTerms;
    if (!terms) {
      const words = (bibleTextService?.wordSearch ?? '')
        .replace(/["\u201C\u201D]/g, '')
        .trim();
      return $_('search.quoted', { values: { words } });
    }
    return terms
      .map((term) => {
        switch (term.kind) {
          case 'every':
            return $_('search.term.every', {
              values: { lemmas: term.lemmas.join($_('search.term.or')) },
            });
          case 'exact':
            return $_('search.term.exact', { values: { word: term.typed } });
          case 'strong':
            return $_('search.term.strong', {
              values: { number: term.typed.toUpperCase() },
            });
          default:
            return $_('search.term.form', { values: { word: term.typed } });
        }
      })
      .join($_('search.term.and'));
  });
  const textMaxWidth = $derived(
    readingColumnWidth(appSettingsService.textWidth)
  );
  let scrollableElement = $state<HTMLElement | undefined>();

  /**
   * The note shown where the place's book isn't in this Bible: what the
   * Bible holds, and, for a parallel text, that it will follow along again.
   */
  const missingNote = $derived.by(() => {
    const svc = bibleTextService;
    const coverage = svc?.coverage;
    if (!svc?.missing || !coverage) return undefined;
    const values = {
      module: svc.moduleName,
      first: coverage.first,
      last: coverage.last,
    };
    return {
      text: $_(`text.missing.${coverage.testament}`, { values }),
      follow: $_(`text.missing.follow-${coverage.testament}`, { values }),
      go: $_('text.missing.go', { values: { chapter: coverage.firstChapter } }),
    };
  });

  /**
   * What the reader should know about a reference they typed: that the
   * book lacks the chapter or verse ("John 3 has 36 verses."), shown in
   * place of verses, or that a range was cut at the end of its chapter or
   * book, shown above them.
   */
  const referenceNote = $derived.by(() => {
    const svc = bibleTextService;
    const source = svc?.listSource;
    if (!svc || source?.kind !== 'ref') return undefined;
    const describe = (beyond: Beyond, key: 'no' | 'cut') => {
      const book = svc.books[beyond.book]?.toc2 ?? beyond.book;
      const inChapter = beyond.verse !== undefined;
      return $_(`text.reference.${key}-${inChapter ? 'verse' : 'chapter'}`, {
        values: {
          place: inChapter ? `${book} ${beyond.chapter}` : book,
          count: beyond.count,
        },
      });
    };
    if (source.missing) {
      return { missing: true, lines: [describe(source.missing, 'no')] };
    }
    if (source.shortened.length === 0) return undefined;
    return {
      missing: false,
      lines: source.shortened.map((beyond) => describe(beyond, 'cut')),
    };
  });

  /**
   * A word's tooltip. In a translation, the word and its Strong's number:
   * "beginning · H7225". In the Greek or Hebrew text, three lines: the
   * word; its dictionary form, number and, if Strong's is installed, the
   * words the KJV uses for it; its grammar in plain words.
   *
   *   ἐκήρυσσεν
   *   κηρύσσω (G2784) · preach(-er), proclaim, publish
   *   verb · imperfect active indicative · 3rd person singular
   */
  function wordTip(element: HTMLElement): string | undefined {
    const numbers = strongNumbers(element.dataset.strong ?? '');
    if (numbers.length === 0) return undefined;
    const number = numbers.join(' + ');
    const word = element.textContent?.trim() ?? '';
    const { lemma, morph } = element.dataset;
    if (!lemma && !morph) {
      return $_('lexicon.word-tip', { values: { word, number } });
    }
    const modules = moduleFolderService.status?.modules ?? [];
    const glosses = numbers.map((n) => glossOf(n, modules));
    const gloss = glosses.every((g) => g) ? glosses.join(' + ') : undefined;
    const lemmaText = lemma ? lemma.split(' ').join(' + ') : '';
    const lines = [
      word,
      gloss
        ? $_(lemma ? 'word.tip-lemma-gloss' : 'word.tip-number-gloss', {
            values: { lemma: lemmaText, number, gloss },
          })
        : lemma
          ? $_('word.tip-lemma', { values: { lemma: lemmaText, number } })
          : number,
    ];
    const grammar = morph && describeMorph(morph, $_);
    if (grammar) lines.push(grammar);
    return lines.join('\n');
  }

  onMount(() => {
    bibleTextService = new BibleTextService(
      untrack(() => moduleId),
      untrack(() => startSid),
      untrack(() => follows)
    );
    service = bibleTextService;
  });

  // A module picked in the selector: switch this text to it, keeping the
  // reader's place.
  $effect(() => {
    const id = moduleId;
    untrack(() => bibleTextService?.setModule(id));
  });

  /**
   * A verse's element in this pane. Each search keeps its own pane, so the
   * same verse can be on the page more than once: never look it up in the
   * whole document.
   */
  function findVerse(sid: string): HTMLElement | null {
    return (
      scrollableElement?.querySelector<HTMLElement>(
        `[data-sid="${CSS.escape(sid)}"]`
      ) ?? null
    );
  }

  function findChapter(chapterSid: string): HTMLElement | null {
    return (
      scrollableElement?.querySelector<HTMLElement>(
        `[data-chapter="${CSS.escape(chapterSid)}"]`
      ) ?? null
    );
  }

  /**
   * The verse at the top of the pane: the first verse that goes on past the
   * top line. A verse that ends on the top line counts as passed: in
   * paragraph grouping that line also starts the next verse, and going to a
   * verse puts its first line at the top, so both panes then name the same
   * verse. But a verse that both starts and ends on the top line is the one
   * at the top (Matthew 1:1 at the start of the TR, a short verse on one
   * line), unless the reader was just taken to the verse after it, which
   * starts on that line too. Every verse is marked with `data-sid` over its
   * whole text, in reading order, so a binary search finds it quickly.
   */
  function measureTop() {
    if (!scrollableElement || !bibleTextService) return;
    // Hidden, nothing has a place to measure.
    if (scrollableElement.clientHeight === 0) return;
    const line =
      parseFloat(getComputedStyle(scrollableElement).lineHeight) || 28;
    const top = scrollableElement.getBoundingClientRect().top + line + 4;
    const verses =
      scrollableElement.querySelectorAll<HTMLElement>('[data-sid]');
    let low = 0;
    let high = verses.length - 1;
    let index = -1;
    while (low <= high) {
      const middle = (low + high) >> 1;
      if (verses[middle].getBoundingClientRect().bottom > top) {
        index = middle;
        high = middle - 1;
      } else {
        low = middle + 1;
      }
    }
    let found = index >= 0 ? verses[index] : undefined;
    const before = index > 0 ? verses[index - 1] : undefined;
    if (
      found &&
      before &&
      found.dataset.sid !== placedSid &&
      before.getBoundingClientRect().top >=
        scrollableElement.getBoundingClientRect().top - 1
    ) {
      found = before;
    }
    const sid = found?.dataset.sid;
    if (found && sid) {
      const box = found.getBoundingClientRect();
      anchor = {
        sid,
        offset:
          (box.top - scrollableElement.getBoundingClientRect().top) /
          Math.max(box.height, 1),
      };
    }
    if (sid && bibleTextService.topSid !== sid) bibleTextService.topSid = sid;
  }

  /**
   * The verse the pane was last taken to (a search, the picker, keeping in
   * step), until the reader scrolls: it names the top while its first line
   * is there, though an earlier verse may start on that line too.
   */
  let placedSid: string | undefined;

  /**
   * The verse at the top and how far it's scrolled past the top edge, as a
   * fraction of its height (0 when it starts exactly at the top, -0.5 when
   * half of it is above). Kept so the same place can be shown again when
   * the lines wrap differently.
   */
  let anchor: { sid: string; offset: number } | undefined;

  /**
   * When the text gets narrower or wider (the parallel pane opens or closes,
   * the window is resized, the text width setting changes), its lines wrap
   * again and every verse changes height, so the same scroll position would
   * show other verses. Bring the verse at the top back to where it was.
   */
  function keepAnchor() {
    const pane = scrollableElement;
    if (!pane || !anchor || gliding || bibleTextService?.scrollTarget) return;
    const element = findVerse(anchor.sid);
    if (!element) return;
    const box = element.getBoundingClientRect();
    pane.scrollTop +=
      box.top - pane.getBoundingClientRect().top - anchor.offset * box.height;
  }

  // Watch the widths of the pane and of the reading column (which the text
  // width setting limits). Heights change whenever chapters load, so only
  // a change of width counts.
  let column = $state<HTMLElement | undefined>();
  $effect(() => {
    const elements = [scrollableElement, column].filter(
      (element): element is HTMLElement => !!element
    );
    if (elements.length === 0) return;
    const widths = new WeakMap<Element, number>();
    const observer = new ResizeObserver((entries) => {
      let changed = false;
      for (const entry of entries) {
        const width = entry.contentRect.width;
        const before = widths.get(entry.target);
        widths.set(entry.target, width);
        if (before !== undefined && before !== width) changed = true;
      }
      if (changed) keepAnchor();
    });
    for (const element of elements) observer.observe(element);
    return () => observer.disconnect();
  });

  /** Loads and drops chapters to keep a screen of text beyond each edge. */
  let maintaining = false;
  async function maintain() {
    const pane = scrollableElement;
    const svc = bibleTextService;
    if (maintaining || gliding || !pane || !svc || svc.scrollTarget) return;
    if (pane.clientHeight === 0) return;
    maintaining = true;
    try {
      if (svc.mode === 'list') {
        // A list can start anywhere, so it grows both ways, like chapters.
        for (let step = 0; step < 4; step++) {
          const screen = pane.clientHeight;
          const below = pane.scrollHeight - pane.scrollTop - screen;
          if (below < screen && (await svc.extendList(1))) {
            await tick();
            continue;
          }
          if (pane.scrollTop < screen) {
            const before = pane.scrollHeight;
            if (await svc.extendList(-1)) {
              await tick();
              pane.scrollTop += pane.scrollHeight - before;
              continue;
            }
          }
          break;
        }
        await trimList();
        return;
      }
      if (svc.mode !== 'chapters' || svc.chapters.length === 0) return;
      // Fill: at least one chapter each side of the current one, and a
      // screen of text beyond the visible area each way. A few chapters at
      // most per pass; scrolling calls again.
      for (let step = 0; step < 6; step++) {
        const screen = pane.clientHeight;
        const below = pane.scrollHeight - pane.scrollTop - screen;
        const current = svc.chapters.findIndex(
          (c) => c.sid === currentChapter()
        );
        const needAfter =
          below < screen ||
          (current >= 0 && current === svc.chapters.length - 1);
        const needBefore = pane.scrollTop < screen || current === 0;
        if (needAfter) {
          if (await svc.extend(1)) {
            await tick();
            continue;
          }
        }
        if (needBefore) {
          const before = pane.scrollHeight;
          if (await svc.extend(-1)) {
            await tick();
            pane.scrollTop += pane.scrollHeight - before;
            continue;
          }
        }
        break;
      }
      await trim();
    } finally {
      maintaining = false;
    }
  }

  function currentChapter(): string | undefined {
    const sid = bibleTextService?.topSid;
    return sid ? chapterOfSid(sid) : undefined;
  }

  /** Drops chapters more than two screens away, keeping the neighbours. */
  async function trim() {
    const pane = scrollableElement;
    const svc = bibleTextService;
    if (!pane || !svc) return;
    const current = svc.chapters.findIndex((c) => c.sid === currentChapter());
    if (current < 0) return;
    const area = pane.getBoundingClientRect();
    const reach = pane.clientHeight * 2;

    let front = 0;
    for (let i = 0; i < current - 1; i++) {
      const element = findChapter(svc.chapters[i].sid);
      if (
        !element ||
        element.getBoundingClientRect().bottom > area.top - reach
      ) {
        break;
      }
      front = i + 1;
    }
    let back = 0;
    for (let i = svc.chapters.length - 1; i > current + 1; i--) {
      const element = findChapter(svc.chapters[i].sid);
      if (
        !element ||
        element.getBoundingClientRect().top < area.bottom + reach
      ) {
        break;
      }
      back++;
    }
    if (front > 0) {
      const before = pane.scrollHeight;
      const top = pane.scrollTop;
      svc.drop(front, true);
      await tick();
      // From the position before the drop, not the one after: with little
      // text below (Psalms' short chapters), the page got shorter than the
      // old position and the browser pulled it back first, so subtracting
      // from that jumped the text back (2026-12-31).
      pane.scrollTop = top - (before - pane.scrollHeight);
    }
    if (back > 0) svc.drop(back, false);
  }

  /**
   * Drops list verses more than two screens away, a page or so at a time,
   * so a long scroll through a big search doesn't keep thousands of verses
   * on the page.
   */
  async function trimList() {
    const pane = scrollableElement;
    const svc = bibleTextService;
    if (!pane || !svc || svc.listVerses.length <= 3 * dropBatch) return;
    const area = pane.getBoundingClientRect();
    const reach = pane.clientHeight * 2;
    const verses = svc.listVerses;
    let front = 0;
    while (front < verses.length) {
      const element = findVerse(verses[front].sid);
      if (
        !element ||
        element.getBoundingClientRect().bottom > area.top - reach
      ) {
        break;
      }
      front++;
    }
    let back = 0;
    while (back < verses.length - front) {
      const element = findVerse(verses[verses.length - 1 - back].sid);
      if (
        !element ||
        element.getBoundingClientRect().top < area.bottom + reach
      ) {
        break;
      }
      back++;
    }
    if (front >= dropBatch) {
      const before = pane.scrollHeight;
      const top = pane.scrollTop;
      svc.dropList(front, true);
      await tick();
      // From the position before the drop: see trim.
      pane.scrollTop = top - (before - pane.scrollHeight);
    }
    if (back >= dropBatch) svc.dropList(back, false);
  }
  /** List verses dropped at once, at least: dropping is a page change. */
  const dropBatch = 50;

  let framePending = false;
  function onScroll() {
    if (framePending) return;
    framePending = true;
    requestAnimationFrame(() => {
      framePending = false;
      measureTop();
      maintain();
    });
  }

  /**
   * A smooth scroll (a Notes heading) is under way. Setting the scroll
   * position stops a smooth scroll where it is, so chapters aren't loaded
   * or dropped (which corrects the position) until it ends: when the
   * browser says so (`scrollend`), when the reader scrolls themselves, or
   * after a second and a half at most.
   */
  let gliding = false;
  let glideTimer: ReturnType<typeof setTimeout> | undefined;
  function glide() {
    gliding = true;
    clearTimeout(glideTimer);
    glideTimer = setTimeout(endGlide, 1500);
  }
  function endGlide() {
    if (!gliding) return;
    gliding = false;
    clearTimeout(glideTimer);
    measureTop();
    maintain();
  }

  // The reader's own scrolling (wheel or touchpad, touch, keys, or a press
  // on the scroll bar) makes this text the one its partner follows. Scrolls
  // made by the code don't, so the two panes can't steer each other in turn.
  const leadEvents = ['wheel', 'touchstart', 'keydown', 'pointerdown'];
  function onLead() {
    placedSid = undefined;
    bibleTextService?.lead();
    // The reader's own scrolling takes over from a smooth scroll.
    endGlide();
  }

  $effect(() => {
    const pane = scrollableElement;
    if (!pane) return;
    pane.addEventListener('scroll', onScroll, { passive: true });
    pane.addEventListener('scrollend', endGlide);
    for (const name of leadEvents) {
      pane.addEventListener(name, onLead, { passive: true });
    }
    return () => {
      pane.removeEventListener('scroll', onScroll);
      pane.removeEventListener('scrollend', endGlide);
      for (const name of leadEvents) pane.removeEventListener(name, onLead);
    };
  });

  /**
   * Bring a verse to the top once its text is drawn. The first verse of a
   * chapter brings the chapter's start, so a Psalm title above it shows. A
   * smooth target glides to the verse and centres it (a Notes tab heading).
   *
   * A verse can only reach the top if a screen of text follows it, so for
   * a verse near the end of a short chapter (Hosea 4:12 of 19) the chapters
   * after it are loaded first; otherwise the pane would stop short and show
   * an earlier verse at the top.
   */
  let placing: ScrollTarget | undefined;
  $effect(() => {
    const target = bibleTextService?.scrollTarget;
    if (!target) return;
    void bibleTextService?.chapters;
    void bibleTextService?.listVerses;
    untrack(async () => {
      await tick();
      const pane = scrollableElement;
      const svc = bibleTextService;
      if (!pane || !svc || svc.scrollTarget !== target) return;
      // A hidden pane (a parallel tab not shown) can't scroll: leave it.
      if (pane.clientHeight === 0) return;
      // Loading room below redraws the chapters and runs this again: let
      // the first run finish placing this target.
      if (placing === target) return;
      const isFirst =
        svc.mode === 'chapters' &&
        target.sid === firstVerseOf(chapterOfSid(target.sid));
      const element =
        (isFirst ? findChapter(chapterOfSid(target.sid)) : null) ??
        findVerse(target.sid);
      if (!element) return;
      placing = target;
      try {
        await makeRoomBelow(pane, svc, element);
      } finally {
        placing = undefined;
      }
      if (svc.scrollTarget !== target) return;
      svc.scrollTarget = undefined;
      placedSid = target.sid;
      if (target.smooth) {
        // A chapter's start goes to the top: centring a whole chapter
        // would show its middle instead of verse 1.
        glide();
        element.scrollIntoView({
          behavior: 'smooth',
          block: isFirst ? 'start' : 'center',
        });
      } else {
        pane.scrollTop +=
          element.getBoundingClientRect().top -
          pane.getBoundingClientRect().top;
      }
      measureTop();
      await maintain();
      measureTop();
    });
  });

  /**
   * Loads chapters after the last one until a screen of text follows
   * `element`'s top, so it can be scrolled to the top of the pane. Stops at
   * the end of the module (the last verses of Revelation simply can't).
   */
  async function makeRoomBelow(
    pane: HTMLElement,
    svc: BibleTextService,
    element: HTMLElement
  ) {
    for (let step = 0; step < 6; step++) {
      const fromTop =
        element.getBoundingClientRect().top -
        pane.getBoundingClientRect().top +
        pane.scrollTop;
      if (pane.scrollHeight - fromTop >= pane.clientHeight) return;
      const grew =
        svc.mode === 'chapters' ? await svc.extend(1) : await svc.extendList(1);
      if (!grew) return;
      await tick();
    }
  }

  // Switching grouping keeps the verse at the top.
  $effect(() => {
    void appSettingsService.groupingMode;
    untrack(() => {
      const sid = bibleTextService?.topSid;
      if (sid && bibleTextService) bibleTextService.scrollTarget = { sid };
    });
  });
</script>

<section
  data-module={moduleId}
  data-follows={follows || undefined}
  aria-label={$_('bible-text.main-text')}
  class="flex min-w-0 flex-1 basis-0 flex-col bg-base-100"
>
  <PaneHeader
    {bibleTextService}
    {selectorLabel}
    onSelectModule={onModuleChange}
  >
    {#if showSearch && bibleTextService?.wordSearch !== undefined}
      <!-- A word search's summary: how many verses, in how many books. -->
      <div class="min-w-0 truncate" aria-live="polite" bind:this={summary}>
        {#if bibleTextService.loading && bibleTextService.listTotal === 0}
          {$_('search.searching')}
        {:else if bibleTextService.listTotal === 0}
          {$_('search.none', { values: { words: searchWords } })}
        {:else}
          <span
            data-tip={bibleTextService.searchTerms
              ? undefined
              : $_('search.forms')}
          >
            {$_('search.summary', {
              values: {
                count: bibleTextService.listTotal,
                words: searchWords,
                books: bibleTextService.hits?.byBook.size ?? 0,
              },
            })}
          </span>
        {/if}
      </div>
      <TipTooltip root={summary} placement="bottom" />
    {:else if !showSearch}
      <!-- A parallel text follows the main text: its place is shown only. -->
      <div class="ms-auto shrink-0">{bibleTextService?.referenceLabel}</div>
    {/if}
  </PaneHeader>
  {#if bibleTextService?.loadError}
    <div role="alert" class="alert alert-error m-2 whitespace-normal">
      <ModuleMessage error={bibleTextService.loadError} />
    </div>
  {/if}
  <div class="flex min-h-0 w-full flex-1 ps-4 py-2.5">
    <div
      class="reading-scroll h-full flex-1 overflow-y-auto overflow-x-hidden pe-4 pb-8 reading-text"
      lang={bibleTextService?.languageCode || undefined}
      bind:this={scrollableElement}
    >
      <!-- The reading column: centered, at most the chosen text width. -->
      <div
        class="mx-auto flex flex-col"
        style:max-width={textMaxWidth}
        bind:this={column}
      >
        {#if bibleTextService?.mode === 'chapters'}
          {#each bibleTextService.chapters as chapter (chapter.sid)}
            {@const titleLines = bibleTextService.bookTitleLines(chapter.sid)}
            <div data-chapter={chapter.sid}>
              {#if titleLines.length > 0}
                <!-- A book's printed title, once, where it begins. -->
                <h2 class="book-title">
                  {#each titleLines as line, i (i)}<span>{line}</span>{/each}
                </h2>
              {/if}
              <!-- The chapter's label, above its title or first verse, in
                   either grouping. -->
              <p class="chapter-label">
                {bibleTextService.formatChapterFromSid(chapter.sid)}
              </p>
              {#if bibleTextService.groupingMode === 'paragraph'}
                {#each chapter.paragraphs as paragraph (paragraph.id)}
                  <Paragraph {paragraph} {bibleTextService} />
                {/each}
              {:else}
                {#each chapterVerses(chapter) as verse (verse.sid)}
                  <Verse {verse} {bibleTextService} />
                {/each}
              {/if}
            </div>
          {/each}
        {:else if bibleTextService?.mode === 'list'}
          {#if referenceNote?.missing}
            <!-- A chapter or verse the book lacks ("John 3:40"). -->
            <p
              role="status"
              class="mx-auto my-16 max-w-prose px-4 text-center font-sans text-base text-base-content/80"
            >
              {referenceNote.lines[0]}
            </p>
          {:else if referenceNote}
            <!-- A range cut at the end of its chapter or book. -->
            <div
              role="status"
              class="mt-3 mb-1 font-sans text-sm text-[var(--bn-muted)]"
            >
              {#each referenceNote.lines as line, i (i)}<p>{line}</p>{/each}
            </div>
          {/if}
          {#each bibleTextService.listVerses as verse (verse.sid)}
            <Verse {verse} {bibleTextService} />
          {/each}
        {/if}
        {#if missingNote && !bibleTextService?.loading}
          <!-- The place's book isn't in this Bible (Genesis in the TR). -->
          <div
            role="status"
            class="mx-auto my-16 flex max-w-prose font-sans flex-col items-center gap-3 px-4 text-center text-base text-base-content/80"
          >
            <p>{missingNote.text}</p>
            {#if follows}
              <p class="text-sm text-base-content/60">{missingNote.follow}</p>
            {:else}
              <button
                type="button"
                class="btn btn-sm btn-primary btn-soft"
                onclick={() => bibleTextService?.goToFirst()}
              >
                {missingNote.go}
              </button>
            {/if}
          </div>
        {/if}
      </div>
    </div>
    <!-- The pane's one shared footnote tooltip, kept inside the pane. -->
    <FootnoteTooltip pane={scrollableElement} />
    <!-- One for verse labels in a list: "Show in context". -->
    <TipTooltip
      root={scrollableElement}
      boundary={scrollableElement}
      selector="button[data-context]"
    />
    <!-- And one for words with a Strong's number: "beginning · H7225". -->
    <TipTooltip
      root={scrollableElement}
      boundary={scrollableElement}
      selector="span.word[data-strong]"
      textOf={wordTip}
    />
  </div>
</section>

<style>
  /* The browser's own scroll bar, in the theme's colours: a thin rounded
     thumb in the text colour, faint, on a clear track. */
  .reading-scroll {
    /* The scroll position is corrected by hand when chapters come or go
       above the reading point; the browser mustn't correct it too. */
    overflow-anchor: none;
    scrollbar-width: thin;
    scrollbar-color: color-mix(
        in oklab,
        var(--color-base-content) 35%,
        transparent
      )
      transparent;
  }
  .reading-scroll::-webkit-scrollbar {
    width: 10px;
  }
  .reading-scroll::-webkit-scrollbar-track {
    background: transparent;
  }
  .reading-scroll::-webkit-scrollbar-thumb {
    border: 2px solid transparent;
    border-radius: 999px;
    background-clip: padding-box;
    background-color: color-mix(
      in oklab,
      var(--color-base-content) 30%,
      transparent
    );
  }
  .reading-scroll::-webkit-scrollbar-thumb:hover {
    background-color: color-mix(
      in oklab,
      var(--color-base-content) 50%,
      transparent
    );
  }
</style>
