<script lang="ts">
  /**
   * The Modules dialog, opened from the left nav: the modules installed in
   * the folder, and modules to download. Nothing in it goes online until
   * the reader presses a check button. In a narrow window it fills the
   * window, like the other screens the reader works in (docs/style-guide.md,
   * "One narrow breakpoint").
   */
  import { X } from '@lucide/svelte';
  import { tick } from 'svelte';
  import { _ } from 'svelte-i18n';
  import ModulesInstalled from './modules-installed.svelte';
  import ModulesDownload from './modules-download.svelte';
  import TipTooltip from '$lib/components/shared/tip-tooltip.svelte';
  import {
    modulesDialogService,
    type ModulesTab,
  } from '$lib/services/modules/modules-dialog-service.svelte';

  let { dialog = $bindable() }: { dialog: HTMLDialogElement | undefined } =
    $props();

  const tabs: ModulesTab[] = ['installed', 'download'];
  let box = $state<HTMLElement | undefined>();
  // The tab to show; "Get more modules…" opens the dialog on Download.
  const selected = $derived(modulesDialogService.tab);
  let tabList = $state<HTMLElement | undefined>();

  /** Left and Right (the other way round in a right-to-left interface),
   *  Home and End move between the tabs. */
  async function onTabKey(event: KeyboardEvent) {
    const at = tabs.indexOf(selected);
    const rtl = !!tabList && getComputedStyle(tabList).direction === 'rtl';
    const to =
      event.key === (rtl ? 'ArrowLeft' : 'ArrowRight')
        ? (at + 1) % tabs.length
        : event.key === (rtl ? 'ArrowRight' : 'ArrowLeft')
          ? (at + tabs.length - 1) % tabs.length
          : event.key === 'Home'
            ? 0
            : event.key === 'End'
              ? tabs.length - 1
              : -1;
    if (to < 0) return;
    event.preventDefault();
    modulesDialogService.tab = tabs[to];
    await tick();
    tabList?.querySelector<HTMLElement>('[aria-selected="true"]')?.focus();
  }
</script>

<!-- The same flat frame as Settings and About: square, ruled, a header with
     a square close button, over a light backdrop; in a narrow window it
     fills the window. -->
<dialog
  bind:this={dialog}
  class="modal bg-black/25"
  aria-labelledby="modules-title"
>
  <div
    bind:this={box}
    class="modal-box flex h-[85vh] max-h-[760px] w-11/12 max-w-3xl flex-col border border-[var(--bn-border)] p-0 shadow-none max-narrow:h-dvh max-narrow:max-h-none max-narrow:w-screen max-narrow:max-w-none max-narrow:border-0"
  >
    <div
      class="flex h-13 shrink-0 items-center justify-between border-b border-[var(--bn-border)] ps-5.5 pe-2"
    >
      <h2
        id="modules-title"
        class="text-lg font-semibold text-[var(--bn-strong)]"
      >
        {$_('modules.title')}
      </h2>
      <form method="dialog">
        <button
          class="flex size-10 cursor-pointer items-center justify-center text-[var(--bn-muted)] hover:bg-base-300 hover:text-[var(--bn-strong)]"
          aria-label={$_('common.close')}
        >
          <X size={18} />
        </button>
      </form>
    </div>

    <!-- Flat tabs on a strip, as in Settings and the parallel pane: the
         selected one takes the page colour and joins its content. -->
    <div
      bind:this={tabList}
      role="tablist"
      aria-label={$_('modules.tabs')}
      tabindex="-1"
      class="flex h-11 shrink-0 border-b border-[var(--bn-border)] bg-base-200"
      onkeydown={onTabKey}
    >
      {#each tabs as tab (tab)}
        {@const on = selected === tab}
        <button
          type="button"
          role="tab"
          id="modules-tab-{tab}"
          aria-selected={on}
          aria-controls="modules-panel-{tab}"
          tabindex={on ? 0 : -1}
          class={[
            'flex h-11 cursor-pointer items-center border-e border-[var(--bn-border)] px-4 text-sm',
            on
              ? '-mb-px bg-base-100 font-semibold text-[var(--bn-strong)]'
              : 'text-[var(--bn-muted)] hover:text-[var(--bn-strong)]',
          ]}
          onclick={() => (modulesDialogService.tab = tab)}
        >
          {$_(`modules.tab.${tab}`)}
        </button>
      {/each}
    </div>

    <div class="flex min-h-0 flex-1 flex-col gap-4 p-6 max-narrow:p-4">
      <div
        role="tabpanel"
        id="modules-panel-{selected}"
        aria-labelledby="modules-tab-{selected}"
        class="flex-1 min-h-0 flex flex-col"
      >
        {#if selected === 'installed'}
          <ModulesInstalled />
        {:else}
          <ModulesDownload />
        {/if}
      </div>
    </div>
  </div>
  <form method="dialog" class="modal-backdrop">
    <button tabindex="-1">{$_('common.close')}</button>
  </form>
  <!-- Inside the dialog, so it shows above it. -->
  <TipTooltip root={box} boundary={box} />
</dialog>
