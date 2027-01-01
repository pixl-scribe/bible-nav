import type { Verse } from '$lib/model/verse';
import type { Book } from '$lib/model/book';
import { tick, untrack } from 'svelte';
import debounce from '$lib/services/shared/debounce';
import {
  appSettingsService,
  type GroupingMode,
} from '$lib/services/settings/app-settings-service.svelte';
import type { AutoCompleteOption } from '$lib/model/auto-complete-option';
import { splitByLastDelimiter } from '$lib/services/shared/string-utils';
import { parseSearch } from '$lib/services/search/search-parser';
import type { Beyond, RefRange } from '$lib/model/search';
import ModuleDbService, {
  type TermSummary,
} from '$lib/services/modules/module-db-service.svelte';
import {
  chapterOfSid,
  firstVerseOf,
  type Chapter,
} from '$lib/services/reading/chapter-text';
import { adjacentChapter, type BookOutline } from './chapter-steps';
import { indexHits, type HitIndex } from '$lib/services/search/search-hits';
import { recentPlaces } from '$lib/services/search/recent-places.svelte';

/**
 * How the pane shows text:
 * - 'chapters': whole chapters, in the reader's grouping, scrolled through
 *   endlessly (an empty search, or a place such as "John 3:16").
 * - 'list': verses one by one, a page at a time, loading more near either
 *   end: a reference range or list ("John 3:16-18"), a word search, or a
 *   parallel text showing its main text's verses.
 */
export type ViewMode = 'chapters' | 'list';

/** What a list shows. */
export type ListSource =
  /**
   * A reference range or list, as Rust read it: its ranges, those cut at
   * the end of their chapter or book (`shortened`), or, with no ranges, the
   * chapter or verse the book lacks (`missing`: "John 3:40").
   */
  | {
      kind: 'ref';
      ranges: RefRange[];
      shortened: Beyond[];
      missing?: Beyond;
    }
  /** A word search, as typed. */
  | { kind: 'text'; search: string }
  /** These verses: a parallel text showing its main text's list. */
  | { kind: 'sids'; sids: string[]; key: string };

/** A string that's the same for the same list, to tell lists apart. */
export function listKey(source: ListSource): string {
  if (source.kind === 'ref') {
    return `ref:${JSON.stringify([source.ranges, source.missing])}`;
  }
  if (source.kind === 'text') return `text:${source.search}`;
  return source.key;
}

/** A verse for the pane to bring to its top (or, `smooth`, into view). */
export interface ScrollTarget {
  sid: string;
  /** Glide to it and centre it, as for a Notes tab heading. */
  smooth?: boolean;
}

export type { GroupingMode };

/**
 * What to do when a place's book isn't in this Bible (Genesis in the TR):
 * 'first' opens at the Bible's first chapter (a new tab, a Bible switched),
 * 'note' shows a note saying what the Bible has (a place the reader asked
 * for, or the main text's place for a parallel text).
 */
export type IfMissing = 'first' | 'note';

/**
 * The search for every form of a word: the dictionary form itself
 * (`λόγος`; a Greek word typed alone means every form of it). One of more
 * than one word keeps `lemma:` (`lemma:"Ἄρειος Πάγος"`), since words in
 * quotes alone are a phrase.
 */
export function lemmaSearch(lemma: string): string {
  return /\s/.test(lemma) ? `lemma:"${lemma}"` : lemma;
}

/** Where reading starts. */
const startSid = 'GEN 1:1';
/** Verses loaded at a time in a list. */
const listPage = 100;
/** Verses loaded before the one a list opens at, so there's text above. */
const listBefore = 20;
const searchDelimiters = [' ', ',', ';'];
/** A "lemma:" or "exact:" left at the end of the text before the word being typed. */
const PREFIX_BEFORE = /(^|\s)(lemma|exact|word):\s*$/i;
/** A "lemma:" or "exact:" at the start of the word being typed. */
const PREFIX_START = /^(lemma|exact|word):/i;

/**
 * One reading pane's text: which module, what the search asks for, and the
 * chapters or verses loaded. The pane (bible-text.svelte) does everything
 * that needs the screen: loading more near either end, keeping the text
 * still when chapters come and go above, and bringing verses to the top.
 */
export default class BibleTextService {
  private moduleDbService: ModuleDbService;
  /** Counts loads, so an answer for a superseded one is dropped. */
  private loadSeq = 0;
  private searchDebounced = debounce(() => void this.performSearch(), 250);
  /** Counts searches, so an answer from Rust for an older one is ignored. */
  private searchSeq = 0;

