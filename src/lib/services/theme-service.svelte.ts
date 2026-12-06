import { appSettingsService } from './app-settings-service.svelte';

/** The themes defined in app.css, plus "system". */
export const THEMES = ['system', 'night', 'day', 'paper'] as const;
export type Theme = (typeof THEMES)[number];

/** A saved theme this version doesn't have (an older DaisyUI theme such as
 *  "dark" or "retro") counts as "system". */
export function normalizeTheme(theme: string | undefined): Theme {
  return (THEMES as readonly string[]).includes(theme ?? '')
    ? (theme as Theme)
    : 'system';
}

/** "system" removes data-theme, so app.css's CSS picks Day, or Night when
 *  the system prefers dark, and follows the system as it changes. */
function apply(theme: Theme): void {
  const root = document.documentElement;
  if (theme === 'system') root.removeAttribute('data-theme');
  else root.setAttribute('data-theme', theme);
}

class ThemeService {
  public async loadTheme(): Promise<void> {
    const settings = await appSettingsService.getSettings();
    apply(normalizeTheme(settings.theme));
  }

  public async setTheme(theme: string): Promise<void> {
    const settings = await appSettingsService.getSettings();
    settings.theme = normalizeTheme(theme);
    await appSettingsService.saveSettings(settings);
    apply(settings.theme as Theme);
  }
}

export const themeService = new ThemeService();
