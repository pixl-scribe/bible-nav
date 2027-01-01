<script lang="ts">
  /**
   * The reference picker: a full-window "Go to" dialog with three columns,
   * books (the module's short names, Old Testament then New), the chosen
   * book's chapters, and the chosen chapter's verses. It opens with the
   * reader's place already chosen in all three, for context.
   *
   * - A click on a book or chapter chooses it; a click on a verse goes
   *   there. A double-click on a chapter goes to its verse 1, and on a book
   *   to its 1:1.
   * - Enter chooses and moves on: on a book it chooses the book and moves
   *   to its chapter 1, on a chapter to its verse 1, and on a verse it goes
   *   there. So Enter, Enter, Enter from a book reaches its 1:1, and the
   *   keyboard needs no double-click.
   * - Each column is one Tab stop (a roving tab stop); the arrow keys move
   *   within it, by position on screen, so they work with any number of
   *   columns. Typing letters jumps to a book ("ro" for Romans, "1c" for
   *   1 Chronicles); typing digits in the chapter or verse column jumps to
   *   that number.
   * - Chapters and verses sit in rows of ten, with a little more room after
   *   the fifth, so rows start at 1, 11, 21...
   *
   * In a narrow window (under 900px, the app's one narrow breakpoint, which
   * leaves the three columns room for every book name and "150") the
   * picker fills the window and shows
   * one step at a time: books, then the chosen book's chapters, then the
   * chapter's verses, with a back button beside the heading. A click on a
   * book or chapter moves on to the next step; a double-click still goes to
   * the start of the book or chapter. Backspace goes back a step.
   *
   * There's no search box here on purpose: references are typed in the
   * main search box, so the app teaches one way to type them.
   */
  import { ChevronLeft, X } from '@lucide/svelte';
  import { tick } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { narrowWindow } from '$lib/services/app/narrow-window.svelte';
  import { _ } from 'svelte-i18n';
  import type BibleTextService from '$lib/services/reading/bible-text-service.svelte';
  import { recentPlaces } from '$lib/services/search/recent-places.svelte';
  import TipTooltip from '$lib/components/shared/tip-tooltip.svelte';

  let { service }: { service: BibleTextService } = $props();

  type Column = 'book' | 'chapter' | 'verse';
  interface Place {
    book: string;
    chapter: number;
    verse: number;
  }

  /** One step at a time in a narrow window (narrow-window.svelte.ts). */
  const narrow = $derived(narrowWindow.current);
  /** Too short for Recent beside the books, one step at a time. */
  const shortWindow = new MediaQuery('height < 480px', false);
  /** How long two clicks may be apart to count as a double-click. */
  const DOUBLE_CLICK_MS = 500;

  let dialog = $state<HTMLDialogElement>();
  /** The step shown in a narrow window. */
  let step = $state<Column>('book');
  let box = $state<HTMLElement>();
  /** Where the reader is: outlined in each column. */
  let here = $state<Place>({ book: '', chapter: 0, verse: 0 });
  /** The book and chapter chosen: the ones whose chapters and verses show. */
  let book = $state('');
  let chapter = $state(1);
  /** The cell in each column that Tab lands on. */
  let stops = $state<Record<Column, string>>({
    book: '',
    chapter: '1',
    verse: '1',
  });

  const books = $derived(
    service.outline.map((outline) => {
      const info = service.books[outline.code];
      return {
        code: outline.code,
        verses: outline.verses,
        short: info?.toc3 || outline.code,
        name: info?.toc2 || outline.code,
        newTestament: info?.testamentCode === 'NT',
      };
    })
  );
  const oldTestament = $derived(books.filter((b) => !b.newTestament));
  const newTestament = $derived(books.filter((b) => b.newTestament));
  const chosen = $derived(books.find((b) => b.code === book));
  const bookName = $derived(chosen?.name ?? '');
  const chapters = $derived(numbers(chosen?.verses.length ?? 0));
  const verses = $derived(numbers(chosen?.verses[chapter - 1] ?? 0));
  /** A book with one chapter skips the chapter step in a narrow window. */
  const oneChapter = $derived(chapters.length === 1);
  const hereSid = $derived(`${here.book} ${here.chapter}:${here.verse}`);
  /**
   * While a list is shown (a word search or a reference list), the picker
   * goes to its verses only: books and chapters show how many of their
   * verses are listed, and places with none are dimmed and can't be picked.
   */
  const hits = $derived(service.hits);
  // Recent places would leave the list, so they're left out while one is
  // shown.
  const recent = $derived(
    hits
      ? []
      : recentPlaces.places.filter(
          (sid) => sid !== hereSid && service.books[sid.split(' ')[0]]
        )
  );

  function bookCount(code: string): number {
    return hits?.byBook.get(code) ?? 0;
  }

  function chapterCount(n: number): number {
    return hits?.byChapter.get(`${book} ${n}`) ?? 0;
  }

  /** Whether a cell can be picked: anything, unless a list is shown. */
  function pickable(column: Column, key: string): boolean {
    if (!hits) return true;
    if (column === 'book') return bookCount(key) > 0;
    if (column === 'chapter') return chapterCount(Number(key)) > 0;
    return hits.verses.has(`${book} ${chapter}:${key}`);
  }

  /** The first chapter of a book to show: its first listed one, or 1. */
  function firstChapter(code: string): number {
    const first = hits?.firstInBook.get(code);
    return first ? parse(first).chapter : 1;
  }

  /** The first verse of a chapter to land on: its first listed one, or 1. */
  function firstVerse(code: string, n: number): number {
    if (!hits) return 1;
    const count = books.find((b) => b.code === code)?.verses[n - 1] ?? 0;
    for (let v = 1; v <= count; v++) {
      if (hits.verses.has(`${code} ${n}:${v}`)) return v;
    }
    return 1;
  }

  function numbers(count: number): number[] {
    return Array.from({ length: count }, (_, i) => i + 1);
  }

  function parse(sid: string): Place {
    const [code, reference = ''] = sid.split(' ');
    const [c, v] = reference.split(':').map(Number);
    return { book: code, chapter: c || 1, verse: v || 1 };
  }

  /** Opens the picker at the reader's place, with the book focused. */
  export async function open() {
    if (!dialog || dialog.open) return;
    here = parse(service.topSid ?? service.browseSid);
    book = here.book;
    chapter = here.chapter;
    stops = {
      book: here.book,
      chapter: String(here.chapter),
      verse: String(here.verse),
    };
    step = 'book';
    lastStep = undefined;
    dialog.showModal();
    await tick();
    for (const column of ['chapter', 'verse'] as const) {
      cell(column, stops[column])?.scrollIntoView({ block: 'nearest' });
    }
    cell('book', here.book)?.focus();
  }

  function cell(column: Column, key: string): HTMLButtonElement | null {
    return (
      dialog?.querySelector<HTMLButtonElement>(
        `[data-column="${column}"] [data-key="${CSS.escape(key)}"]`
      ) ?? null
    );
  }

  function chooseBook(code: string) {
    if (!pickable('book', code)) return;
    const n = firstChapter(code);
    book = code;
    chapter = n;
    stops = {
      book: code,
      chapter: String(n),
      verse: String(firstVerse(code, n)),
    };
  }

  function chooseChapter(n: number) {
    if (!pickable('chapter', String(n))) return;
    chapter = n;
    stops = {
      ...stops,
      chapter: String(n),
      verse: String(firstVerse(book, n)),
    };
  }

  /**
   * Goes to a verse: within the list while one is shown, otherwise to read
   * chapters from there.
   */
  function go(sid: string) {
    dialog?.close();
    if (hits) service.goToListSid(sid);
    else service.goTo(sid);
  }

  /** Shows a step (narrow windows), focusing its chosen cell. */
  async function showStep(next: Column) {
    step = next;
    await tick();
    const target = cell(next, stops[next]);
    target?.scrollIntoView({ block: 'nearest' });
    target?.focus();
  }

  /** Back a step: verses to chapters (or books), chapters to books. */
  function back() {
    showStep(step === 'verse' && !oneChapter ? 'chapter' : 'book');
  }

  /**
   * In a narrow window the first click of a double-click moves on to the
   * next step, so the second lands on whatever is there now. The click
   * that moved on is remembered, and a second click soon after, in the
   * same spot, is taken as a double-click on it (onBoxClickCapture).
   */
  let lastStep:
    | { column: Column; key: string; x: number; y: number; time: number }
    | undefined;

  function remember(event: MouseEvent, column: Column, key: string) {
    // detail is 0 for a click from the keyboard (Space).
    lastStep =
      event.detail > 0
        ? {
            column,
            key,
            x: event.clientX,
            y: event.clientY,
            time: event.timeStamp,
          }
        : undefined;
  }

  function onBoxClickCapture(event: MouseEvent) {
    const last = lastStep;
    if (!last) return;
    lastStep = undefined;
    if (
      event.detail > 0 &&
      event.timeStamp - last.time < DOUBLE_CLICK_MS &&
      Math.abs(event.clientX - last.x) < 6 &&
      Math.abs(event.clientY - last.y) < 6
    ) {
      event.preventDefault();
      event.stopPropagation();
      activate(last.column, last.key);
    }
  }

  function clickBook(event: MouseEvent, code: string) {
    if (!pickable('book', code)) return;
    chooseBook(code);
    if (!narrow) return;
    remember(event, 'book', code);
    showStep(oneChapter ? 'verse' : 'chapter');
  }

  function clickChapter(event: MouseEvent, n: number) {
    if (!pickable('chapter', String(n))) return;
    chooseChapter(n);
    if (!narrow) return;
    remember(event, 'chapter', String(n));
    showStep('verse');
  }

  /** A double-click: in a narrow window clicks handle it instead. */
  function doubleClick(column: Column, key: string) {
    if (!narrow) activate(column, key);
  }

  /**
   * Enter: choose a book or chapter and move to the next column, at its
   * first chapter or verse; on a verse, go there.
   */
  async function enter(column: Column, key: string) {
    if (!pickable(column, key)) return;
    if (column === 'book') {
      chooseBook(key);
      if (narrow) return showStep(oneChapter ? 'verse' : 'chapter');
      await tick();
      cell('chapter', stops.chapter)?.focus();
    } else if (column === 'chapter') {
      chooseChapter(Number(key));
      if (narrow) return showStep('verse');
      await tick();
      cell('verse', stops.verse)?.focus();
    } else {
      go(`${book} ${chapter}:${key}`);
    }
  }

  /**
   * A double-click: go to the start of a book or chapter, or, while a list
   * is shown, to its first listed verse there.
   */
  function activate(column: Column, key: string) {
    if (!pickable(column, key)) return;
    if (column === 'book') {
      go(hits?.firstInBook.get(key) ?? `${key} 1:1`);
    } else if (column === 'chapter') {
      go(`${book} ${key}:${firstVerse(book, Number(key))}`);
    } else {
      go(`${book} ${chapter}:${key}`);
    }
  }

  /**
   * The nearest cell in the next row up (-1) or down (1), by position on
   * screen, so it works across the Old and New Testament grids too.
   */
  function vertical(
    cells: HTMLElement[],
    from: HTMLElement,
    direction: 1 | -1
  ) {
    const start = from.getBoundingClientRect();
    const centre = start.left + start.width / 2;
    let best: HTMLElement | undefined;
    let bestRow = Infinity;
    let bestOffset = Infinity;
    for (const candidate of cells) {
      const box = candidate.getBoundingClientRect();
      const row = (box.top - start.top) * direction;
      if (row <= 1) continue;
      const offset = Math.abs(box.left + box.width / 2 - centre);
      if (
        row < bestRow - 1 ||
        (Math.abs(row - bestRow) <= 1 && offset < bestOffset)
      ) {
        best = candidate;
        bestRow = row;
        bestOffset = offset;
      }
    }
    return best;
  }

  function onColumnKey(event: KeyboardEvent, column: Column) {
    const area = event.currentTarget as HTMLElement;
    // Dimmed cells are skipped: there's nothing listed there to go to.
    const cells = [
      ...area.querySelectorAll<HTMLElement>(
        'button[data-key]:not([aria-disabled="true"])'
      ),
    ];
    const current = document.activeElement as HTMLElement;
    const index = cells.indexOf(current);
    if (index < 0) return;
    const rtl = getComputedStyle(area).direction === 'rtl';
    let target: HTMLElement | undefined;
    switch (event.key) {
      case 'ArrowRight':
        target = cells[index + (rtl ? -1 : 1)];
        break;
      case 'ArrowLeft':
        target = cells[index + (rtl ? 1 : -1)];
        break;
      case 'ArrowDown':
        target = vertical(cells, current, 1);
        break;
      case 'ArrowUp':
        target = vertical(cells, current, -1);
        break;
      case 'Home':
        target = cells[0];
        break;
      case 'End':
        target = cells[cells.length - 1];
        break;
      case 'Enter':
        event.preventDefault();
        enter(column, current.dataset.key ?? '');
        return;
      default:
        return;
    }
    event.preventDefault();
    target?.focus();
  }

  // Remember where focus is in a column, so Tab comes back to it.
  // The choice follows focus: moving to a book or chapter with the arrow
  // keys (or typing its name or number) chooses it, so the next column
  // shows its chapters or verses and the chosen border moves with focus
  // (maintainer, 2026-12-31). Moving on to the next step stays Enter's.
  function onColumnFocus(event: FocusEvent, column: Column) {
    const key = (event.target as HTMLElement).dataset?.key;
    if (!key) return;
    if (column === 'book' && key !== book) chooseBook(key);
    else if (column === 'chapter' && key !== String(chapter)) {
      chooseChapter(Number(key));
    }
    stops = { ...stops, [column]: key };
  }

  // Typing jumps: letters to a book, digits to a chapter or verse.
  let typed = '';
  let typedAt = 0;
  function onDialogKey(event: KeyboardEvent) {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    if (event.key === 'Backspace' && narrow && step !== 'book') {
      event.preventDefault();
      back();
      return;
    }
    if (event.key.length !== 1 || event.key === ' ') return;
    const now = performance.now();
    const key = event.key.toLowerCase();
    typed = now - typedAt < 900 ? typed + key : key;
    typedAt = now;
    const column = (document.activeElement as HTMLElement | null)
      ?.closest('[data-column]')
      ?.getAttribute('data-column');
    if ((column === 'chapter' || column === 'verse') && /^\d+$/.test(typed)) {
      event.preventDefault();
      cell(column, String(Number(typed)))?.focus();
      return;
    }
    const flat = (text: string) => text.toLowerCase().replace(/\s+/g, '');
    const match = books.find(
      (b) =>
        pickable('book', b.code) &&
        (flat(b.name).startsWith(typed) || flat(b.short).startsWith(typed))
    );
    if (!match) return;
    event.preventDefault();
    chooseBook(match.code);
    if (narrow) step = 'book';
    tick().then(() => cell('book', match.code)?.focus());
  }

  /**
   * The grid column for number `n` in rows of ten: columns 1-5, then a
   * narrow spacer column (6), then 7-11. A spacer column rather than a
   * margin keeps every cell the same width.
   */
  function tensColumn(n: number): string {
    const place = (n - 1) % 10;
    return String(place < 5 ? place + 1 : place + 2);
  }

  /**
   * Whether a grid of chapters or verses holds numbers over 99 (Psalms,
   * Psalm 119) in the three columns, where its cells are only about 20px
   * wide. Such a grid has narrower gaps, and its numbers over 99 a smaller
   * size, so "150" fits its cell.
   */
  function crowded(count: number): boolean {
    return !narrow && count > 99;
  }

  /** The text size for number `n` in a grid of `count`. */
  function numberSize(n: number, count: number): string {
    return crowded(count) && n > 99
      ? 'text-[0.6875rem] tracking-tight'
      : 'text-sm';
  }

  /** The gaps of a grid of `count` chapters or verses. */
  function numbersGap(count: number): string {
    return crowded(count) ? 'gap-x-0.5 gap-y-1' : 'gap-1';
  }

  /**
   * A cell's look (maintainer, 2026-12-31). The reader's place is tinted;
   * the book and chapter chosen have a primary border, 2px inside the cell
   * and never a fill; keyboard focus is the app's own ring, also inside.
   */
  function cellClass(
    chosen: boolean,
    isHere: boolean,
    enabled = true,
    height = 'h-8',
    size = 'text-sm'
  ) {
    return [
      'flex min-w-0 flex-col overflow-hidden rounded-field border px-0 tabular-nums',
      height,
      size,
      !enabled
        ? 'cursor-default border-transparent bg-transparent text-base-content/30'
        : [
            isHere
              ? 'bg-primary/15'
              : 'bg-base-content/5 hover:bg-base-content/10',
            chosen
              ? 'border-primary shadow-[inset_0_0_0_1px_var(--color-primary)]'
              : isHere
                ? 'border-primary/70'
                : 'border-rule',
          ],
    ];
  }

  /** A listed place's count, in a band across the bottom of its cell. */
  const bandClass =
    'flex flex-1 items-center justify-center border-t border-primary/35 bg-primary/20 text-[0.6875rem] leading-none font-bold text-primary';