  /** The module this text reads; `setModule` switches it. */
  public moduleId = $state<string>('');
  public moduleName = $state<string>('');
  public moduleVersion = $state<string>('');
  /** A short name for the module, such as "KJV". */
  public moduleAbbreviation = $state<string>('');
  /** The module's language, such as "grc"; Greek Bibles search by form. */
  public languageCode = $state<string>('');
  /**
   * What a Greek word search looks for, term by term, for the summary
   * ("every form of λόγος"); undefined for other searches.
   */
  public searchTerms = $state<TermSummary[] | undefined>();
  public books = $state<Record<string, Book>>({});
  /** Every book's chapters and verse counts, in order. */
  public outline = $state<BookOutline[]>([]);
  /** The last load's error, for `errorMessage` to describe. */
  public loadError = $state<unknown>(undefined);
  /**
   * A place asked for whose book this Bible doesn't have, such as
   * 'GEN 1:1' in the New Testament only TR: the pane says so instead of
   * showing text.
   */
  public missing = $state<string | undefined>();
  /**
   * This text follows another (a parallel text): where the main text's
   * book isn't here, it waits with a note rather than going elsewhere.
   */
  public readonly follows: boolean;
  /** The books and outline of the module, once loaded. */
  private booksReady: Promise<void>;

  // This field is only modified by user search input.
  public searchInput = $state<string>('');
  public autoCompleteOptions = $state<AutoCompleteOption[]>([]);
  public autoCompletePickInProgress = $state<boolean>(false);

  public mode = $state<ViewMode>('chapters');
  /** The loaded chapters, in reading order, next to each other. */
  public chapters = $state<Chapter[]>([]);
  /** What the list shows. */
  public listSource = $state<ListSource | undefined>();
  /** Every verse in the list, in its order (Bible order for a search). */
  public listSids = $state.raw<string[]>([]);
  /**
   * The loaded part of the list: positions `listStart` up to (not
   * including) `listEnd` of `listSids`. A list can start anywhere, so a
   * jump to its 9,000th verse doesn't load the 8,999 before it.
   */
  public listStart = $state(0);
  public listEnd = $state(0);
  public listVerses = $state<Verse[]>([]);
  /**
   * Where the list's verses are, for the picker and the arrows: counted
   * once per list, not on every look.
   */
  public hits = $derived<HitIndex | undefined>(
    this.mode === 'list' ? indexHits(this.listSids) : undefined
  );
  /** A chapter or page is loading. */
  public loading = $state(false);

  /** The verse at the top of the pane, measured as the reader scrolls. */
  public topSid = $state<string | undefined>();
  /**
   * When the reader last moved this text themselves (scrolling it, or a
   * search or a Notes heading taking it somewhere), from
   * `performance.now()`. Of a main text and its parallel text, the one
   * moved last leads and the other follows. Not reactive: it's only read
   * when a pane's top verse changes.
   */
  public leadAt = 0;
  /**
   * Where the reader was last reading chapters, to come back to when a
   * search is cleared.
   */
  public browseSid = $state<string>(startSid);
  /**
   * The hit the reader last jumped to in the results (picker or arrows),
   * where clearing the search shows the text (decided 2026-11-22).
   */
  private jumpedSid: string | undefined;
  /** A verse the pane should bring to its top. */
  public scrollTarget = $state<ScrollTarget | undefined>();
  /** The verse highlighted with its note in a Notes tab. */
  public highlightSid = $state<string | undefined>();

  /**
   * @param moduleId the module to read.
   * @param start a verse to start at, such as the main text's place when a
   *   parallel text opens; otherwise Genesis 1:1 (or this Bible's first
   *   verse, if it has no Genesis).
   * @param follows this text follows another (a parallel text).
   */
  constructor(moduleId: string, start?: string, follows = false) {
    this.moduleId = moduleId;
    this.follows = follows;
    this.moduleDbService = new ModuleDbService(moduleId);
    this.getModule().catch((err) => (this.loadError = err));
    this.booksReady = this.getBooks().catch((err) => {
      this.loadError = err;
    });
    this.openAt(start ?? startSid, start ? 'note' : 'first');

    // Search only when the words change. The first run sees the empty box
    // the pane starts with: searching then would count as clearing a search
    // and send the pane back to Genesis 1:1, over the list a new parallel
    // text has just loaded to match its main text.
    let evaluated = this.searchInput;
    $effect(() => {
      const searchInput = this.searchInput;
      if (searchInput === evaluated) return;
      evaluated = searchInput;
      untrack(() => this.evaluateSearchInput(searchInput));
    });

    // Remember the reading place, for when a search is cleared.
    $effect(() => {
      const sid = this.topSid;
      if (sid && this.mode === 'chapters') {
        untrack(() => (this.browseSid = sid));
      }
    });
  }

