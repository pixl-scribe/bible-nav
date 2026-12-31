/// <reference types="vite/client" />
import { register, locale, init } from 'svelte-i18n';
import { appSettingsService } from './app-settings-service.svelte';

const fallbackLocale = 'en-US';

/** An interface language: its locale file's code and its name in itself
 *  (never translated: a reader looks for their own language's name). A
 *  `draft` is machine-translated and not yet checked by a native speaker
 *  (docs/translating.md), so only development builds offer it. */
export interface Language {
  code: string;
  name: string;
  draft?: boolean;
}

export const LANGUAGES: readonly Language[] = [
  { code: 'en-US', name: 'English' },
  { code: 'de', name: 'Deutsch', draft: true },
  { code: 'es', name: 'Español', draft: true },
  { code: 'fr', name: 'Français', draft: true },
  { code: 'ru', name: 'Русский', draft: true },
  { code: 'ja', name: '日本語', draft: true },
  { code: 'ko', name: '한국어', draft: true },
  { code: 'zh-Hans', name: '简体中文', draft: true },
];

/** The languages this build offers: drafts only in development builds. */
export const OFFERED_LANGUAGES: readonly Language[] = LANGUAGES.filter(
  (language) => !language.draft || import.meta.env.DEV
);

/** The pseudo-locale for checking that every string is translated; offered
 *  only in development builds. */
export const PSEUDO_LOCALE = 'en-XA';

/** Whether this build offers the pseudo-locale. */
export const offersPseudoLocale = import.meta.env.DEV;

/**
 * The app's language for the computer's preferred languages: the first that
 * matches exactly ("pt-BR"), else by language alone ("pt"), else English.
 */
export function systemLocale(
  preferred: readonly string[],
  available: readonly string[] = OFFERED_LANGUAGES.map(
    (language) => language.code
  )
): string {
  const lower = available.map((code) => code.toLowerCase());
  for (const wanted of preferred) {
    const exact = lower.indexOf(wanted.toLowerCase());
    if (exact >= 0) return available[exact];
    const base = wanted.split('-')[0].toLowerCase();
    const byLanguage = lower.findIndex((code) => code.split('-')[0] === base);
    if (byLanguage >= 0) return available[byLanguage];
  }
  return fallbackLocale;
}

/** The locale a saved setting means now: "system" (or a language this
 *  build doesn't offer) follows the computer. */
export function resolveLocale(
  setting: string | undefined,
  preferred: readonly string[]
): string {
  if (setting === PSEUDO_LOCALE && offersPseudoLocale) return PSEUDO_LOCALE;
  if (OFFERED_LANGUAGES.some((language) => language.code === setting)) {
    return setting as string;
  }
  return systemLocale(preferred);
}

function preferredLanguages(): readonly string[] {
  return typeof navigator === 'undefined' ? [] : navigator.languages;
}

export default class I18nService {
  public static async initialize() {
    register('en-US', () => import('../../../locales/en-US.json'));
    register('en-XA', () => import('../../../locales/en-XA.json'));
    register('de', () => import('../../../locales/de.json'));
    register('es', () => import('../../../locales/es.json'));
    register('fr', () => import('../../../locales/fr.json'));
    register('ru', () => import('../../../locales/ru.json'));
    register('ja', () => import('../../../locales/ja.json'));
    register('ko', () => import('../../../locales/ko.json'));
    register('zh-Hans', () => import('../../../locales/zh-Hans.json'));

    init({
      fallbackLocale,
      initialLocale: fallbackLocale,
    });

    const settings = await appSettingsService.getSettings();
    await I18nService.setLocale(settings.locale);
  }

  /** The language "System" stands for on this computer. */
  public static systemLocale(): string {
    return systemLocale(preferredLanguages());
  }

  /** Saves the setting ("system" or a language code) and applies it. */
  public static async setLocale(setting: string) {
    const settings = await appSettingsService.getSettings();
    settings.locale = setting;
    await appSettingsService.saveSettings(settings);
    const shown = resolveLocale(setting, preferredLanguages());
    locale?.set(shown);
    document.documentElement.lang = shown;
  }
}
