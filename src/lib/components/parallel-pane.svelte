<script lang="ts">
  /**
   * A search's parallel pane: box tabs separated by short vertical rules (no
   * tray; the selected tab is a filled box with bold text), a + menu to add
   * tabs, and the selected tab's content. Tabs are parallel texts (another
   * Bible, following the main text), modules' Notes tabs, and lexicon tabs
   * (opened from a word, never from +).
   */
  import { Plus, X } from '@lucide/svelte';
  import { _ } from 'svelte-i18n';
  import type BibleTextService from '$lib/services/bible-text-service.svelte';
  import type {
    ParallelPane,
    ParallelTab,
  } from '$lib/services/parallel-pane.svelte';
  import { parallelMenuSections } from '$lib/services/parallel-menu';
  import {
    appSettingsService,
    textMaxWidths,
  } from '$lib/services/app-settings-service.svelte';
  import { moduleFolderService } from '$lib/services/module-folder-service.svelte';
  import NotesPanel from './notes-panel.svelte';
  import LexiconPanel from './lexicon-panel.svelte';
  import TipTooltip from './tip-tooltip.svelte';
  import { isRtl } from '$lib/services/lexicon-service';
  import ParallelText from './parallel-text.svelte';
  import ModuleMenu from './module-menu.svelte';

  let {
    pane,
    service,
  }: {
    pane: ParallelPane;
    /** The main pane's text. */
    service: BibleTextService | undefined;
  } = $props();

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
  >
    <div
      bind:this={tablist}
      role="tablist"
      aria-label={$_('parallel.tabs')}
      class="flex min-w-0 items-stretch"
    >
      {#each pane.tabs as tab (tab.key)}
        {@const selected = tab.key === pane.activeKey}
        <div class={['ptab', selected && 'on']}>
          <button
            type="button"
            role="tab"
            aria-selected={selected}
            class="ptab-label"
            data-tip={tip(tab)}
            onclick={() => pane.select(tab.key)}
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
    </div>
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

  {#each pane.tabs as tab (tab.kind === 'text' ? tab.uid : tab.key)}
    {#if tab.kind === 'text'}
      <div
        class={['flex min-h-0 flex-1', tab.key !== pane.activeKey && 'hidden']}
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
      }}
    />
  {:else}
    <div
      class="flex flex-1 items-center justify-center p-6 text-center text-sm text-base-content/60"
    >
      {$_('parallel.empty')}
    </div>
  {/if}
</section>

<style>
  /* Flat tabs divided by rules. The selected one takes the page colour and
     covers the strip's rule below it, so it opens into its content. */
  .ptab {
    display: flex;
    min-width: 0;
    align-items: center;
    gap: 2px;
    padding: 0 0.375rem 0 0.875rem;
    border-inline-end: 1px solid var(--bn-border);
    color: var(--bn-muted);
    font-size: 0.875rem;
    white-space: nowrap;
  }
  .ptab:hover {
    color: var(--bn-strong);
  }
  .ptab.on {
    margin-bottom: -1px;
    background: var(--color-base-100);
    color: var(--bn-strong);
    font-weight: 600;
  }
  .ptab-label {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    height: 100%;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
</style>