  public get groupingMode(): GroupingMode {
    return appSettingsService.groupingMode;
  }

  /** A verse in the text being read, such as 'PSA 12:1'. */
  public get sidInView(): string | undefined {
    return this.topSid;
  }

  /** How many verses the whole list has. */
  public get listTotal(): number {
    return this.listSids.length;
  }

  /** Tells this list from any other. */
  public get listKey(): string | undefined {
    return this.listSource ? listKey(this.listSource) : undefined;
  }

  /** The words of a word search being shown, as typed. */
  public get wordSearch(): string | undefined {
    return this.mode === 'list' && this.listSource?.kind === 'text'
      ? this.listSource.search
      : undefined;
  }

  /** The place shown beside the selector, such as 'Gen 1:8'. */
  public get referenceLabel(): string {
    return this.topSid ? this.formatAbbreviatedRefFromSid(this.topSid) : '';
  }

  /** The chapter being read, such as 'GEN 4': the one at the top. */
  public get placeChapter(): string {
    return chapterOfSid(this.topSid ?? this.browseSid);
  }

  /**
   * The chapter before (-1) or after (1) the one being read, such as
   * 'GEN 5'; undefined at either end of the module.
   */
  public chapterStep(step: 1 | -1): string | undefined {
    if (this.missing) return undefined;
    return adjacentChapter(this.outline, this.placeChapter, step);
  }

  /**
   * Goes to verse `sid` from the reference picker: reads chapters from
   * there, with the verse at the top. The search box is emptied, since the
   * reader has left whatever it held (a list of references, say), and both
   * the place left and the place reached go into the picker's Recent row.
   */
  public goTo(sid: string): void {
    this.lead();
    const from = this.topSid;
    if (from && this.mode === 'chapters') recentPlaces.add(from);
    recentPlaces.add(sid);
    if (this.searchInput) this.searchInput = '';
    this.openAt(sid);
  }

  /**
   * Goes to verse `sid` from a scripture reference in a lexicon (decided
   * 2026-11-22): the picker's route, since the reader has left whatever the
   * search held (the box is emptied, and the place left and the place
   * reached go into Recent, the way back), with the verse highlighted as a
   * Notes heading does. The highlight is set once emptying the box has run
   * its effect, which clears any highlight.
   */
  public goToReference(sid: string): void {
    this.goTo(sid);
    tick().then(() => (this.highlightSid = sid));
  }

  /** Goes to verse 1 of the previous (-1) or next (1) chapter, at the top. */
  public stepChapter(step: 1 | -1): void {
    const target = this.chapterStep(step);
    if (!target) return;
    this.lead();
    this.openAt(`${target}:1`);
  }

  /** Whether the chapter holding `sid` is loaded. */
  public hasChapterOf(sid: string): boolean {
    const chapter = chapterOfSid(sid);
    return this.chapters.some((loaded) => loaded.sid === chapter);
  }

  /**
   * Shows chapters from verse `sid` (or the nearest verse this module has):
   * loads its chapter and brings the verse to the top. The pane then loads
   * the chapters around it. If this Bible doesn't have the book,
   * `ifMissing` says whether to open at its first chapter instead or show
   * a note (a text that follows another always shows the note).
   */
  public async openAt(
    sid: string,
    ifMissing: IfMissing = 'note'
  ): Promise<void> {
    const seq = ++this.loadSeq;
    this.mode = 'chapters';
    this.listSource = undefined;
    this.listSids = [];
    this.listVerses = [];
    this.loading = true;
    try {
      let target = await this.moduleDbService.nearestSid(sid);
      if (!target && ifMissing === 'first' && !this.follows) {
        target = await this.firstSid();
      }
      if (seq !== this.loadSeq) return;
      if (!target) {
        this.showMissing(sid);
        return;
      }
      const chapter = await this.moduleDbService.getChapter(target);
      if (seq !== this.loadSeq) return;
      this.missing = undefined;
      this.chapters = chapter ? [chapter] : [];
      this.loadError = undefined;
      this.scrollTarget = { sid: target };
    } catch (err) {
      if (seq === this.loadSeq) this.loadError = err;
    } finally {
      if (seq === this.loadSeq) this.loading = false;
    }
  }

