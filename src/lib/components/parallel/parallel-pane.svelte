<script lang="ts">
  /**
   * A search's parallel pane: flat tabs on a darker strip (the selected one
   * takes the page colour), a + menu to add tabs, and the selected tab's
   * content; with no tabs, the list of texts to open (parallel-empty). Tabs
   * are parallel texts (another Bible, following the main text), modules'
   * Notes tabs, and lexicon tabs (opened from a word, never from +). Each
   * tab has a menu (right-click, the Menu key or Shift+F10) to close it,
   * the others, those after it, or all; a middle click closes it.
   *
   * In a narrow window (`shared`) the pane and the main text share one
   * space: the main text's tab comes first in the row, with no close button,
   * and search-view lays the main text over the pane's content while that
   * tab is selected (`pane.mainShown`).
   */
  import { tick } from 'svelte';
  import { Plus, X } from '@lucide/svelte';
  import { _ } from 'svelte-i18n';
  import type BibleTextService from '$lib/services/reading/bible-text-service.svelte';
  import {
    MAIN_TAB,
    type ParallelPane,
    type ParallelTab,
  } from '$lib/services/parallel/parallel-pane.svelte';
  import { parallelMenuSections } from '$lib/services/parallel/parallel-menu';
  import {
    appSettingsService,
    textMaxWidths,
  } from '$lib/services/settings/app-settings-service.svelte';
  import { moduleFolderService } from '$lib/services/modules/module-folder-service.svelte';
  import NotesPanel from './notes-panel.svelte';
  import LexiconPanel from '$lib/components/lexicon/lexicon-panel.svelte';
  import TipTooltip from '$lib/components/shared/tip-tooltip.svelte';
  import { isRtl } from '$lib/services/lexicon/lexicon-service';
  import ParallelText from './parallel-text.svelte';
  import ModuleMenu from '$lib/components/modules/module-menu.svelte';
  import ParallelEmpty from './parallel-empty.svelte';
  import TabMenu, {
    type TabChoice,
  } from '$lib/components/shared/tab-menu.svelte';
  import TabScroller from '$lib/components/shared/tab-scroller.svelte';

  let {
    pane,
    service,
    shared = false,
    headerHeight = $bindable(0),
  }: {
    pane: ParallelPane;
    /** The main pane's text. */
    service: BibleTextService | undefined;
    /** Sharing one space with the main text (a narrow window). */
    shared?: boolean;
    /** The tab row's height, for the main text to sit below it. */
    headerHeight?: number;
  } = $props();

  /** The main text's tab is the one shown. */
  const mainSelected = $derived(shared && pane.mainShown);

  let menuOpen = $state(false);
  const textMaxWidth = $derived(textMaxWidths[appSettingsService.textWidth]);
  const modules = $derived(moduleFolderService.status?.modules ?? []);

  function abbreviationOf(moduleId: string): string {
    return (
      modules.find((module) => module.id === moduleId)?.abbreviation ?? moduleId
    );
  }

  function title(tab: ParallelTab): string {
    const abbr = abbreviationOf(tab.moduleId);
    if (tab.kind === 'notes') return $_('notes.tab', { values: { abbr } });
    if (tab.kind === 'lexicon') {
      return `${abbr} · ${tab.place.headword ?? tab.place.value}`;
    }
    return abbr;
  }

  /** A lexicon tab's tooltip: the word clicked and its number. */
  function tip(tab: ParallelTab): string | undefined {
    if (tab.kind !== 'lexicon' || tab.place.kind !== 'strong') return undefined;
    return tab.place.word
      ? $_('lexicon.word-tip', {
          values: { word: tab.place.word, number: tab.place.value },
        })
      : tab.place.value;
  }

  let tablist = $state<HTMLElement>();

  /** The tab whose menu is open, and the tab element it opens under. */
  let tabMenu = $state<{ key: string; anchor: HTMLElement } | undefined>();

  function openTabMenu(key: string, anchor: HTMLElement) {
    menuOpen = false;
    tabMenu = { key, anchor };
  }

  function onTabKey(event: KeyboardEvent, key: string) {
    const menuKey =
      event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10');
    if (!menuKey) return;
    event.preventDefault();
    openTabMenu(key, event.currentTarget as HTMLElement);
  }

  async function chooseTab(key: string, choice: TabChoice) {
    if (choice === 'close') pane.close(key);
    else if (choice === 'close-others') pane.closeOthers(key);
    else if (choice === 'close-after') pane.closeAfter(key);
    else pane.closeAll();
    // The menu gives focus back to its tab; if that tab went, to the
    // selected one.
    await tick();
    tablist
      ?.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]')
      ?.focus();
  }

  /** The + menu: Bibles as parallel texts, then modules with notes. */
  const sections = $derived(parallelMenuSections(pane, service, modules, $_));
</script>

<section
  aria-label={$_('parallel.label')}
  class="flex min-w-0 flex-1 basis-0 flex-col bg-base-100"
