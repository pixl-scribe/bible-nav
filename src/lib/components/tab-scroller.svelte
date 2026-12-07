<script lang="ts">
  /**
   * A row of tabs that never wraps or squeezes them (decided 2026-12-07,
   * after Vuetify's tab pagination): tabs keep their whole names on one
   * line, never cut short, and
   * when there are more than fit, an arrow appears at each end to page
   * through them. An arrow that can go no further is dimmed. The selected
   * tab, and any tab that gets keyboard focus, is scrolled into view, and
   * the mouse wheel scrolls the row. Shared by the search tabs and the
   * parallel pane's tabs.
   *
   * Tabs draw their own bottom rule (the selected one leaves it out, to
   * join its content); the row sits 1px over its strip's rule, so the two
   * line up.
   */
  import type { Snippet } from 'svelte';
  import { tick } from 'svelte';
  import { ChevronLeft, ChevronRight } from '@lucide/svelte';

  let {
    label,
    active,
    viewport = $bindable(),
    children,
  }: {
    /** The tab list's name, for screen readers. */
    label: string;
    /** The selected tab's key: when it changes, that tab is shown. */
    active: string | number | undefined;
    /** The element with role="tablist", which holds the tabs. */
    viewport?: HTMLElement;
    children: Snippet;
  } = $props();

  let overflowing = $state(false);
  let atStart = $state(true);
  let atEnd = $state(true);

  /** Where the row is scrolled to, whatever the direction of the text. */
  function measure() {
    if (!viewport) return;
    const { scrollLeft, scrollWidth, clientWidth } = viewport;
    overflowing = scrollWidth > clientWidth + 1;
    // In a right-to-left row scrollLeft runs from 0 down to negative.
    const travelled = Math.abs(scrollLeft);
    atStart = travelled < 1;
    atEnd = travelled + clientWidth >= scrollWidth - 1;
  }

  /** Scrolls the row just enough to show `tab` whole. */
  function reveal(tab: Element | null | undefined) {
    if (!viewport || !tab) return;
    const row = viewport.getBoundingClientRect();
    const box = tab.getBoundingClientRect();
    if (box.left < row.left) viewport.scrollBy({ left: box.left - row.left });
    else if (box.right > row.right) {
      viewport.scrollBy({ left: box.right - row.right });
    }
  }

  /** Pages toward the start (-1) or the end (1) of the row. */
  function page(toward: -1 | 1) {
    if (!viewport) return;
    const rtl = getComputedStyle(viewport).direction === 'rtl';
    const distance = viewport.clientWidth * 0.8 * toward * (rtl ? -1 : 1);
    viewport.scrollBy({ left: distance, behavior: 'smooth' });
  }

  // Watches the row's size and its tabs coming and going.
  $effect(() => {
    if (!viewport) return;
    const row = viewport;
    const resized = new ResizeObserver(measure);
    resized.observe(row);
    const changed = new MutationObserver(() => {
      for (const tab of row.children) resized.observe(tab);
      measure();
    });
    changed.observe(row, { childList: true, subtree: true });
    for (const tab of row.children) resized.observe(tab);
    // A vertical wheel scrolls the row sideways, toward its end.
    const onWheel = (event: WheelEvent) => {
      if (!overflowing || Math.abs(event.deltaX) > Math.abs(event.deltaY)) {
        return;
      }
      event.preventDefault();
      const rtl = getComputedStyle(row).direction === 'rtl';
      row.scrollBy({ left: rtl ? -event.deltaY : event.deltaY });
    };
    row.addEventListener('wheel', onWheel, { passive: false });
    measure();
    return () => {
      resized.disconnect();
      changed.disconnect();
      row.removeEventListener('wheel', onWheel);
    };
  });

  // Shows the selected tab whenever the selection changes.
  $effect(() => {
    void active;
    tick().then(() =>
      reveal(viewport?.querySelector('[aria-selected="true"]')?.parentElement)
    );
  });
</script>

<div class="flex min-w-0 shrink items-stretch">
  {#if overflowing}
    <!-- Paging is for the mouse: tabs scroll into view as they get focus. -->
    <button
      type="button"
      tabindex="-1"
      aria-hidden="true"
      aria-disabled={atStart}
      class={[
        'flex w-7 shrink-0 items-center justify-center border-e border-[var(--bn-border)] text-primary',
        atStart
          ? 'cursor-default opacity-40'
          : 'cursor-pointer hover:bg-base-100/60',
      ]}
      onclick={() => page(-1)}
    >
      <ChevronLeft size={16} class="rtl:-scale-x-100" />
    </button>
  {/if}
  <div
    bind:this={viewport}
    role="tablist"
    aria-label={label}
    class="-mb-px flex min-w-0 shrink items-stretch overflow-hidden"
    onscroll={measure}
    onfocusin={(event) =>
      reveal((event.target as Element).closest('[role="tab"]')?.parentElement)}
  >
    {@render children()}
  </div>
  {#if overflowing}
    <button
      type="button"
      tabindex="-1"
      aria-hidden="true"
      aria-disabled={atEnd}
      class={[
        'flex w-7 shrink-0 items-center justify-center border-s border-e border-[var(--bn-border)] text-primary',
        atEnd
          ? 'cursor-default opacity-40'
          : 'cursor-pointer hover:bg-base-100/60',
      ]}
      onclick={() => page(1)}
    >
      <ChevronRight size={16} class="rtl:-scale-x-100" />
    </button>
  {/if}
</div>