  /** Says the book of `sid` isn't in this Bible, in place of text. */
  private showMissing(sid: string): void {
    this.missing = sid;
    this.chapters = [];
    this.topSid = undefined;
    this.scrollTarget = undefined;
    this.loadError = undefined;
  }

  /** This Bible's first verse, such as 'MAT 1:1' in the TR. */
  public async firstSid(): Promise<string | undefined> {
    await this.booksReady;
    const first = this.outline[0];
    return first
      ? this.moduleDbService.nearestSid(`${first.code} 1:1`)
      : undefined;
  }

  /**
   * What this Bible holds, for the note shown where a book isn't here:
   * which testament if only one, and its first and last books' names.
   */
  public get coverage():
    | {
        testament: 'nt' | 'ot' | 'other';
        first: string;
        last: string;
        firstChapter: string;
      }
    | undefined {
    const first = this.outline[0];
    const last = this.outline[this.outline.length - 1];
    if (!first || !last) return undefined;
    const codes = Object.values(this.books)
      .map((book) => book.testamentCode)
      .filter((code, index, all) => all.indexOf(code) === index);
    const testament =
      codes.length === 1 && codes[0] === 'NT'
        ? 'nt'
        : codes.length === 1 && codes[0] === 'OT'
          ? 'ot'
          : 'other';
    const name = (code: string) => this.books[code]?.toc2 ?? code;
    return {
      testament,
      first: name(first.code),
      last: name(last.code),
      firstChapter: `${name(first.code)} 1`,
    };
  }

  /** Goes to this Bible's first chapter, from the note where a book isn't here. */
  public async goToFirst(): Promise<void> {
    const sid = await this.firstSid();
    if (sid) this.goTo(sid);
  }

  /**
   * Loads the chapter after the last one (`direction` 1) or before the
   * first (-1). Returns whether one was added: false at either end of the
   * module, or while another load is under way.
   */
  public async extend(direction: 1 | -1): Promise<boolean> {
    if (this.loading || this.mode !== 'chapters') return false;
    const edge =
      direction === 1
        ? this.chapters[this.chapters.length - 1]
        : this.chapters[0];
    if (!edge) return false;
    const seq = this.loadSeq;
    this.loading = true;
    try {
      const chapter = await this.moduleDbService.getChapter(
        firstVerseOf(edge.sid),
        direction
      );
      if (!chapter || seq !== this.loadSeq) return false;
      this.chapters =
        direction === 1
          ? [...this.chapters, chapter]
          : [chapter, ...this.chapters];
      return true;
    } catch (err) {
      this.loadError = err;
      return false;
    } finally {
      if (seq === this.loadSeq) this.loading = false;
    }
  }

  /** Drops `count` chapters from the start (`front`) or the end. */
  public drop(count: number, front: boolean): void {
    if (count <= 0) return;
    this.chapters = front
      ? this.chapters.slice(count)
      : this.chapters.slice(0, this.chapters.length - count);
  }

  /** What a Greek search looks for, for the summary line. */
  private async describe(search: string, seq: number): Promise<void> {
    try {
      const terms = await this.moduleDbService.describeSearch(search);
      if (seq === this.loadSeq && terms.length > 0) this.searchTerms = terms;
    } catch {
      // The summary then shows what was typed.
    }
  }

  /**
   * Shows a list one verse at a time: a reference list, a word search, or
   * another text's verses. It starts at verse `at` if the list has it (a
   * parallel text opening beside its main text, a Bible switched, a jump
   * from the picker), else at the top, and loads a page around it.
   */
  public async showList(source: ListSource, at?: string): Promise<void> {
    const seq = ++this.loadSeq;
    this.jumpedSid = undefined;
    this.mode = 'list';
    this.listSource = source;
    this.searchTerms = undefined;
    if (source.kind === 'text') this.describe(source.search, seq);
    this.listSids = [];
    this.listVerses = [];
    this.chapters = [];
    this.missing = undefined;
    this.loading = true;
    try {
      const sids = await this.listSidsFor(source);
      if (seq !== this.loadSeq) return;
      this.listSids = sids;
      await this.openListAt(at ? sids.indexOf(at) : -1, seq);
      // References (or another text's verses) none of which this Bible
      // has, such as "Gen 1:1-5" in the TR: say so, as for a place. A word
      // search that finds nothing has its own summary.
      if (
        seq === this.loadSeq &&
        source.kind !== 'text' &&
        this.listVerses.length === 0
      ) {
        this.showMissing(sids[0] ?? 'list');
      }
    } catch (err) {
      if (seq === this.loadSeq) this.loadError = err;
    } finally {
      if (seq === this.loadSeq) this.loading = false;
    }
  }

