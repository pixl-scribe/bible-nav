import { Store } from '@tauri-apps/plugin-store';
import debounce from '$lib/services/shared/debounce';
/** How the reading pane groups text: in paragraphs, or verse by verse. */
export type GroupingMode = 'verse' | 'paragraph';

/** How wide the reading column may grow. */
export type TextWidth = 'narrow' | 'medium' | 'wide' | 'full';

/**
 * The widest the reading column grows, in characters of the text's own font
 * (`ch`), so it holds about that many characters per line. Full has no limit.
 * The column is centered, and lines keep a ragged end (no justification).
 */
export const textMaxWidths: Record<TextWidth, string> = {
  narrow: '55ch',
  medium: '70ch',
  wide: '90ch',
  full: 'none',
};

/**
 * EB Garamond's "0" is 0.48 of the font size (measured from the bundled
 * font), so this is the width of one `ch` in EB Garamond.
 */
const GARAMOND_CH = 0.48;

/**
 * The reading column's width: the same number of `ch` as `textMaxWidths`,
 * always measured in EB Garamond, so choosing IBM Plex Sans (whose "0" is
 * 0.6 of the font size) changes the letters, not the column. It still
 * scales with the text size (`em`).
 */
export function readingColumnWidth(width: TextWidth): string {
  const ch = textMaxWidths[width];
  if (ch === 'none') return ch;
  return `calc(${parseFloat(ch)} * ${GARAMOND_CH}em)`;
}

/** The font for Bible text and lexicon and note entries. */
export type ReadingFont = 'serif' | 'sans';

/** The sizes offered for Bible text, in CSS pixels. */
export const TEXT_SIZES = [20, 22, 24, 26, 28] as const;
export type TextSize = (typeof TEXT_SIZES)[number];

/** Space between lines of Bible text. */
export type LineSpacing = 'close' | 'normal' | 'open';

/** The line height for each spacing (Greek adds a little: app.css). */
export const lineHeights: Record<LineSpacing, number> = {
  close: 1.1,
  normal: 1.2,
  open: 1.4,
};

export interface AppSettings {
  theme: string;
  locale: string;
  lastSearch: string;
  lastVerseSid: string;
  groupingMode: GroupingMode;
  /** Missing from settings saved before it existed; medium is the default. */
  textWidth?: TextWidth;
  /** The system's title bar instead of the app's own; off if missing. */
  systemTitleBar?: boolean;
  /** Missing from older settings: serif, 24px, normal, no red letters. */
  readingFont?: ReadingFont;
  textSize?: TextSize;
  lineSpacing?: LineSpacing;
  /** The words of Jesus in red (from a 1901 edition, not the 1769 text). */
  redLetters?: boolean;
}

/** The designed look: what Settings' "Reset to default appearance" puts
 *  back (the title bar choice is left alone). */
export const DEFAULT_APPEARANCE = {
  theme: 'system',
  readingFont: 'serif',
  textSize: 24,
  lineSpacing: 'normal',
  textWidth: 'medium',
} as const satisfies Partial<AppSettings>;

const defaultSettings: AppSettings = {
  ...DEFAULT_APPEARANCE,
  // Follows the computer's language when the app has it (i18n-service).
  locale: 'system',
  lastSearch: '',
  lastVerseSid: 'GEN 1:1', // sid = verse start identifier. See https://ubsicap.github.io/usx/elements.html#verse
  groupingMode: 'paragraph',
  redLetters: false,
};

class AppSettingsService {
  private _settings = $state<AppSettings | undefined>(undefined);
  private _isLoading = $state(false);
  private _store: Store | undefined = undefined;

  public saveLastSearchDebounced = debounce((verseSid: string) => {
    this.saveLastSearch(verseSid).then(() => {});
  }, 200);

  public saveLastVerseSidDebounced = debounce((verseSid: string) => {
    this.saveLastVerseSid(verseSid).then(() => {});
  }, 2000);

  public get isLoading(): boolean {
    return this._isLoading.valueOf();
  }

  public get groupingMode(): GroupingMode {
    return this._settings?.groupingMode ?? 'paragraph';
  }

  public get textWidth(): TextWidth {
    return this._settings?.textWidth ?? 'medium';
  }

  public async getSettings(): Promise<AppSettings> {
    if (this._settings === undefined) {
      this._settings = await this.fetchSettings();
    }
    return this._settings;
  }

  public async saveSettings(settings: AppSettings): Promise<void> {
    this._isLoading = true;
    await this._store?.set('settings', settings);
    this._isLoading = false;
    this._settings = settings;
  }

  private async saveLastSearch(search: string): Promise<void> {
    const settings = await this.getSettings();
    settings.lastSearch = search;
    return this.saveSettings(settings);
  }

  private async saveLastVerseSid(verseSid: string): Promise<void> {
    const settings = await this.getSettings();
    settings.lastVerseSid = verseSid;
    return this.saveSettings(settings);
  }

  private async fetchSettings(): Promise<AppSettings> {
    this._isLoading = true;
    this._store = await Store.load('settings.json');
    let settings = await this._store.get<AppSettings>('settings');
    if (!settings) {
      await this._store.set('settings', defaultSettings);
      settings = defaultSettings;
    }
    this._isLoading = false;
    return settings;
  }
}

export const appSettingsService = new AppSettingsService();
