<script lang="ts">
  /**
   * The parallel pane with no tabs, shown when the Parallel button opens it
   * (decided 2026-12-07; mockup "Parallel pane, show/hide and empty
   * state"): what can open beside the main text, as plain rows, Bibles
   * first (leaving out the main text's own), then notes, then "Get more
   * modules…". Picking one opens it at the verse in view. The + in the tab
   * strip offers the same.
   */
  import { _ } from 'svelte-i18n';
  import type BibleTextService from '$lib/services/reading/bible-text-service.svelte';
  import {
    textTabKey,
    type ParallelPane,
  } from '$lib/services/parallel/parallel-pane.svelte';
  import { parallelMenuSections } from '$lib/services/parallel/parallel-menu';
  import { moduleFolderService } from '$lib/services/modules/module-folder-service.svelte';
  import { modulesDialogService } from '$lib/services/modules/modules-dialog-service.svelte';
  import TipTooltip from '$lib/components/shared/tip-tooltip.svelte';

  let {
    pane,
    service,
  }: {
    pane: ParallelPane;
    /** The main pane's text. */
    service: BibleTextService | undefined;
  } = $props();

  const modules = $derived(moduleFolderService.status?.modules ?? []);

  const sections = $derived(
    parallelMenuSections(pane, service, modules, $_).map((section, index) => ({
      ...section,
      // Reading a Bible beside itself is rarely wanted; its notes stay.
      items:
        index === 0
          ? section.items.filter(
              (item) => !service || item.key !== textTabKey(service.moduleId)
            )
          : section.items,
    }))
  );

  let area = $state<HTMLElement>();

  const place = $derived(
    service?.sidInView ? service.formatChapterFromSid(service.sidInView) : ''
  );
</script>

<div bind:this={area} class="min-h-0 flex-1 overflow-y-auto px-6 py-5">
  <div class="flex max-w-xl flex-col gap-5">
    <h2 class="text-base font-normal text-[var(--bn-strong)]">
      {place
        ? $_('parallel.choose', { values: { place } })
        : $_('parallel.choose-any')}
    </h2>
    {#each sections as section (section.heading)}
      {#if section.items.length > 0}
        <div class="flex flex-col">
          <h3
            class="mb-1.5 text-xs tracking-[0.12em] text-[var(--bn-muted)] uppercase"
          >
            {section.heading}
          </h3>
          {#each section.items as item (item.key)}
            <button
              type="button"
              class="flex min-h-11 cursor-pointer items-center gap-3 border-b border-base-300 px-2.5 text-start text-sm hover:bg-base-300 focus-visible:bg-base-300"
              onclick={() => item.pick()}
            >
              <span class="w-12 shrink-0 font-bold text-[var(--bn-strong)]"
                >{item.abbreviation}</span
              >
              <span class="min-w-0 flex-1 truncate">{item.name}</span>
              {#if item.scope}
                <span
                  class="shrink-0 border border-[var(--bn-border)] px-1.5 text-xs text-[var(--bn-muted)]"
                  data-tip={item.scope.tip}
                  aria-label={item.scope.tip}>{item.scope.label}</span
                >
              {/if}
            </button>
          {/each}
        </div>
      {/if}
    {/each}
    <button
      type="button"
      class="quiet-link cursor-pointer self-start text-sm"
      onclick={() => modulesDialogService.open('download')}
    >
      {$_('module-menu.get-more')}
    </button>
    <p class="text-[0.8125rem] leading-relaxed text-[var(--bn-muted)]">
      {$_('parallel.choose-hint')}
    </p>
  </div>
</div>
<TipTooltip root={area} placement="bottom" />