>
  <!-- The tabs sit on a darker strip; the selected one takes the page
       colour and opens into its content (docs/style-guide.md, "Layout"). -->
  <div
    class="pane-header relative flex shrink-0 items-stretch border-b border-[var(--bn-border)] bg-base-200"
    bind:offsetHeight={headerHeight}
  >
    <TabScroller
      label={$_('parallel.tabs')}
      active={mainSelected ? MAIN_TAB : pane.activeKey}
      bind:viewport={tablist}
    >
      {#if shared && service}
        <!-- The main text: always first, and never closed here. -->
        <div class={['ptab main', mainSelected && 'on']} role="presentation">
          <button
            type="button"
            role="tab"
            data-key={MAIN_TAB}
            aria-selected={mainSelected}
            class="ptab-label"
            onclick={() => pane.showMain()}
            >{abbreviationOf(service.moduleId)}</button
          >
        </div>
      {/if}
      {#each pane.tabs as tab (tab.key)}
        {@const selected = tab.key === pane.activeKey && !mainSelected}
        <div
          class={['ptab', selected && 'on']}
          role="presentation"
          oncontextmenu={(event) => {
            event.preventDefault();
            openTabMenu(tab.key, event.currentTarget);
          }}
          onauxclick={(event) => {
            if (event.button !== 1) return;
            event.preventDefault();
            pane.close(tab.key);
          }}
        >
          <button
            type="button"
            role="tab"
            aria-selected={selected}
            aria-haspopup="menu"
            aria-keyshortcuts="Shift+F10"
            class="ptab-label"
            data-tip={tip(tab)}
            onclick={() => pane.select(tab.key)}
            onkeydown={(event) => onTabKey(event, tab.key)}
            >{#if tab.kind === 'lexicon'}{abbreviationOf(tab.moduleId)} ·
              <span
                lang={tab.place.headwordLang}
                dir={isRtl(tab.place.headwordLang) ? 'rtl' : undefined}
                class="text-[1.1em] font-normal"
                >{tab.place.headword ?? tab.place.value}</span
              >{:else}{title(tab)}{/if}</button
          >
          <button
            type="button"
            class="btn btn-ghost btn-xs btn-square"
            aria-label={$_('parallel.close-tab', {
              values: { title: title(tab) },
            })}
            onclick={() => pane.close(tab.key)}
          >
            <X size={14} />
          </button>
        </div>
      {/each}
    </TabScroller>
    <button
      type="button"
      class="flex w-11 shrink-0 cursor-pointer items-center justify-center text-primary hover:bg-base-100/60"
      aria-label={$_('parallel.add')}
      aria-haspopup="menu"
      aria-expanded={menuOpen}
      onclick={(event) => {
        event.stopPropagation();
        menuOpen = !menuOpen;
      }}
    >
      <Plus size={16} />
    </button>
    <TipTooltip root={tablist} placement="bottom" />
    {#if menuOpen}
      <ModuleMenu
        {sections}
        label={$_('parallel.add')}
        class="top-11 left-0"
        onclose={() => (menuOpen = false)}
      />
    {/if}
  </div>

  <!-- Invisible, not removed, while the main text is shown over it, so
       its texts keep their places and keep in step. -->
  <div
    class="flex min-h-0 flex-1 flex-col"
    class:invisible={mainSelected}
    inert={mainSelected}
  >
    {#each pane.tabs as tab (tab.kind === 'text' ? tab.uid : tab.key)}
      {#if tab.kind === 'text'}
        <div
          class={[
            'flex min-h-0 flex-1',
            tab.key !== pane.activeKey && 'hidden',
          ]}
        >
          <ParallelText
            {tab}
            {pane}
            main={service}
            active={tab.key === pane.activeKey}
          />
        </div>
      {/if}
    {/each}
    {#if pane.active?.kind === 'text'}
      <!-- Shown above, kept loaded so each keeps its place. -->
    {:else if pane.active?.kind === 'lexicon'}
      {#key pane.active.key}
        <LexiconPanel tab={pane.active} {pane} {textMaxWidth} {service} />
      {/key}
    {:else if pane.active?.kind === 'notes' && service}
      <NotesPanel
        tab={pane.active}
        {service}
        {textMaxWidth}
        onFocusNote={(letter) => {
          if (pane.activeKey) pane.focusNote(pane.activeKey, letter);
          // A note's heading was clicked, and the main text goes to its
          // verse: in a narrow window, where they share this space, show it.
          pane.showMain();
        }}
      />
    {:else if pane.tabs.length === 0}
      <ParallelEmpty {pane} {service} />
    {/if}
  </div>
</section>
{#if tabMenu}
  {@const menuTab = pane.tabs.find((tab) => tab.key === tabMenu?.key)}
  {#if menuTab}
    {@const index = pane.tabs.findIndex((tab) => tab.key === menuTab.key)}
    <TabMenu
      anchor={tabMenu.anchor}
      title={title(menuTab)}
      hasOthers={pane.tabs.length > 1}
      hasAfter={index < pane.tabs.length - 1}
      onchoose={(choice) => chooseTab(menuTab.key, choice)}
      onclose={() => (tabMenu = undefined)}
    />
  {/if}
{/if}

<style>
  /* Flat tabs divided by rules, each its whole name wide (tab-scroller
     pages through them). Each draws the strip's rule below it, except the
     selected one, which takes the page colour and opens into its content. */
  .ptab {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    gap: 2px;
    padding-inline: 0.875rem 0.375rem;
    border-inline-end: 1px solid var(--bn-border);
    border-bottom: 1px solid var(--bn-border);
    color: var(--bn-muted);
    font-size: 0.875rem;
    white-space: nowrap;
  }
  .ptab:hover {
    color: var(--bn-strong);
  }
  .ptab.on {
    border-bottom-color: transparent;
    background: var(--color-base-100);
    color: var(--bn-strong);
    font-weight: 600;
  }
  /* The main text's tab has no close button, so its label takes the
     padding at both ends. */
  .ptab.main {
    padding-inline-end: 0.875rem;
  }
  .ptab-label {
    height: 100%;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
</style>