  /**
   * Goes to verse `sid` in the list being shown, from the picker or the
   * arrows: brings it to the top if it's loaded, or loads a page around it.
   */
  public async goToListSid(sid: string): Promise<void> {
    if (this.mode !== 'list') return;
    this.lead();
    if (this.listVerses.some((verse) => verse.sid === sid)) {
      this.jumpedSid = sid;
      this.scrollTarget = { sid };
      return;
    }
    const index = this.listSids.indexOf(sid);
    if (index < 0) return;
    this.jumpedSid = sid;
    const seq = ++this.loadSeq;
    this.loading = true;
    try {
      await this.openListAt(index, seq);
    } catch (err) {
      if (seq === this.loadSeq) this.loadError = err;
    } finally {
      if (seq === this.loadSeq) this.loading = false;
    }
  }

  /**
   * Loads a page of the list around position `index` (from the top if -1),
   * with a few verses before it so there's text above, and brings that
   * verse to the top.
   */
  private async openListAt(index: number, seq: number): Promise<void> {
    const start = index < 0 ? 0 : Math.max(0, index - listBefore);
    const end = Math.min(this.listSids.length, start + listPage);
    const verses = await this.listPage(start, end);
    if (seq !== this.loadSeq) return;
    this.listStart = start;
    this.listEnd = end;
    this.listVerses = verses;
    this.loadError = undefined;
    const target = index >= 0 ? this.listSids[index] : verses[0]?.sid;
    if (target) this.scrollTarget = { sid: target };
  }

  /**
   * Loads the page after the loaded verses (`direction` 1) or before them
   * (-1). Returns whether any came: false at either end of the list, or
   * while another load is under way.
   */
  public async extendList(direction: 1 | -1): Promise<boolean> {
    if (this.loading || this.mode !== 'list') return false;
    const [start, end] =
      direction === 1
        ? [
            this.listEnd,
            Math.min(this.listSids.length, this.listEnd + listPage),
          ]
        : [Math.max(0, this.listStart - listPage), this.listStart];
    if (start >= end) return false;
    const seq = this.loadSeq;
    this.loading = true;
    try {
      const verses = await this.listPage(start, end);
      if (seq !== this.loadSeq) return false;
      if (direction === 1) {
        this.listVerses = [...this.listVerses, ...verses];
        this.listEnd = end;
      } else {
        this.listVerses = [...verses, ...this.listVerses];
        this.listStart = start;
      }
      return true;
    } catch (err) {
      this.loadError = err;
      return false;
    } finally {
      if (seq === this.loadSeq) this.loading = false;
    }
  }

  /**
   * Drops `count` loaded verses from the start (`front`) or the end, when
   * they're far out of view.
   */
  public dropList(count: number, front: boolean): void {
    if (count <= 0 || count >= this.listVerses.length) return;
    if (front) {
      const firstKept = this.listVerses[count].sid;
      this.listVerses = this.listVerses.slice(count);
      this.listStart = this.positionOf(firstKept, this.listStart);
    } else {
      const lastKept = this.listVerses[this.listVerses.length - count - 1].sid;
      this.listVerses = this.listVerses.slice(
        0,
        this.listVerses.length - count
      );
      this.listEnd = this.positionOf(lastKept, this.listStart) + 1;
    }
  }

  /** Where verse `sid` is in the list, looking from position `from`. */
  private positionOf(sid: string, from: number): number {
    const index = this.listSids.indexOf(sid, from);
    return index < 0 ? this.listSids.indexOf(sid) : index;
  }

  private async listSidsFor(source: ListSource): Promise<string[]> {
    if (source.kind === 'ref') {
      return this.moduleDbService.getSidsByRef(source.ranges);
    }
    if (source.kind === 'text') {
      return this.moduleDbService.getTextSids(source.search);
    }
    return source.sids;
  }

