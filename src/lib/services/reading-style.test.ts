import { describe, expect, it, vi } from 'vitest';
import type { AppSettings } from './app-settings-service.svelte';

vi.mock('@tauri-apps/plugin-store', () => ({ Store: {} }));

const { readingStyle } = await import('./reading-style');

const base: AppSettings = {
  theme: 'system',
  locale: 'system',
  lastSearch: '',
  lastVerseSid: 'GEN 1:1',
  groupingMode: 'paragraph',
};

describe('readingStyle', () => {
  it('fills in the defaults for settings saved before these existed', () => {
    expect(readingStyle(base)).toEqual({
      font: 'serif',
      size: 24,
      spacing: 'normal',
      redLetters: false,
    });
  });

  it('keeps chosen values', () => {
    expect(
      readingStyle({
        ...base,
        readingFont: 'sans',
        textSize: 28,
        lineSpacing: 'open',
        redLetters: true,
      })
    ).toEqual({ font: 'sans', size: 28, spacing: 'open', redLetters: true });
  });

  it('treats unknown saved values as the defaults', () => {
    const odd = {
      ...base,
      readingFont: 'mono',
      textSize: 23,
      lineSpacing: 'double',
    } as unknown as AppSettings;
    expect(readingStyle(odd)).toMatchObject({
      font: 'serif',
      size: 24,
      spacing: 'normal',
    });
  });
});
