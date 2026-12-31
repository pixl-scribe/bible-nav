import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { appSettingsService } from '$lib/services/settings/app-settings-service.svelte';

/** Which system the app runs on, as Rust's `window_frame` command says. */
export type Platform = 'linux' | 'macos' | 'windows';

/**
 * The app's own title bar (docs/style-guide.md, "Title bar"): the search
 * tabs share the window's top row with the app's buttons and, on Windows
 * and Linux, its own window buttons. The system title bar can be chosen
 * instead in Settings. On macOS the system's own buttons sit over the bar
 * (`titleBarStyle: Overlay`, in `tauri.macos.conf.json`).
 */
class WindowFrame {
  public platform = $state<Platform>('linux');
  /** A tiling window manager places windows, so it has no window buttons. */
  public tiling = $state(false);
  /** The reader chose the system's title bar in Settings. */
  public systemTitleBar = $state(false);
  public maximized = $state(false);

  /** Our own minimise, maximise and close buttons are drawn. */
  public get ownButtons(): boolean {
    return this.platform !== 'macos' && !this.tiling && !this.systemTitleBar;
  }

  /**
   * The app draws its own resize edges: without the system's frame,
   * GNOME (and other Linux desktops) give the window none, and the web view
   * takes every click at its edges. Not when maximised, under a tiling
   * window manager (which sizes windows itself), or on macOS (which keeps
   * its own frame).
   */
  public get resizeEdges(): boolean {
    return (
      this.platform !== 'macos' &&
      !this.tiling &&
      !this.systemTitleBar &&
      !this.maximized
    );
  }

  /** Room left at the bar's start for macOS's own buttons. */
  public get macButtons(): boolean {
    return this.platform === 'macos' && !this.systemTitleBar;
  }

  /** Reads the system and the saved choice, and applies it. */
  public async load(): Promise<void> {
    try {
      const frame = await invoke<{ platform: Platform; tiling: boolean }>(
        'window_frame'
      );
      this.platform = frame.platform;
      this.tiling = frame.tiling;
      const settings = await appSettingsService.getSettings();
      await this.apply(settings.systemTitleBar ?? false);
      const window = getCurrentWindow();
      this.maximized = await window.isMaximized();
      await window.onResized(async () => {
        this.maximized = await window.isMaximized();
      });
    } catch (error) {
      console.error('Could not set up the title bar', error);
    }
  }

  /** Switches between the system's title bar and the app's own. */
  public async setSystemTitleBar(on: boolean): Promise<void> {
    const settings = await appSettingsService.getSettings();
    settings.systemTitleBar = on;
    await appSettingsService.saveSettings(settings);
    await this.apply(on);
  }

  private async apply(on: boolean): Promise<void> {
    this.systemTitleBar = on;
    const window = getCurrentWindow();
    if (this.platform === 'macos') {
      await window.setTitleBarStyle(on ? 'visible' : 'overlay');
    } else {
      await window.setDecorations(on);
    }
  }
}

export const windowFrame = new WindowFrame();