  /** The verses at list positions `start` up to `end`. */
  private async listPage(start: number, end: number): Promise<Verse[]> {
    const source = this.listSource;
    if (!source || start >= end) return [];
    if (source.kind === 'ref') {
      return this.moduleDbService.getRefVerses(
        source.ranges,
        start,
        end - start
      );
    }
    if (source.kind === 'text') {
      return this.moduleDbService.getTextVerses(
        source.search,
        start,
        end - start
      );
    }
    // Another text's verses: this module may lack some, which are left out.
    return this.moduleDbService.getVersesForSids(
      this.listSids.slice(start, end)
    );
  }

  /**
   * Brings verse `sid` to the top at once, loading its chapter if needed:
   * one of two texts keeping in step with the other.
   */
  public async align(sid: string): Promise<void> {
    if (this.mode === 'chapters') {
      // Still in a book this Bible lacks: keep the note, without asking
      // the module again at every verse the main text passes.
      if (this.missing && this.missing.split(' ')[0] === sid.split(' ')[0]) {
        this.missing = sid;
        return;
      }
      if (this.hasChapterOf(sid)) {
        this.scrollTarget = { sid };
      } else {
        await this.openAt(sid);
      }
    } else if (this.mode === 'list') {
      if (this.listVerses.some((verse) => verse.sid === sid)) {
        this.scrollTarget = { sid };
      } else if (this.listSids.includes(sid)) {
        // Listed but not loaded: load a page around it. goToListSid would
        // make this text the leader, which following mustn't do.
        const seq = ++this.loadSeq;
        await this.openListAt(this.listSids.indexOf(sid), seq);
      }
    }
  }

  /**
   * The search is cleared (decided 2026-11-22): if the reader jumped to a
   * hit in the results (picker or arrows), the text shows that verse in its
   * chapter, and the place read before the search goes into Recent, the
   * way back; otherwise, after only scrolling through the results, the text
   * returns to where the reader was before searching.
   */
  private leaveSearch(): void {
    const jumped = this.jumpedSid;
    this.jumpedSid = undefined;
    if (!jumped) {
      this.openAt(this.browseSid, 'first');
      return;
    }
    recentPlaces.add(this.browseSid);
    recentPlaces.add(jumped);
    this.openAt(jumped);
  }

  /** The reader is moving this text: it leads, and its partner follows. */
  public lead(): void {
    this.leadAt = performance.now();
  }

  /**
   * Takes the reader to verse `sid` and highlights it, as a Notes tab heading
   * does: glides there if its chapter is loaded, or loads it there.
   */
  public goToSid(sid: string): void {
    this.lead();
    this.highlightSid = sid;
    if (this.mode === 'chapters' && this.hasChapterOf(sid)) {
      this.scrollTarget = { sid, smooth: true };
    } else {
      this.openAt(sid);
    }
  }

  /** The footnotes in the chapter holding verse `sid`, for the Notes tab. */
  public getChapterNotes(sid: string) {
    return this.moduleDbService.getChapterNotes(sid);
  }

  /**
   * Switches this text to another module, keeping the reader's place:
   * chapters reopen at the verse at the top (or the nearest the new module
   * has), and a list is shown again from the new module.
   */
  public async setModule(moduleId: string): Promise<void> {
    if (moduleId === this.moduleId) return;
    this.moduleId = moduleId;
    this.moduleDbService = new ModuleDbService(moduleId);
    this.loadError = undefined;
    this.booksReady = this.getBooks();
    try {
      await Promise.all([this.getModule(), this.booksReady]);
    } catch (err) {
      this.loadError = err;
    }
    if (this.mode === 'chapters') {
      await this.openAt(this.topSid ?? this.missing ?? this.browseSid, 'first');
    } else if (this.listSource) {
      // A word search runs again in the new Bible, whose words differ.
      await this.showList(this.listSource, this.topSid);
    }
  }

  /**
   * The book's title, from its first chapter's sid ('ROM 1'): the module's
   * long title (`toc1`), which holds the whole title in one line, where the
   * main and secondary titles (`mt1`, `mt2`) may split it (the TR's Romans
   * has "Η ΠΡΟΣ" as a secondary line). Empty for any other chapter, since
   * the title stands only where a book begins.
   */
  public bookTitleLines(chapterSid: string): string[] {
    const [bookId, chapter] = chapterSid.split(' ');
    const book = this.books[bookId];
    if (!book || chapter !== '1') return [];
    const title = book.toc1 || book.mt1;
    return title ? [title] : [];
  }

