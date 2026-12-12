import {
  type AppSettings,
  type LineSpacing,
  type ReadingFont,
  TEXT_SIZES,
  type TextSize,
  lineHeights,
} from './app-settings-service.svelte';

/** The reading settings with their defaults filled in, and unknown saved
 *  values (from a newer or older version) treated as the default. */
export function readingStyle(settings: AppSettings): {
  font: ReadingFont;
  size: TextSize;
  spacing: LineSpacing;
  redLetters: boolean;
} {
  const font: ReadingFont = settings.readingFont === 'sans' ? 'sans' : 'serif';
  const size = (TEXT_SIZES as readonly number[]).includes(
    settings.textSize ?? 0
  )
    ? (settings.textSize as TextSize)
    : 24;
  const spacing: LineSpacing =
    settings.lineSpacing && settings.lineSpacing in lineHeights
      ? settings.lineSpacing
      : 'normal';
  return { font, size, spacing, redLetters: settings.redLetters === true };
}

/**
 * Applies the reading settings to the whole page as CSS custom properties
 * on <html> (used by `reading-text` and `font-reading` in app.css), so both
 * panes, and every search, follow at once.
 */
export function applyReadingStyle(settings: AppSettings): void {
  const { font, size, spacing, redLetters } = readingStyle(settings);
  const root = document.documentElement;
  root.style.setProperty(
    '--bn-reading-font',
    font === 'sans' ? 'var(--font-reading-sans)' : 'var(--font-serif)'
  );
  root.style.setProperty('--bn-reading-size', `${size / 16}rem`);
  root.style.setProperty('--bn-reading-leading', `${lineHeights[spacing]}`);
  root.toggleAttribute('data-red-letters', redLetters);
}
