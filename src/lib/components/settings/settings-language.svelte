<script lang="ts">
  /** Settings, Language: the language of the app itself. "System", the
   *  default, follows the computer's language (i18n-service). */
  import { _ } from 'svelte-i18n';
  import { settingGrid, settingHelp, settingLabel } from './settings-styles';
  import I18nService, {
    OFFERED_LANGUAGES,
    PSEUDO_LOCALE,
    offersPseudoLocale,
  } from '$lib/services/settings/i18n-service.svelte';
  import type { AppSettings } from '$lib/services/settings/app-settings-service.svelte';

  let { settings }: { settings: AppSettings } = $props();

  /** Machine-translated languages not yet checked by a native speaker,
   *  offered only in development builds. */
  const drafts = OFFERED_LANGUAGES.filter((language) => language.draft);

  /** The language "System" stands for here, in its own name. */
  const systemName =
    OFFERED_LANGUAGES.find(
      (language) => language.code === I18nService.systemLocale()
    )?.name ?? 'English';
</script>

<div class="{settingGrid} items-start gap-y-5.5">
  <label for="settings-language" class="{settingLabel} pt-2"
    >{$_('settings.language')}</label
  >
  <div class="flex max-w-140 flex-col gap-2">
    <select
      id="settings-language"
      class="select w-80 max-narrow:w-full max-narrow:max-w-80"
      onchange={(event) => I18nService.setLocale(event.currentTarget.value)}
    >
      <option value="system" selected={settings.locale === 'system'}
        >{$_('settings.language.system', {
          values: { language: systemName },
        })}</option
      >
      {#each OFFERED_LANGUAGES.filter((language) => !language.draft) as language (language.code)}
        <option
          value={language.code}
          lang={language.code}
          selected={settings.locale === language.code}>{language.name}</option
        >
      {/each}
      {#if drafts.length > 0}
        <optgroup label={$_('settings.language.drafts')}>
          {#each drafts as language (language.code)}
            <option
              value={language.code}
              lang={language.code}
              selected={settings.locale === language.code}
              >{language.name}</option
            >
          {/each}
        </optgroup>
      {/if}
      {#if offersPseudoLocale}
        <optgroup label={$_('settings.language.testing')}>
          <option
            value={PSEUDO_LOCALE}
            selected={settings.locale === PSEUDO_LOCALE}
            >{$_('settings.language.en-XA')}</option
          >
        </optgroup>
      {/if}
    </select>
    <span class={settingHelp}>{$_('settings.language.help')}</span>
  </div>

  <span class="{settingLabel} pt-px">{$_('settings.language.modules')}</span>
  <span class="{settingHelp} max-w-140"
    >{$_('settings.language.modules.help')}</span
  >
</div>
