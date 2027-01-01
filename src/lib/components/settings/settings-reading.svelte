<script lang="ts">
  /** Settings, Reading: how the text is laid out and marked. */
  import { _ } from 'svelte-i18n';
  import SettingsChoices from './settings-choices.svelte';
  import {
    settingCheck,
    settingGrid,
    settingHelp,
    settingLabel,
  } from './settings-styles';
  import type { AppSettings } from '$lib/services/settings/app-settings-service.svelte';
  import type { GroupingMode } from '$lib/services/reading/bible-text-service.svelte';
  import { readingStyle } from '$lib/services/settings/reading-style';

  let {
    settings,
    save,
  }: {
    settings: AppSettings;
    save: (change: (settings: AppSettings) => void) => Promise<void>;
  } = $props();

  const groupings: GroupingMode[] = ['paragraph', 'verse'];
</script>

<div class="{settingGrid} items-start gap-y-5.5">
  <span id="settings-group" class="{settingLabel} pt-2"
    >{$_('settings.group-by')}</span
  >
  <div class="flex max-w-140 flex-col gap-2">
    <SettingsChoices
      name="settings-group"
      labelledBy="settings-group"
      options={groupings}
      value={settings.groupingMode}
      onpick={(value) => save((s) => (s.groupingMode = value))}
    >
      {#snippet item(value)}{$_(`settings.group-by.${value}`)}{/snippet}
    </SettingsChoices>
    <span class={settingHelp}>{$_('settings.group-by.help')}</span>
  </div>

  <span class="{settingLabel} pt-px">{$_('settings.red-letters')}</span>
  <div class="flex max-w-140 flex-col gap-2">
    <label class={settingCheck}>
      <input
        type="checkbox"
        class="checkbox checkbox-primary checkbox-sm"
        checked={readingStyle(settings).redLetters}
        onchange={(event) =>
          save((s) => (s.redLetters = event.currentTarget.checked))}
      />
      {$_('settings.red-letters.show')}
    </label>
    <span class={settingHelp}>{$_('settings.red-letters.help')}</span>
  </div>
</div>
