<script lang="ts">
  import { Info, LibraryBig, Settings as SettingsIcon } from '@lucide/svelte';
  import { _ } from 'svelte-i18n';
  import SettingsDialog from '$lib/components/settings/settings-dialog.svelte';
  import AboutDialog from './about-dialog.svelte';
  import ModulesDialog from '$lib/components/modules/modules-dialog.svelte';
  import TipTooltip from '$lib/components/shared/tip-tooltip.svelte';
  import { modulesDialogService } from '$lib/services/modules/modules-dialog-service.svelte';
  import { windowFrame } from '$lib/services/app/window-frame.svelte';
  import WindowControls from './window-controls.svelte';

  let settingsDialog = $state<ReturnType<typeof SettingsDialog>>();
  let settingsDialogRef = $state<HTMLDialogElement>();
  let nav = $state<HTMLElement | undefined>();
  let aboutDialogRef = $state<HTMLDialogElement>();

  const button =
    'flex w-10 cursor-pointer items-center justify-center text-[var(--bn-muted)] hover:bg-base-300 hover:text-[var(--bn-strong)]';

  /** Whether the reader last used the mouse (or touch) or the keyboard. */
  let lastInput: 'pointer' | 'keyboard' = 'pointer';

  $effect(() => {
    const pointer = () => (lastInput = 'pointer');
    const keyboard = () => (lastInput = 'keyboard');
    window.addEventListener('pointerdown', pointer, true);
    window.addEventListener('keydown', keyboard, true);
    return () => {
      window.removeEventListener('pointerdown', pointer, true);
      window.removeEventListener('keydown', keyboard, true);
    };
  });

  /**
   * A closing dialog gives focus back to the button that opened it, which
   * keyboard readers need. After a mouse close, the focus ring there is only
   * noise, so the button lets go of focus; after Escape it keeps it.
   */
  function releaseFocusAfterMouseClose(dialog: HTMLDialogElement | undefined) {
    if (!dialog) return;
    const onClose = () => {
      const focused = document.activeElement;
      if (
        lastInput === 'pointer' &&
        focused instanceof HTMLElement &&
        nav?.contains(focused)
      ) {
        focused.blur();
      }
    };
    dialog.addEventListener('close', onClose);
    return () => dialog.removeEventListener('close', onClose);
  }

  $effect(() => releaseFocusAfterMouseClose(settingsDialogRef));
  $effect(() => releaseFocusAfterMouseClose(aboutDialogRef));
  $effect(() => releaseFocusAfterMouseClose(modulesDialogService.dialog));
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
