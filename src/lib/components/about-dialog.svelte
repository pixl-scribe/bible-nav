<script lang="ts">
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

<dialog bind:this={dialog} class="modal">
  <div class="modal-box">
    <div class="flex items-center">
      <AppLogo ornate class="size-28 shrink-0" />
      <div class="flex flex-col ml-6 space-y-1">
        <h1 class="text-2xl font-bold">{$_('common.app-name')}</h1>
        <p>{$_('about.version-label')} {appVersion}</p>
        <p class="text-base-content/40 text-sm/6">
          {$_('about.copyright', {
            values: { copyrightYear: getCopyrightYear() },
          })}
          <a
            class="link hover-underline"
            href={licenseUrl}
            onclick={openLicense}
          >
            {licenseUrl}
          </a>
        </p>
      </div>
    </div>
    <div class="modal-action">
      <form method="dialog">
        <button class="btn btn-outline btn-primary">{$_('common.close')}</button
        >
      </form>
    </div>
  </div>
</dialog>