  /** A chapter's name from any verse in it: 'PSA 12:3' gives 'Psalms 12'. */
  public formatChapterFromSid(sid: string) {
    const [bookId, verseRef] = sid.split(' ');
    const book = this.books[bookId];
    if (!book || !verseRef) return '';
    return `${book.toc2} ${verseRef.split(':')[0]}`;
  }

  /**
   * Converts verse refs (e.g. 'GEN 1:1') to formatted ref (e.g. 'Genesis 1:1')
   */
  public formatRefFromSid(sid: string) {
    const [bookId, verseRef] = sid.split(' ');
    if (!bookId || !verseRef) return '';
    const book = this.books[bookId];
    if (!book) return '';
    return `${book.toc2} ${verseRef}`;
  }

  /** Like formatRefFromSid, with the book's short name: 'Gen 1:1'. */
  public formatAbbreviatedRefFromSid(sid: string) {
    const [bookId, verseRef] = sid.split(' ');
    if (!bookId || !verseRef) return '';
    const book = this.books[bookId];
    if (!book) return '';
    return `${book.toc3} ${verseRef}`;
  }

  public autoCompleteUp() {
    if (this.autoCompleteOptions.length < 2) return;

    const currentSelectedIndex = this.autoCompleteOptions.findIndex(
      (op) => op.selected
    );
    const newSelectedIndex =
      currentSelectedIndex === 0
        ? this.autoCompleteOptions.length - 1
        : currentSelectedIndex - 1;
    this.autoCompleteOptions[currentSelectedIndex].selected = false;
    this.autoCompleteOptions[newSelectedIndex].selected = true;
  }

  public autoCompleteDown() {
    if (this.autoCompleteOptions.length < 2) return;

    const currentSelectedIndex = this.autoCompleteOptions.findIndex(
      (op) => op.selected
    );
    const newSelectedIndex =
      currentSelectedIndex === this.autoCompleteOptions.length - 1
        ? 0
        : currentSelectedIndex + 1;
    this.autoCompleteOptions[currentSelectedIndex].selected = false;
    this.autoCompleteOptions[newSelectedIndex].selected = true;
  }

  public async autoCompletePick(
    selectedOption?: AutoCompleteOption
  ): Promise<void> {
    if (!selectedOption) {
      selectedOption = this.autoCompleteOptions.find((op) => op.selected);
    }
    if (selectedOption) {
      const [before, _after] = splitByLastDelimiter(
        this.searchInput,
        searchDelimiters
      );
      this.autoCompletePickInProgress = true;
      let value = `${before ?? ''} ${selectedOption.value}`.trim();
      // A dictionary form searches every form of it (λόγος); a form,
      // exactly it (exact:λογον). A "lemma:" or "exact:" typed with a
      // space after it ("exact: logon") is replaced, not written twice.
      if (selectedOption.type === 'lemma' || selectedOption.type === 'exact') {
        const rest = (before ?? '').replace(PREFIX_BEFORE, '');
        const term =
          selectedOption.type === 'lemma'
            ? lemmaSearch(selectedOption.value)
            : `exact:${selectedOption.value}`;
        value = `${rest} ${term}`.trim();
      }
      // A word that would read as a reference ("job", "acts") goes in
      // quotes: quotes always mean words, never a reference.
      if (
        selectedOption.type === 'word' &&
        (await parseSearch(value)).kind !== 'words'
      ) {
        value = `${before ?? ''} "${selectedOption.value}"`.trim();
      }
      this.searchInput = value;
      this.autoCompleteOptions = [];
      await tick();
      this.autoCompletePickInProgress = false;
    }
  }

  private evaluateSearchInput(searchInput: string): void {
    if (this.autoCompletePickInProgress) {
      void this.performSearch();
      return;
    }
    this.highlightSid = undefined;
    this.suggest(searchInput);
    this.searchDebounced();
  }

  /** The suggestions for what's typed: books, then words. */
  private suggest(searchInput: string): void {
    this.autoCompleteOptions = [];
    const [before, after] = splitByLastDelimiter(
      searchInput.toLowerCase(),
      searchDelimiters
    );
    if (after.length >= 2) {
      this.addReferenceAutoCompleteOptions(after);
      if (this.autoCompleteOptions.length > 0) {
        this.autoCompleteOptions[0].selected = true;
      }
      this.addWordAutoCompleteOptions(
        searchInput,
        after,
        PREFIX_BEFORE.exec(before ?? '')?.[2]
      );
    }
  }

  /** Whether the suggestions list is showing. */
  public get autoCompleteOpen(): boolean {
    return this.autoCompleteOptions.length > 0;
  }

