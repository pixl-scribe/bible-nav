<script lang="ts">
  import { X } from '@lucide/svelte';
  import { _ } from 'svelte-i18n';
  import { onMount } from 'svelte';
  import { getVersion } from '@tauri-apps/api/app';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import AppLogo from './app-logo.svelte';

  let { dialog = $bindable() }: { dialog: HTMLDialogElement | undefined } =
    $props();

  let appVersion = $state('');

  function getCopyrightYear(): string {
    const copyStart = 2026;
    const currentYear = new Date().getFullYear();
    if (currentYear > copyStart) {
      return `${copyStart}-${currentYear}`;
    }
    return `${copyStart}`;
  }

  const licenseUrl =
    'https://github.com/pixl-scribe/bible-nav/blob/master/LICENSE';

  async function openLicense(event: MouseEvent) {
    event.preventDefault();
    await openUrl(licenseUrl);
  }

  onMount(async () => {
    try {
      appVersion = await getVersion();
    } catch (err) {
      console.error('Failed to get version', err);
    }
  });
</script>

<!-- The same flat look as Settings and Modules: square, ruled, a header
     with a close button, over a light backdrop. The logo is top-aligned with
     the app's name, so it stays put however long the text below runs. -->
<dialog
  bind:this={dialog}
  class="modal bg-black/25"
  aria-labelledby="about-title"
>
  <div
    class="modal-box flex w-11/12 max-w-xl flex-col border border-[var(--bn-border)] p-0 shadow-none"
  >
    <div
      class="flex h-13 shrink-0 items-center justify-between border-b border-[var(--bn-border)] ps-5.5 pe-2"
    >
      <h2
        id="about-title"
        class="text-lg font-semibold text-[var(--bn-strong)]"
      >
        {$_('about.title')}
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

    <div class="flex items-start gap-6 px-6 py-6">
      <AppLogo ornate class="size-28 shrink-0" />
      <div class="flex min-w-0 flex-col gap-2">
        <h3
          class="text-2xl leading-tight font-semibold text-[var(--bn-strong)]"
        >
          {$_('common.app-name')}
        </h3>
        <p class="text-sm text-[var(--bn-muted)]">
          {$_('about.version-label')}
          {appVersion}
        </p>
        <p class="mt-2 text-[0.8125rem] leading-normal text-[var(--bn-muted)]">
          {$_('about.copyright', {
            values: { copyrightYear: getCopyrightYear() },
          })}
          <a
            class="quiet-link break-all"
            href={licenseUrl}
            onclick={openLicense}>{licenseUrl}</a
          >
        </p>
      </div>
    </div>
  </div>
  <form method="dialog" class="modal-backdrop">
    <button tabindex="-1">{$_('common.close')}</button>
  </form>
</dialog>
