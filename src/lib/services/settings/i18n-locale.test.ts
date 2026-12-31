import { describe, expect, it, vi } from 'vitest';

vi.mock('./app-settings-service.svelte', () => ({ appSettingsService: {} }));

const { systemLocale, resolveLocale } = await import('./i18n-service.svelte');

describe('systemLocale', () => {
  const available = ['en-US', 'pt-BR', 'de'];

  it('takes an exact match first', () => {
    expect(systemLocale(['pt-BR'], available)).toBe('pt-BR');
  });

  it('matches by language alone, ignoring case', () => {
    expect(systemLocale(['PT-pt'], available)).toBe('pt-BR');
    expect(systemLocale(['de-AT'], available)).toBe('de');
  });

  it('tries the preferred languages in order', () => {
    expect(systemLocale(['ko-KR', 'de-DE', 'en-US'], available)).toBe('de');
  });

  it('falls back to English', () => {
    expect(systemLocale(['ko-KR'], available)).toBe('en-US');
    expect(systemLocale([], available)).toBe('en-US');
  });
});

describe('resolveLocale', () => {
  it('follows the computer for "system" or an unknown language', () => {
    expect(resolveLocale('system', ['en-GB'])).toBe('en-US');
    expect(resolveLocale('xx-YY', ['en-GB'])).toBe('en-US');
    expect(resolveLocale(undefined, [])).toBe('en-US');
  });

  it('keeps a language the app has', () => {
    expect(resolveLocale('en-US', ['ko-KR'])).toBe('en-US');
  });
});