  /** Closes the suggestions, keeping the search and its results. */
  public closeAutoComplete(): void {
    this.autoCompleteOptions = [];
  }

  /** Shows the suggestions for what's typed again, without searching. */
  public openAutoComplete(): void {
    this.suggest(this.searchInput);
  }

  /**
   * Words in the module beginning with what's being typed, after the books,
   * each with how many verses have it. They come from Rust, so they're
   * added only if the search hasn't changed meanwhile.
   */
  private async addWordAutoCompleteOptions(
    searchInput: string,
    prefix: string,
    prefixBefore?: string
  ): Promise<void> {
    const typed = prefix.replace(/["\u201C\u201D]/g, '');
    // After "lemma:" only dictionary forms are offered; after "exact:"
    // (or "word:") only forms. Either may have a space after it.
    const given = (
      prefixBefore ?? PREFIX_START.exec(typed)?.[1]
    )?.toLowerCase();
    const word = typed.replace(PREFIX_START, '');
    if (word.length < 2) return;
    // In a Greek Bible a word alone means every form of it, so its forms
    // are offered as "exactly".
    const greek = this.languageCode === 'grc';
    try {
      const [lemmas, words] = await Promise.all([
        given === 'exact' || given === 'word'
          ? Promise.resolve([])
          : this.moduleDbService.getLemmaSuggestions(word, 5),
        given === 'lemma'
          ? Promise.resolve([])
          : this.moduleDbService.getWordSuggestions(word, 5),
      ]);
      if (this.searchInput !== searchInput) return;
      if (lemmas.length === 0 && words.length === 0) return;
      const anySelected = this.autoCompleteOptions.length > 0;
      this.autoCompleteOptions = [
        ...this.autoCompleteOptions,
        ...lemmas.map((found) => ({
          value: found.lemma,
          type: 'lemma' as const,
          count: found.verses,
          selected: false,
        })),
        ...words.map((found) => ({
          value: found.word,
          type: greek ? ('exact' as const) : ('word' as const),
          count: found.verses,
          selected: false,
        })),
      ];
      if (!anySelected && this.autoCompleteOptions.length > 0) {
        this.autoCompleteOptions[0].selected = true;
      }
    } catch {
      // Suggestions are only a help: a failure leaves the books shown.
    }
  }

  /**
   * Shows what the search asks for: an empty search goes back to where the
   * reader was reading; a place opens chapters there; a range or list shows
   * its verses; anything else is a word search.
   */
  private async performSearch(): Promise<void> {
    this.lead();
    const search = this.searchInput.toLowerCase().trim();
    const seq = ++this.searchSeq;
    if (search.length < 2) {
      if (this.mode !== 'chapters') this.leaveSearch();
      return;
    }
    const request = await parseSearch(search);
    // A later search was typed while Rust read this one.
    if (seq !== this.searchSeq) return;
    let source: ListSource;
    if (request.kind === 'point') {
      this.openAt(request.sid);
      return;
    } else if (request.kind === 'passages') {
      source = {
        kind: 'ref',
        ranges: request.ranges,
        shortened: request.shortened,
      };
    } else if (request.kind === 'missing') {
      source = {
        kind: 'ref',
        ranges: [],
        shortened: [],
        missing: request.beyond,
      };
    } else {
      source = { kind: 'text', search: request.text };
    }
    if (this.mode !== 'list' || this.listKey !== listKey(source)) {
      this.showList(source);
    }
  }

  private addReferenceAutoCompleteOptions(searchInput: string) {
    const books = Object.values(this.books).filter(
      (book) =>
        book.toc3.toLowerCase().startsWith(searchInput) ||
        book.toc2.toLowerCase().startsWith(searchInput)
    );
    this.autoCompleteOptions.push(
      ...books.map(
        (b) =>
          ({
            value: b.toc2,
            type: 'ref',
            count: this.outline.find((o) => o.code === b.code)?.verses.length,
          }) as AutoCompleteOption
      )
    );
  }

  private async getModule(): Promise<void> {
    const info = await this.moduleDbService.getModuleInfo();
    this.moduleName = info.name;
    this.moduleVersion = info.version;
    this.moduleAbbreviation = info.abbreviation;
    this.languageCode = info.languageCode;
  }

  private async getBooks(): Promise<void> {
    [this.books, this.outline] = await Promise.all([
      this.moduleDbService.getBooks(),
      this.moduleDbService.getOutline(),
    ]);
  }
}
