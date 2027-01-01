import { MediaQuery } from 'svelte/reactivity';

/**
 * The app's one narrow breakpoint, for scripts: a window under 900 CSS
 * pixels (docs/style-guide.md, "Every screen works in a small window").
 * The same test as Tailwind's max-narrow: variant (--breakpoint-narrow in
 * app.css, 56.25rem); keep the two in step.
 *
 * CSS pixels: a desktop's text scaling zooms the page (WebKitGTK applies
 * GTK's text-scaling-factor), so on screen the window may be wider. A media
 * query follows the page's own layout, so it's right as soon as anything
 * opens and whenever the window changes size.
 */
export const narrowWindow = new MediaQuery('width < 56.25rem', false);