</script>

{#snippet bookGrid(list: typeof books)}
  <!-- As many books to a row as fit while one step is shown at a time. -->
  <div
    class={[
      'grid gap-1.5',
      narrow
        ? 'grid-cols-[repeat(auto-fill,minmax(3.25rem,1fr))]'
        : 'grid-cols-8',
    ]}
  >
    {#each list as b (b.code)}
      {@const count = bookCount(b.code)}
      {@const enabled = pickable('book', b.code)}
      <button
        type="button"
        data-key={b.code}
        tabindex={stops.book === b.code ? 0 : -1}
        class={cellClass(
          b.code === book,
          b.code === here.book,
          enabled,
          hits ? 'h-11' : 'h-8'
        )}
        data-tip={!hits
          ? b.name
          : count
            ? $_('picker.book-hits', { values: { name: b.name, count } })
            : $_('picker.book-none', { values: { name: b.name } })}
        aria-label={b.name}
        aria-pressed={b.code === book}
        aria-disabled={!enabled}
        aria-current={b.code === here.book ? 'location' : undefined}
        onclick={(event) => clickBook(event, b.code)}
        ondblclick={() => doubleClick('book', b.code)}
        ><span class="flex flex-[2] items-center justify-center">{b.short}</span
        >{#if count}<span class={bandClass}>{count}</span>{/if}</button
      >
    {/each}
  </div>
{/snippet}

{#snippet backButton()}
  <button
    type="button"
    class="btn btn-square btn-ghost -ms-2 shrink-0"
    aria-label={step === 'verse' && !oneChapter
      ? $_('picker.back-chapters')
      : $_('picker.back-books')}
    data-tip={step === 'verse' && !oneChapter
      ? $_('picker.back-chapters')
      : $_('picker.back-books')}
    onclick={back}
  >
    <ChevronLeft size={22} class="rtl:-scale-x-100" />
  </button>
{/snippet}

<!-- The same flat frame as Settings, Modules and About: a border, a ruled
     header with a square close button, over a light backdrop. -->
<dialog
  bind:this={dialog}
  class="modal bg-black/25"
  aria-labelledby="picker-title"
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    bind:this={box}
    class="modal-box flex h-[calc(100dvh-3rem)] max-h-none w-[calc(100vw-3rem)] max-w-none flex-col gap-0 overflow-hidden border border-rule p-0 text-base text-base-content shadow-none max-narrow:h-dvh max-narrow:w-screen max-narrow:border-0"
    onkeydown={onDialogKey}
    onclickcapture={onBoxClickCapture}
  >
    <div
      class="flex h-13 shrink-0 items-center gap-3 border-b border-rule ps-5.5 pe-2"
    >
      <h2
        id="picker-title"
        class="text-lg font-semibold text-[var(--bn-strong)]"
      >
        {$_('picker.title')}
      </h2>
      <span class="min-w-0 truncate text-sm">
        {#if service.wordSearch !== undefined}
          {$_('picker.now-search', {
            values: {
              words: service.wordSearch.replace(/["\u201C\u201D]/g, ''),
              count: service.listTotal,
              place: service.formatRefFromSid(hereSid),
            },
          })}
        {:else if hits}
          {$_('picker.now-list', {
            values: {
              count: service.listTotal,
              place: service.formatRefFromSid(hereSid),
            },
          })}
        {:else}
          {$_('picker.now', {
            values: { place: service.formatRefFromSid(hereSid) },
          })}
        {/if}
      </span>
      <span class="flex-1"></span>
      <span class="hidden text-xs text-base-content/60 sm:inline">
        {$_('picker.keys')}
      </span>
      <form method="dialog">
        <button
          class="flex size-10 cursor-pointer items-center justify-center text-[var(--bn-muted)] hover:bg-base-300 hover:text-[var(--bn-strong)]"
          aria-label={$_('common.close')}
        >
          <X size={18} />
        </button>
      </form>
    </div>

    <!-- A grid, so Recent can sit below the books on screen but come after
         the verses in the page, and Tab moves from books to chapters to
         verses, then to Recent. -->
    <div
      class={[
        'grid min-h-0 flex-1 grid-rows-[minmax(0,1fr)_auto]',
        narrow
          ? 'grid-cols-[minmax(0,1fr)]'
          : 'grid-cols-[minmax(0,1fr)_auto_auto]',
      ]}
    >
      {#if !narrow || step === 'book'}
        <section
          aria-label={$_('picker.books')}
          class="col-start-1 row-start-1 flex min-h-0 min-w-0 flex-col"
        >
          <!-- Only the books scroll (if the window is short); Recent stays
             below them. -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            data-column="book"
            class="flex min-h-0 flex-1 flex-col gap-2 overflow-x-hidden overflow-y-auto p-4"
            onkeydown={(event) => onColumnKey(event, 'book')}
            onfocusin={(event) => onColumnFocus(event, 'book')}
          >
            <h3
              class="text-xs font-semibold tracking-wide text-base-content/60 uppercase"
            >
              {$_('picker.old-testament')}
            </h3>
            {@render bookGrid(oldTestament)}
            {#if newTestament.length > 0}
              <h3
                class="mt-2 text-xs font-semibold tracking-wide text-base-content/60 uppercase"
              >
                {$_('picker.new-testament')}
              </h3>
              {@render bookGrid(newTestament)}
            {/if}
          </div>
        </section>
      {/if}

      {#if !narrow || step === 'chapter'}
        <section
          aria-label={$_('picker.chapters')}
          class={[
            'row-span-2 row-start-1 flex min-h-0 flex-col gap-1 pt-4',
            narrow
              ? 'col-start-1 min-w-0'
              : 'col-start-2 w-[clamp(15rem,30vw,24rem)] border-s border-rule',
          ]}
        >
          <div class="flex items-center justify-between gap-2 px-4">
            {#if narrow}{@render backButton()}{/if}
            <h3 class="min-w-0 flex-1 truncate text-lg font-bold">
              {bookName}
            </h3>
            <span class="text-xs text-base-content/60"
              >{$_('picker.chapter')}</span
            >
          </div>
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            data-column="chapter"
            class={[
              // The grid scrolls the column's whole width, so its scroll bar is at
              // the column's edge; its padding leaves room for focus outlines.
              'grid min-h-0 grid-cols-[repeat(5,minmax(0,1fr))_0.25rem_repeat(5,minmax(0,1fr))] content-start overflow-y-auto px-4 pt-1 pb-4',
              numbersGap(chapters.length),
            ]}
            onkeydown={(event) => onColumnKey(event, 'chapter')}
            onfocusin={(event) => onColumnFocus(event, 'chapter')}
          >
            {#each chapters as n (n)}
              {@const count = chapterCount(n)}
              {@const enabled = pickable('chapter', String(n))}
              <button
                type="button"
                data-key={n}
                tabindex={stops.chapter === String(n) ? 0 : -1}
                style:grid-column={tensColumn(n)}
                class={cellClass(
                  n === chapter,
                  book === here.book && n === here.chapter,
                  enabled,
                  hits ? 'h-10' : 'h-8',
                  numberSize(n, chapters.length)
                )}
                aria-label={`${bookName} ${n}`}
                aria-pressed={n === chapter}
                aria-disabled={!enabled}
                onclick={(event) => clickChapter(event, n)}
                ondblclick={() => doubleClick('chapter', String(n))}
                ><span class="flex flex-[2] items-center justify-center"
                  >{n}</span
                >{#if count}<span class={bandClass}>{count}</span>{/if}</button
              >
            {/each}
          </div>
        </section>
      {/if}

      {#if !narrow || step === 'verse'}
        <section
          aria-label={$_('picker.verses')}
          class={[
            'row-span-2 row-start-1 flex min-h-0 flex-col gap-1 pt-4',
            narrow
              ? 'col-start-1 min-w-0'
              : 'col-start-3 w-[clamp(15rem,30vw,24rem)] border-s border-rule',
          ]}
        >
          <div class="flex items-center justify-between gap-2 px-4">
            {#if narrow}{@render backButton()}{/if}
            <h3 class="min-w-0 flex-1 truncate text-lg font-bold">
              {bookName}
              {chapter}
            </h3>
            <span class="text-xs text-base-content/60"
              >{$_('picker.verse')}</span
            >
          </div>
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            data-column="verse"
            class={[
              // The grid scrolls the column's whole width, so its scroll bar is at
              // the column's edge; its padding leaves room for focus outlines.
              'grid min-h-0 grid-cols-[repeat(5,minmax(0,1fr))_0.25rem_repeat(5,minmax(0,1fr))] content-start overflow-y-auto px-4 pt-1 pb-4',
              numbersGap(verses.length),
            ]}
            onkeydown={(event) => onColumnKey(event, 'verse')}
            onfocusin={(event) => onColumnFocus(event, 'verse')}
          >
            {#each verses as v (v)}
              {@const enabled = pickable('verse', String(v))}
              <button
                type="button"
                data-key={v}
                tabindex={stops.verse === String(v) ? 0 : -1}
                style:grid-column={tensColumn(v)}
                class={cellClass(
                  false,
                  book === here.book &&
                    chapter === here.chapter &&
                    v === here.verse,
                  enabled,
                  'h-8',
                  numberSize(v, verses.length)
                )}
                aria-label={`${bookName} ${chapter}:${v}`}
                aria-disabled={!enabled}
                onclick={() => enabled && go(`${book} ${chapter}:${v}`)}
                ><span class="flex flex-1 items-center justify-center">{v}</span
                ></button
              >
            {/each}
          </div>
        </section>
      {/if}

      <!-- In a short narrow window the books need the room. -->
      {#if recent.length > 0 && (!narrow || (step === 'book' && !shortWindow.current))}
        <div
          class="col-start-1 row-start-2 flex min-w-0 flex-col gap-2 border-t border-rule px-4 py-3"
        >
          <h3
            class="text-xs font-semibold tracking-wide text-base-content/60 uppercase"
          >
            {$_('picker.recent')}
          </h3>
          <!-- At most two rows: whatever doesn't fit is left out. -->
          <div class="flex max-h-[4.375rem] flex-wrap gap-1.5 overflow-hidden">
            {#each recent as sid (sid)}
              <button
                type="button"
                class="btn btn-sm btn-outline btn-primary font-normal focus-visible:outline-offset-[-2px]"
                onclick={() => go(sid)}>{service.formatRefFromSid(sid)}</button
              >
            {/each}
          </div>
        </div>
      {/if}
    </div>

    <div
      class="flex flex-wrap items-center gap-x-4 gap-y-1 border-t border-rule px-5 py-2 text-xs text-base-content/60"
    >
      {#if narrow}
        <span>{hits ? $_('picker.help-hits') : $_(`picker.step-${step}`)}</span>
      {:else}
        <span>{hits ? $_('picker.help-hits') : $_('picker.help')}</span>
        <span class="flex-1"></span>
        <span>{$_('picker.keyboard')}</span>
      {/if}
    </div>
  </div>
  <form method="dialog" class="modal-backdrop">
    <button tabindex="-1">{$_('common.close')}</button>
  </form>
  <!-- The book and chapter tooltips: one, shared, inside the dialog. -->
  <TipTooltip root={box} boundary={box} />
</dialog>
