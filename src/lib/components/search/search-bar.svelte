<!--
  The search block (docs/style-guide.md, "Layout"): one row spanning both
  panes, with the search box, the place control (which opens the reference
  picker) and Parallel. Everything below the search tabs belongs to it.
-->
<script lang="ts">
  import { Check, Columns2, Search } from '@lucide/svelte';
  import { _ } from 'svelte-i18n';
  import BibleTextService from '$lib/services/reading/bible-text-service.svelte.js';
  import type { AutoCompleteOption } from '$lib/model/auto-complete-option';
  import PlaceControl from './place-control.svelte';
  import ReferencePicker from './reference-picker.svelte';
  import TipTooltip from '$lib/components/shared/tip-tooltip.svelte';

  let {
    bibleTextService,
    parallelOpen = false,
    onToggleParallel,
  }: {
    bibleTextService: BibleTextService | undefined;
    parallelOpen?: boolean;
    /**
     * Shows or hides the parallel pane: the Parallel button's one job
     * (decided 2026-12-07). Texts are added with the pane's +, or, while it
     * has none, from the list the empty pane shows.
     */
    onToggleParallel?: () => void;
  } = $props();

  let inputRef = $state<HTMLInputElement | undefined>(undefined);
  let picker = $state<ReferencePicker | undefined>();
  let searchBar = $state<HTMLElement | undefined>();

  /**
   * Ctrl+\ (Cmd+\ on a Mac) shows or hides the parallel pane of the search
   * being shown, even from the search box.
   */
  function onWindowKey(event: KeyboardEvent) {
    if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) {
      return;
    }
    if (event.key !== '\\' || !onToggleParallel) return;
    // Hidden searches keep their panes; a dialog has the keyboard.
    if (!searchBar || searchBar.offsetParent === null) return;
    if (document.querySelector('dialog[open]')) return;
    event.preventDefault();
    onToggleParallel();
  }

  let searchInput = $state({
    get value() {
      return bibleTextService?.searchInput ?? '';
    },
    set value(val: string) {
      if (bibleTextService) {
        bibleTextService.searchInput = val;
      }
    },
  });

  /**
   * Escape first closes the suggestions, keeping the search (the combobox
   * pattern); with none showing, the search box clears itself, as a search
   * field does. Down brings closed suggestions back.
   */
  function handleSearchKeydown(event: KeyboardEvent) {
    switch (event.key) {
      case 'Escape':
        if (bibleTextService?.autoCompleteOpen) {
          // Kept from the search field, which would clear itself.
          event.preventDefault();
          bibleTextService.closeAutoComplete();
        }
        break;
      case 'ArrowUp':
        event.preventDefault();
        bibleTextService?.autoCompleteUp();
        break;
      case 'ArrowDown':
        event.preventDefault();
        if (bibleTextService && !bibleTextService.autoCompleteOpen) {
          bibleTextService.openAutoComplete();
        } else {
          bibleTextService?.autoCompleteDown();
        }
        break;
      case 'Enter':
        event.preventDefault();
        bibleTextService?.autoCompletePick();
        break;
    }
  }

  /** A click outside the search bar closes the suggestions. */
  function onWindowPointerDown(event: PointerEvent) {
    if (
      bibleTextService?.autoCompleteOpen &&
      searchBar &&
      !searchBar.contains(event.target as Node)
    ) {
      bibleTextService.closeAutoComplete();
    }
  }

  function onClickAutoComplete(option: AutoCompleteOption) {
    bibleTextService?.autoCompletePick(option);
    inputRef?.focus();
  }
</script>

<svelte:window onpointerdown={onWindowPointerDown} onkeydown={onWindowKey} />

<div
  class="@container relative flex w-full shrink-0 items-center gap-2.5 border-b border-[var(--bn-border)] p-2.5"
  bind:this={searchBar}
>
  <label
    class="input h-10 min-w-0 flex-1 border-[var(--bn-border)] bg-transparent"
  >
    <Search size={18} class="text-[var(--bn-muted)]" />
    <input
      type="search"
      required
      placeholder={$_('bible-text.search')}
      bind:this={inputRef}
      bind:value={searchInput.value}
      onkeydown={handleSearchKeydown}
    />
  </label>
  {#if bibleTextService}
    <!-- The main text's place, with the chapter arrows; the place (or
         Ctrl+G) opens the reference picker. -->
    <PlaceControl
      service={bibleTextService}
      onopenpicker={() => picker?.open()}
    />
  {/if}
  {#if onToggleParallel}
    <button
      type="button"
      class={[
        // Outlined, never solid green (maintainer 2026-12-06); while the
        // pane shows, a check and the selection fill say it's on.
        'btn btn-outline btn-primary h-10 font-medium @max-[700px]:px-3',
        'hover:border-primary hover:text-primary',
        parallelOpen ? 'bg-base-300 hover:bg-base-300' : 'hover:bg-transparent',
      ]}
      data-tip={parallelOpen
        ? $_('parallel.tip-hide')
        : $_('parallel.tip-show')}
      aria-pressed={parallelOpen}
      aria-keyshortcuts="Control+\"
      onclick={() => onToggleParallel()}
    >
      {#if parallelOpen}<Check
          size={16}
          strokeWidth={2.5}
          class="@max-[700px]:hidden"
        />{/if}
      <Columns2 size={18} />
      <!-- In a narrow search row (under about 700px, docs/style-guide.md)
           the icon stands alone, and the fill alone says the pane is shown;
           the word stays for screen readers, and the tooltip still says what
           the button does. -->
      <span class="@max-[700px]:sr-only">{$_('bible-text.parallel')}</span>
    </button>
  {/if}
  {#if bibleTextService && bibleTextService.autoCompleteOptions.length > 0}
    <!-- Books first, then words; each says what it opens. -->
    <ul
      class="menu menu-sm absolute top-13 left-2.5 z-40 w-72 border border-[var(--bn-border)] bg-base-100"
    >
      {#each bibleTextService.autoCompleteOptions as option, i (i)}
        <li class={[option.selected && 'bg-primary text-primary-content']}>
          <button
            class="flex items-baseline gap-2"
            onclick={() => onClickAutoComplete(option)}
          >
            <span
              class="min-w-10 shrink-0 text-xs whitespace-nowrap opacity-70"
            >
              {$_(
                option.type === 'ref'
                  ? 'autocomplete.book'
                  : `autocomplete.${option.type}`
              )}
            </span>
            <span class="flex-1 font-semibold">{option.value}</span>
            {#if option.count !== undefined}
              <span class="text-xs opacity-70">
                {option.type === 'ref'
                  ? $_('autocomplete.chapters', {
                      values: { count: option.count },
                    })
                  : $_('autocomplete.verses', {
                      values: { count: option.count },
                    })}
              </span>
            {/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>
<!-- The Parallel button's tooltip. -->
<TipTooltip root={searchBar} placement="bottom" />
{#if bibleTextService}
  <!-- Outside the row above: a dialog still inherits text styles from where
       it sits in the page. -->
  <ReferencePicker bind:this={picker} service={bibleTextService} />
{/if}
