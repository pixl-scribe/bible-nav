<script lang="ts">
  import { Info, LibraryBig, Settings as SettingsIcon } from '@lucide/svelte';
  import { _ } from 'svelte-i18n';
  import SettingsDialog from './settings-dialog.svelte';
  import AboutDialog from './about-dialog.svelte';
  import ModulesDialog from './modules-dialog.svelte';
  import TipTooltip from './tip-tooltip.svelte';
  import { modulesDialogService } from '$lib/services/modules-dialog-service.svelte';
  import { windowFrame } from '$lib/services/window-frame.svelte';
  import WindowControls from './window-controls.svelte';

  let settingsDialog = $state<ReturnType<typeof SettingsDialog>>();
  let settingsDialogRef = $state<HTMLDialogElement>();
  let nav = $state<HTMLElement | undefined>();
  let aboutDialogRef = $state<HTMLDialogElement>();

  const button =
    'flex w-10 cursor-pointer items-center justify-center text-[var(--bn-muted)] hover:bg-base-300 hover:text-[var(--bn-strong)]';
</script>

<!-- Modules, Settings and About, in the title bar (docs/style-guide.md,
     "Title bar"). -->
<div class="flex shrink-0 items-stretch" bind:this={nav}>
  <button
    type="button"
    class={button}
    data-tip={$_('left-nav.modules')}
    aria-label={$_('left-nav.modules')}
    onclick={() => modulesDialogService.open()}
  >
    <LibraryBig size={18} />
  </button>
  <button
    type="button"
    class={button}
    data-tip={$_('left-nav.settings')}
    aria-label={$_('left-nav.settings')}
    onclick={() => settingsDialog?.open()}
  >
    <SettingsIcon size={18} />
  </button>
  <button
    type="button"
    class={button}
    data-tip={$_('left-nav.about')}
    aria-label={$_('left-nav.about')}
    onclick={() => aboutDialogRef?.showModal()}
  >
    <Info size={18} />
  </button>
  {#if windowFrame.ownButtons}
    <div class="my-2.5 w-px bg-[var(--bn-border)]"></div>
    <WindowControls />
  {/if}
</div>
<TipTooltip root={nav} placement="bottom" />

<SettingsDialog bind:this={settingsDialog} bind:dialog={settingsDialogRef} />

<AboutDialog bind:dialog={aboutDialogRef} />
<ModulesDialog bind:dialog={modulesDialogService.dialog} />
