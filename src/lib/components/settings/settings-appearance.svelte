<script lang="ts">
  /** Settings, Appearance: how the page and its text look, and the title
   *  bar. */
  import { _ } from 'svelte-i18n';
  import SettingsChoices from './settings-choices.svelte';
  import SettingsPreview from './settings-preview.svelte';
  import {
    settingCheck,
    settingGrid,
    settingHelp,
    settingLabel,
  } from './settings-styles';
  import {
    THEMES,
    normalizeTheme,
    themeService,
  } from '$lib/services/settings/theme-service.svelte';
  import { RotateCcw } from '@lucide/svelte';
  import {
    DEFAULT_APPEARANCE,
    type AppSettings,
    type LineSpacing,
    type ReadingFont,
    TEXT_SIZES,
    type TextWidth,
  } from '$lib/services/settings/app-settings-service.svelte';
  import { readingStyle } from '$lib/services/settings/reading-style';
  import { windowFrame } from '$lib/services/app/window-frame.svelte';

  let {
    settings,
    save,
  }: {
    settings: AppSettings;
    save: (change: (settings: AppSettings) => void) => Promise<void>;
  } = $props();

  const style = $derived(readingStyle(settings));
  /** Every appearance choice is already the default. */
  const isDefault = $derived(
    normalizeTheme(settings.theme) === DEFAULT_APPEARANCE.theme &&
      style.font === DEFAULT_APPEARANCE.readingFont &&
      style.size === DEFAULT_APPEARANCE.textSize &&
      style.spacing === DEFAULT_APPEARANCE.lineSpacing &&
      (settings.textWidth ?? 'medium') === DEFAULT_APPEARANCE.textWidth
  );

  /** Puts back the designed look; the title bar choice stays as it is. */
  async function reset() {
    if (isDefault) return;
    await themeService.setTheme(DEFAULT_APPEARANCE.theme);
    await save((s) => {
      s.readingFont = DEFAULT_APPEARANCE.readingFont;
      s.textSize = DEFAULT_APPEARANCE.textSize;
      s.lineSpacing = DEFAULT_APPEARANCE.lineSpacing;
      s.textWidth = DEFAULT_APPEARANCE.textWidth;
    });
  }
  const fonts: ReadingFont[] = ['serif', 'sans'];
  const spacings: LineSpacing[] = ['close', 'normal', 'open'];
  const widths: TextWidth[] = ['narrow', 'medium', 'wide', 'full'];
</script>

<SettingsPreview />

<div class="{settingGrid} items-center gap-y-3.5">
  <span id="settings-theme" class={settingLabel}>{$_('settings.theme')}</span>
  <SettingsChoices
    name="settings-theme"
    labelledBy="settings-theme"
    options={THEMES}
    value={normalizeTheme(settings.theme)}
    onpick={(value) => themeService.setTheme(value)}
  >
    {#snippet item(value)}
      {#if value === 'system'}
        <span
          class="flex size-3.5 border border-[var(--bn-border)]"
          aria-hidden="true"
          ><span data-theme="day" class="flex-1 bg-base-100"></span><span
            data-theme="night"
            class="flex-1 bg-base-100"
          ></span></span
        >
      {:else}
        <span
          data-theme={value}
          class="flex size-3.5 border border-[var(--bn-border)] bg-base-100"
          aria-hidden="true"
          ><span class="ms-auto w-1/2 bg-primary"></span></span
        >
      {/if}
      {$_(`settings.theme.${value}`)}
    {/snippet}
  </SettingsChoices>

  <span id="settings-font" class={settingLabel}
    >{$_('settings.reading-font')}</span
  >
  <SettingsChoices
    name="settings-font"
    labelledBy="settings-font"
    options={fonts}
    value={style.font}
    onpick={(value) => save((s) => (s.readingFont = value))}
    itemClass={(value) =>
      `text-[0.9375rem] ${value === 'serif' ? 'font-serif' : 'font-sans'}`}
  >
    {#snippet item(value)}{$_(`settings.reading-font.${value}`)}{/snippet}
  </SettingsChoices>

  <span id="settings-size" class={settingLabel}>{$_('settings.text-size')}</span
  >
  <SettingsChoices
    name="settings-size"
    labelledBy="settings-size"
    options={TEXT_SIZES}
    value={style.size}
    onpick={(value) => save((s) => (s.textSize = value))}
    itemClass="min-w-13 justify-center"
  >
    {#snippet item(size)}{$_('settings.text-size.value', {
        values: { size },
      })}{/snippet}
  </SettingsChoices>

  <span id="settings-spacing" class={settingLabel}
    >{$_('settings.line-spacing')}</span
  >
  <SettingsChoices
    name="settings-spacing"
    labelledBy="settings-spacing"
    options={spacings}
    value={style.spacing}
    onpick={(value) => save((s) => (s.lineSpacing = value))}
  >
    {#snippet item(value)}{$_(`settings.line-spacing.${value}`)}{/snippet}
  </SettingsChoices>

  <span id="settings-width" class={settingLabel}
    >{$_('settings.text-width')}</span
  >
  <SettingsChoices
    name="settings-width"
    labelledBy="settings-width"
    options={widths}
    value={settings.textWidth ?? 'medium'}
    onpick={(value) => save((s) => (s.textWidth = value))}
  >
    {#snippet item(value)}{$_(`settings.text-width.${value}`)}{/snippet}
  </SettingsChoices>

  {#if windowFrame.platform !== 'macos'}
    <div class="col-span-2 my-1 h-px bg-base-300 max-narrow:col-span-1"></div>
    <span class="{settingLabel} self-start pt-px"
      >{$_('settings.title-bar')}</span
    >
    <div class="flex max-w-140 flex-col gap-1.5">
      <label class={settingCheck}>
        <input
          type="checkbox"
          class="checkbox checkbox-primary checkbox-sm"
          checked={windowFrame.systemTitleBar}
          onchange={(event) =>
            windowFrame.setSystemTitleBar(event.currentTarget.checked)}
        />
        {$_('settings.title-bar.system')}
      </label>
      <span class={settingHelp}>{$_('settings.title-bar.help')}</span>
    </div>
  {/if}
</div>

<!-- Quiet, at the foot: not a main action. Dimmed, never hidden, when
     there's nothing to reset (docs/style-guide.md, "Controls whose place
     matters don't move"). -->
<div class="flex justify-start border-t border-base-300 pt-4">
  <button
    type="button"
    class="flex h-9 items-center gap-2 px-1 text-sm {isDefault
      ? 'cursor-default text-[var(--bn-muted)] opacity-60'
      : 'cursor-pointer text-primary hover:underline'}"
    aria-disabled={isDefault}
    data-tip={isDefault ? $_('settings.reset.already') : undefined}
    onclick={reset}
  >
    <RotateCcw size={15} />
    {$_('settings.reset')}
  </button>
</div>
