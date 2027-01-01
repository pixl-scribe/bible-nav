<script lang="ts">
  /**
   * One search: its main pane and, beside it, its parallel pane. Hidden
   * searches stay mounted, so switching tabs keeps each one's place.
   */
  import { tick, untrack } from 'svelte';
  import { _ } from 'svelte-i18n';
  import BibleTextService from '$lib/services/reading/bible-text-service.svelte';
  import {
    MAIN_TAB,
    chapterOf,
    textTabKey,
  } from '$lib/services/parallel/parallel-pane.svelte';
  import type { SearchTab } from '$lib/services/search/search-tabs.svelte';
  import {
    FOOTNOTE_OPEN_EVENT,
    type FootnoteOpenRequest,
  } from '$lib/services/reading/footnote-events';
  import { moduleFolderService } from '$lib/services/modules/module-folder-service.svelte';
  import BibleText from '$lib/components/reading/bible-text.svelte';
  import SearchBar from './search-bar.svelte';
  import ParallelPane from '$lib/components/parallel/parallel-pane.svelte';
  import { narrowWindow } from '$lib/services/app/narrow-window.svelte';
  import LexiconMissing from '$lib/components/lexicon/lexicon-missing.svelte';
  import {
    type LexiconPlace,
    type WordLexicon,
    defaultLexicon,
    lookUp as lookUpEntries,
    strongNumbers,
    wordLexicons,
  } from '$lib/services/lexicon/lexicon-service';
  import { modulesDialogService } from '$lib/services/modules/modules-dialog-service.svelte';
  import WordMenu, {
    type MenuLexicon,
    type WordChoice,
  } from '$lib/components/reading/word-menu.svelte';
  import {
    everyFormSearch,
    exactlySearch,
  } from '$lib/services/search/word-search';
  import {
    OPEN_SEARCH_EVENT,
    type OpenSearchRequest,
  } from '$lib/services/lexicon/lexicon-search';

  let {
    tab,
    hidden,
    id,
    labelledBy,
    onLabel,
    onModuleChange,
    onNewSearch,
  }: {
    tab: SearchTab;
    /** Opens a new search in a module, running `search` there. */
    /** Opens a search in a new tab just right of this one. */
    onNewSearch: (
      moduleId: string,
      opening: { search: string; highlightSid?: string }
    ) => void;
    /** The search's label changed: what the reader typed. */
    onLabel: (label: string) => void;
    /** The reader picked another Bible for this search. */
    onModuleChange: (moduleId: string) => void;
    hidden: boolean;
    /** The tab panel's id, named by its search tab. */
    id: string;
    labelledBy: string;
  } = $props();

  let service = $state<BibleTextService | undefined>();
  /** Whether the main text and the open pane share one space (narrow). */
  const shared = $derived(narrowWindow.current && tab.parallel.open);
  /** The pane's tab row's height, which the main text sits below. */
  let paneHeader = $state(0);
  let element = $state<HTMLElement>();
  /** A clicked word whose language has no lexicon installed. */
  let missing = $state<
    { anchor: HTMLElement; word: string; strong: string } | undefined
  >();
  /** The word whose entry was opened last, which keeps a soft fill. */
  let openWord: HTMLElement | undefined;
  /** A Greek or Hebrew word whose menu is open. */
  let wordMenu = $state<
    | {
        anchor: HTMLElement;
        word: string;
        lemma: string;
        strong: string;
        moduleId: string;
        /** The lexicons with an entry for it, found as the menu opens. */
        lexicons: WordLexicon[];
      }
    | undefined
  >();

  // A new search opened from a word's menu or a verse's "Show in context"
  // runs its search once the text is ready. The highlight is set after the
  // search box's effect has run, which clears any highlight.
  $effect(() => {
    if (!service || !tab.search) return;
    const search = tab.search;
    const highlightSid = tab.highlightSid;
    untrack(() => {
      const text = service;
      if (!text) return;
      text.searchInput = search;
      tab.search = undefined;
      tab.highlightSid = undefined;
      if (highlightSid) tick().then(() => (text.highlightSid = highlightSid));
    });
  });

  /** Opens a word's entry in its default lexicon, or offers one. */
  function lookUp(target: HTMLElement, word: string, strong: string) {
    const lexicon = defaultLexicon(
      strong,
      moduleFolderService.status?.modules ?? []
    );
    if (!lexicon) {
      missing = { anchor: target, word, strong };
      return;
    }
    openIn(target, lexicon.id, { kind: 'strong', value: strong, word });
  }

  /** Opens a place in a lexicon, marking the word it came from. */
  function openIn(target: HTMLElement, lexiconId: string, place: LexiconPlace) {
    openWord?.classList.remove('word-open');
    target.classList.add('word-open');
    openWord = target;
    // The text the word is in, which closing the lexicon tab goes back to.
    const text = target.closest<HTMLElement>('[data-module]');
    const from =
      text?.dataset.follows && text.dataset.module
        ? textTabKey(text.dataset.module)
        : MAIN_TAB;
    tab.parallel.openLexicon(lexiconId, place, false, from);
  }

  /**
   * The word menu's lexicons: the default one for the word's number at
   * once, then every lexicon that has the word (Liddell and Scott by the
   * dictionary form) when they've answered.
   */
  function findLexicons(menu: NonNullable<typeof wordMenu>, strong: string) {
    const modules = moduleFolderService.status?.modules ?? [];
    const first = defaultLexicon(strong, modules);
    if (first) {
      menu.lexicons = [
        {
          id: first.id,
          name: first.name,
          place: { kind: 'strong', value: strong, word: menu.word },
        },
      ];
    }
    wordLexicons(
      strong,
      menu.lemma,
      menu.word,
      modules,
      async (id, place) => (await lookUpEntries(id, place)).length > 0
    ).then((found) => {
      if (wordMenu === menu) menu.lexicons = found;
    });
  }

  /** How the menu shows a lexicon: what it will look up there. */
  function menuLexicon(lexicon: WordLexicon): MenuLexicon {
    return {
      id: lexicon.id,
      name: lexicon.name,
      detail: lexicon.place.value,
    };
  }

  /**
   * A choice in a word's menu: a search opens in a new search tab in the
   * word's Bible, so this tab keeps the passage being read (maintainer,
   * 2026-12-02); a look-up opens the lexicon.
   */
  function chooseWord(choice: WordChoice) {
    const menu = wordMenu;
    if (!menu) return;
    if (choice === 'get-lexicon') {
      modulesDialogService.open('download');
      return;
    }
    if (typeof choice === 'object') {
      const lexicon = menu.lexicons.find((l) => l.id === choice.lookUp);
      if (lexicon) openIn(menu.anchor, lexicon.id, lexicon.place);
      return;
    }
    const search =
      choice === 'every-form'
        ? everyFormSearch(menu.lemma, menu.strong)
        : exactlySearch(menu.word);
    onNewSearch(menu.moduleId, { search });
  }

  // The search tab shows what was typed.
  $effect(() => {
    onLabel(service?.searchInput.trim() ?? '');
  });

  // The chapter at the top of the main pane. As a $derived, it only signals
  // a change when the chapter itself changes, not on every scrolled verse.
  const chapterInView = $derived(
    service?.sidInView ? chapterOf(service.sidInView) : undefined
  );

  // The Notes tabs follow the chapter in view.
  $effect(() => {
    if (!chapterInView) return;
    untrack(() => {
      const sid = service?.sidInView;
      if (sid) tab.parallel.followChapter(sid);
    });
  });

  // "Every form in the TR" in a lexicon tab opens a new search beside this.
  $effect(() => {
    if (!element) return;
    const onSearch = (event: Event) => {
      const { moduleId, search } = (event as CustomEvent<OpenSearchRequest>)
        .detail;
      onNewSearch(moduleId, { search });
    };
    element.addEventListener(OPEN_SEARCH_EVENT, onSearch);
    return () => element?.removeEventListener(OPEN_SEARCH_EVENT, onSearch);
  });

  // A footnote clicked in the main pane opens it in the Notes tab.
  $effect(() => {
    if (!element) return;
    const onOpen = (event: Event) => {
      const { sid, letter } = (event as CustomEvent<FootnoteOpenRequest>)
        .detail;
      if (!service) return;
      tab.parallel.openNotes(service.moduleId, sid, letter);
      // Highlight the note's verse too: the pair always changes together.
      service.highlightSid = sid;
    };
    element.addEventListener(FOOTNOTE_OPEN_EVENT, onOpen);
    return () => element?.removeEventListener(FOOTNOTE_OPEN_EVENT, onOpen);
  });

  // A word with a Strong's number, clicked in either pane, opens its entry
  // in a lexicon tab. One listener serves every word. A drag that selected
  // text opens nothing (decided 2026-11-17).
  $effect(() => {
    if (!element) return;
    const onClick = (event: MouseEvent) => {
      if (event.button !== 0) return;
      // A verse label in a list: show the verse in its chapter, in a new
      // tab in the label's Bible (main or parallel text).
      const context = (event.target as Element | null)?.closest<HTMLElement>(
        'button[data-context]'
      );
      if (context) {
        const pane = context.closest<HTMLElement>('[data-module]');
        const sid = context.closest<HTMLElement>('[data-sid]')?.dataset.sid;
        const search = context.dataset.context;
        if (pane?.dataset.module && search) {
          onNewSearch(pane.dataset.module, { search, highlightSid: sid });
        }
        return;
      }
      const target = (event.target as Element | null)?.closest<HTMLElement>(
        'span.word[data-strong]'
      );
      if (!target) return;
      const selection = window.getSelection();
      if (selection && !selection.isCollapsed) return;
      // A word with several numbers (ouketi) opens its first for now;
      // choosing between them comes with original-language word clicks.
      const strong = strongNumbers(target.dataset.strong ?? '')[0];
      if (!strong) return;
      const word = target.textContent?.trim() ?? '';
      // A word of the Greek (or Hebrew) text carries its lemma: it offers
      // searches as well as the lexicon. Other words open the lexicon.
      const lemma = target.dataset.lemma;
      const pane = target.closest<HTMLElement>('[data-module]');
      if (lemma && pane?.dataset.module) {
        wordMenu = {
          anchor: target,
          word,
          lemma,
          strong: target.dataset.strong ?? '',
          moduleId: pane.dataset.module,
          lexicons: [],
        };
        findLexicons(wordMenu, strong);
        return;
      }
      lookUp(target, word, strong);
    };
    element.addEventListener('click', onClick);
    return () => element?.removeEventListener('click', onClick);
  });
