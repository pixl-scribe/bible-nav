import { describe, expect, it } from 'vitest';
import { normalizeTheme } from './theme-service.svelte';

describe('normalizeTheme', () => {
  it('keeps the themes this version has', () => {
    for (const theme of ['system', 'night', 'day', 'paper'])
      expect(normalizeTheme(theme)).toBe(theme);
  });

  it('treats a missing or retired theme as system', () => {
    for (const theme of [undefined, '', 'default', 'dark', 'light', 'retro'])
      expect(normalizeTheme(theme)).toBe('system');
  });
});
