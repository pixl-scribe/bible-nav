<!--
  The search block (docs/style-guide.md, "Layout"): one row spanning both
  panes, with the search box, the place control (which opens the reference
  picker) and Parallel. Everything below the search tabs belongs to it.
-->
<script lang="ts">
  import { Columns2, Search } from '@lucide/svelte';
  import { _ } from 'svelte-i18n';
  import BibleTextService from '$lib/services/bible-text-service.svelte.js';
  import type { AutoCompleteOption } from '$lib/model/auto-complete-option';
  import ModuleMenu, { type MenuSection } from './module-menu.svelte';
  import PlaceControl from './place-control.svelte';
  import ReferencePicker from './reference-picker.svelte';
  import TipTooltip from './tip-tooltip.svelte';

  let {
    bibleTextService,
    parallelOpen = false,
    onToggleParallel,
    parallelMenu,
  }: {
    bibleTextService: BibleTextService | undefined;
    parallelOpen?: boolean;
    onToggleParallel?: () => void;
    /**
     * While the parallel pane has no tabs, the Parallel button drops this
     * menu down (Bibles, then notes) instead of opening an empty pane; the
     * pick opens the pane. Otherwise the button shows or hides the pane.
     */
    parallelMenu?: MenuSection[];
  } = $props();

  let inputRef = $state<HTMLInputElement | undefined>(undefined);
  let picker = $state<ReferencePicker | undefined>();
  let searchBar = $state<HTMLElement | undefined>();
  let parallelMenuOpen = $state(false);
  const offersMenu = $derived(!parallelOpen && !!parallelMenu);

  function onParallelClick(event: MouseEvent) {
    if (offersMenu) {
      // Kept from reaching the window, where it would close the menu.
      event.stopPropagation();
      parallelMenuOpen = !parallelMenuOpen;
    } else {
      parallelMenuOpen = false;
      onToggleParallel?.();
    }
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

<svelte:window onpointerdown={onWindowPointerDown} />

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
        // Always just outlined, open or not and under the pointer too: the
        // open pane shows the state (maintainer 2026-12-06).
        'btn btn-outline btn-primary h-10 font-medium',
        'hover:border-primary hover:bg-transparent hover:text-primary',
      ]}
      data-tip={offersMenu
        ? $_('parallel.tip-open')
        : parallelOpen
          ? $_('parallel.tip-hide')
          : $_('parallel.tip-show')}
      aria-pressed={offersMenu ? undefined : parallelOpen}
      aria-haspopup={offersMenu ? 'menu' : undefined}
      aria-expanded={offersMenu ? parallelMenuOpen : undefined}
      onclick={onParallelClick}
    >
      <Columns2 size={18} />
      {$_('bible-text.parallel')}
    </button>
    {#if parallelMenuOpen && parallelMenu}
      <ModuleMenu
        sections={parallelMenu}
        label={$_('parallel.add')}
        class="top-14 right-2.5"
        onclose={() => (parallelMenuOpen = false)}
      />
    {/if}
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
            <span class="w-10 shrink-0 text-xs opacity-70">
              {$_(`autocomplete.${option.type}`)}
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
