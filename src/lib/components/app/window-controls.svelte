<script lang="ts">
  /**
   * The app's own minimise, maximise (or restore) and close buttons, at the
   * end of the title bar on Windows and Linux: square and quiet, close
   * included (the same hover as the other buttons, not red). Not drawn on
   * macOS (its own buttons sit over the bar), under a
   * tiling window manager, or when the system title bar is chosen.
   */
  import { Copy, Minus, Square, X } from '@lucide/svelte';
  import { _ } from 'svelte-i18n';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { windowFrame } from '$lib/services/app/window-frame.svelte';

  const button =
    'flex w-11 cursor-pointer items-center justify-center text-[var(--bn-muted)]';
</script>

<div class="flex shrink-0 items-stretch">
  <button
    type="button"
    class="{button} hover:bg-base-300 hover:text-[var(--bn-strong)]"
    aria-label={$_('window.minimize')}
    data-tip={$_('window.minimize')}
    onclick={() => getCurrentWindow().minimize()}
  >
    <Minus size={16} />
  </button>
  <button
    type="button"
    class="{button} hover:bg-base-300 hover:text-[var(--bn-strong)]"
    aria-label={windowFrame.maximized
      ? $_('window.restore')
      : $_('window.maximize')}
    data-tip={windowFrame.maximized
      ? $_('window.restore')
      : $_('window.maximize')}
    onclick={() => getCurrentWindow().toggleMaximize()}
  >
    {#if windowFrame.maximized}
      <Copy size={14} class="-scale-x-100" />
    {:else}
      <Square size={14} />
    {/if}
  </button>
  <button
    type="button"
    class="{button} hover:bg-base-300 hover:text-[var(--bn-strong)]"
    aria-label={$_('window.close')}
    data-tip={$_('window.close')}
    onclick={() => getCurrentWindow().close()}
  >
    <X size={18} />
  </button>
</div>
