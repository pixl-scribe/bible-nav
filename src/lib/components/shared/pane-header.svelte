<!--
  A pane's header row (docs/style-guide.md, "Layout"): its Bible selector,
  then what the pane shows (the main text's search summary, or a parallel
  text's place). Every pane header has the same height, so their rules form
  one line across the window.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import BibleTextService from '$lib/services/reading/bible-text-service.svelte.js';
  import ModuleSelector from '$lib/components/modules/module-selector.svelte';

  let {
    bibleTextService,
    selectorLabel,
    onSelectModule,
    children,
  }: {
    bibleTextService: BibleTextService | undefined;
    /** What the selector chooses for, such as "Bible for this search". */
    selectorLabel: string;
    onSelectModule: (moduleId: string) => void;
    /** Shown after the selector. */
    children?: Snippet;
  } = $props();
</script>

<div
  class="pane-header flex shrink-0 items-center gap-4 border-b border-base-300 px-2.5 text-sm text-[var(--bn-muted)]"
>
  {#if bibleTextService}
    <ModuleSelector
      moduleId={bibleTextService.moduleId}
      name={bibleTextService.moduleName}
      abbreviation={bibleTextService.moduleAbbreviation}
      version={bibleTextService.moduleVersion}
      label={selectorLabel}
      onselect={onSelectModule}
    />
  {/if}
  {@render children?.()}
</div>