</script>

<div
  bind:this={element}
  {id}
  role="tabpanel"
  aria-labelledby={labelledBy}
  class={['flex min-h-0 min-w-0 flex-1 flex-col', hidden && 'hidden']}
>
  <SearchBar
    bibleTextService={service}
    parallelOpen={tab.parallel.open}
    onToggleParallel={() => tab.parallel.toggle()}
  />
  <!-- Side by side; in a narrow window the two share one space, the main
       text as the first tab of the pane's tab row. The main text then lies
       over the pane's content, below its tabs, and whichever isn't shown
       is invisible rather than removed or display: none, so both keep
       their places and keep in step (which needs them laid out). -->
  <div class="relative flex min-h-0 flex-1">
    <div
      class={shared
        ? 'absolute inset-x-0 bottom-0 z-10 flex bg-base-100'
        : 'contents'}
      style:top={shared ? `${paneHeader}px` : undefined}
      class:invisible={shared && !tab.parallel.mainShown}
      inert={shared && !tab.parallel.mainShown}
    >
      <BibleText
        moduleId={tab.moduleId}
        bind:service
        selectorLabel={$_('module-menu.for-search')}
        {onModuleChange}
      />
    </div>
    {#if tab.parallel.open}
      {#if !shared}
        <div
          class="w-px shrink-0 bg-[var(--bn-border)]"
          aria-hidden="true"
        ></div>
      {/if}
      <ParallelPane
        pane={tab.parallel}
        {service}
        {shared}
        bind:headerHeight={paneHeader}
      />
    {/if}
  </div>
</div>
{#if missing}
  <LexiconMissing {...missing} onclose={() => (missing = undefined)} />
{/if}
{#if wordMenu}
  <WordMenu
    anchor={wordMenu.anchor}
    word={wordMenu.word}
    lemma={wordMenu.lemma.split(' ').join(' + ')}
    lexicons={wordMenu.lexicons.map(menuLexicon)}
    onchoose={chooseWord}
    onclose={() => (wordMenu = undefined)}
  />
{/if}
