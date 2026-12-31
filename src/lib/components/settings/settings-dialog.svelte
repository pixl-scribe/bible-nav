<script lang="ts">
  /**
   * Settings (docs/style-guide.md, "Settings"): a large dialog with its
   * sections down the side. Every change applies at once and is saved;
   * there is no Save button, and the light backdrop lets the reader see the
   * page change behind the dialog. Each section is its own component
   * (settings-appearance, -reading, -language), and their choices are
   * joined groups of radio buttons (settings-choices.svelte).
   */
  import { X } from '@lucide/svelte';
  import { _ } from 'svelte-i18n';
  import { tick } from 'svelte';
  import SettingsAppearance from './settings-appearance.svelte';
  import SettingsReading from './settings-reading.svelte';
  import SettingsLanguage from './settings-language.svelte';
  import TipTooltip from '$lib/components/shared/tip-tooltip.svelte';
  import {
    type AppSettings,
    appSettingsService,
  } from '$lib/services/settings/app-settings-service.svelte';
  import { applyReadingStyle } from '$lib/services/settings/reading-style';

  let { dialog = $bindable() }: { dialog: HTMLDialogElement | undefined } =
    $props();

  type Section = 'appearance' | 'reading' | 'language';
  const sections: Section[] = ['appearance', 'reading', 'language'];
  let section = $state<Section>('appearance');
  let sectionList = $state<HTMLElement | undefined>();

  let settings = $state<AppSettings | undefined>();
  let box = $state<HTMLElement | undefined>();

  /** Opens the dialog on Appearance, with focus on its section tab. */
  export async function open(): Promise<void> {
    section = 'appearance';
    settings = await appSettingsService.getSettings();
    dialog?.showModal();
    await tick();
    focusSection();
  }

  function focusSection() {
    sectionList?.querySelector<HTMLElement>('[aria-selected="true"]')?.focus();
  }

  /** Changes a setting, saves it, and applies the reading style at once. */
  async function save(change: (settings: AppSettings) => void) {
    if (!settings) return;
    change(settings);
    await appSettingsService.saveSettings(settings);
    applyReadingStyle(settings);
  }

  /** Up and Down (and Home, End) move between sections, as in a tab list
   *  standing on its side. */
  async function onSectionKey(event: KeyboardEvent) {
    const at = sections.indexOf(section);
    const to =
      event.key === 'ArrowDown'
        ? (at + 1) % sections.length
        : event.key === 'ArrowUp'
          ? (at + sections.length - 1) % sections.length
          : event.key === 'Home'
            ? 0
            : event.key === 'End'
              ? sections.length - 1
              : -1;
    if (to < 0) return;
    event.preventDefault();
    section = sections[to];
    await tick();
    focusSection();
  }
</script>

<dialog
  bind:this={dialog}
  class="modal bg-black/25"
  aria-labelledby="settings-title"
>
  <div
    bind:this={box}
    class="modal-box flex h-[85vh] max-h-[640px] w-11/12 max-w-[960px] flex-col border border-[var(--bn-border)] p-0 shadow-none"
  >
    <div
      class="flex h-13 shrink-0 items-center justify-between border-b border-[var(--bn-border)] ps-5.5 pe-2"
    >
      <h2
        id="settings-title"
        class="text-lg font-semibold text-[var(--bn-strong)]"
      >
        {$_('settings.title')}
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

    <div class="flex min-h-0 flex-1">
      <div
        bind:this={sectionList}
        role="tablist"
        aria-orientation="vertical"
        aria-label={$_('settings.sections')}
        tabindex="-1"
        class="flex w-52 shrink-0 flex-col border-e border-[var(--bn-border)] bg-base-200 py-3"
        onkeydown={onSectionKey}
      >
        {#each sections as item (item)}
          {@const on = item === section}
          <button
            type="button"
            role="tab"
            id="settings-tab-{item}"
            aria-selected={on}
            aria-controls="settings-panel"
            tabindex={on ? 0 : -1}
            class="flex h-11 cursor-pointer items-center border-s-3 px-4.5 text-start text-sm {on
              ? 'border-primary bg-base-100 font-semibold text-[var(--bn-strong)]'
              : 'border-transparent text-[var(--bn-muted)] hover:text-[var(--bn-strong)]'}"
            onclick={() => (section = item)}
          >
            {$_(`settings.section.${item}`)}
          </button>
        {/each}
      </div>

      <div
        id="settings-panel"
        role="tabpanel"
        aria-labelledby="settings-tab-{section}"
        class="flex min-w-0 flex-1 flex-col gap-5 overflow-y-auto px-7.5 py-6"
      >
        <h3 class="text-base font-semibold text-[var(--bn-strong)]">
          {$_(`settings.section.${section}`)}
        </h3>

        {#if settings}
          {#if section === 'appearance'}
            <SettingsAppearance {settings} {save} />
          {:else if section === 'reading'}
            <SettingsReading {settings} {save} />
          {:else}
            <SettingsLanguage {settings} />
          {/if}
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
