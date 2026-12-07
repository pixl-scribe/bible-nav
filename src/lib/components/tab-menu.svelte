<script lang="ts" module>
  /** What the reader chose in a tab's menu. */
  export type TabChoice =
    'close' | 'close-others' | 'close-after' | 'close-all';
</script>

<script lang="ts">
  /**
   * A tab's menu, for search tabs and parallel tabs alike (decided
   * 2026-12-07), opened by right-clicking the
   * tab or, from the keyboard, with the Menu key or Shift+F10: Close, Close
   * others, Close tabs to the right (to the left in a right-to-left
   * interface), and for parallel tabs Close all. One that would close nothing is dimmed and
   * skipped by the arrow keys. Arrow keys move, Enter picks, Escape or a
   * press elsewhere closes it and returns focus to the tab.
   */
  import {
    autoUpdate,
    computePosition,
    flip,
    offset,
    shift,
  } from '@floating-ui/dom';
  import { _ } from 'svelte-i18n';

  let {
    anchor,
    title,
    hasOthers,
    hasAfter,
    canClose = true,
    offerCloseAll = true,
    onchoose,
    onclose,
  }: {
    /** The tab, which the menu opens under and gives focus back to. */
    anchor: HTMLElement;
    /** The tab's name, for screen readers. */
    title: string;
    /** Other tabs are open. */
    hasOthers: boolean;
    /** Tabs come after this one. */
    hasAfter: boolean;
    /**
     * The tab can be closed: false for the only search, which would just
     * be replaced by a new one. Close is then dimmed.
     */
    canClose?: boolean;
    /** Close all is offered: parallel tabs only, not searches. */
    offerCloseAll?: boolean;
    onchoose: (choice: TabChoice) => void;
    onclose: () => void;
  } = $props();

  let panel = $state<HTMLElement>();
  let buttons = $state<HTMLButtonElement[]>([]);

  const rtl = $derived(getComputedStyle(anchor).direction === 'rtl');

  const items = $derived<
    { choice: TabChoice; label: string; enabled: boolean }[]
  >([
    { choice: 'close', label: $_('tab-menu.close'), enabled: canClose },
    {
      choice: 'close-others',
      label: $_('tab-menu.close-others'),
      enabled: hasOthers,
    },
    {
      choice: 'close-after',
      label: rtl ? $_('tab-menu.close-left') : $_('tab-menu.close-right'),
      enabled: hasAfter,
    },
    ...(offerCloseAll
      ? [
          {
            choice: 'close-all' as const,
            label: $_('tab-menu.close-all'),
            enabled: true,
          },
        ]
      : []),
  ]);

  $effect(() => {
    if (!panel) return;
    const box = panel;
    const place = async () => {
      const placed = await computePosition(anchor, box, {
        strategy: 'fixed',
        placement: 'bottom-start',
        middleware: [offset(2), flip({ padding: 8 }), shift({ padding: 8 })],
      });
      box.style.left = `${placed.x}px`;
      box.style.top = `${placed.y}px`;
    };
    return autoUpdate(anchor, box, place);
  });

  $effect(() => {
    // The first choice that can act, or the menu itself if none can.
    const first = items.findIndex((item) => item.enabled);
    (first >= 0 ? buttons[first] : panel)?.focus();
    const onPress = (event: PointerEvent) => {
      if (panel && !panel.contains(event.target as Node)) onclose();
    };
    window.addEventListener('pointerdown', onPress, true);
    return () => window.removeEventListener('pointerdown', onPress, true);
  });

  function finish() {
    onclose();
    anchor.focus?.();
  }

  function onKey(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      finish();
    } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      const step = event.key === 'ArrowDown' ? 1 : -1;
      const enabled = items
        .map((item, index) => (item.enabled ? index : -1))
        .filter((index) => index >= 0);
      const at = enabled.indexOf(
        buttons.indexOf(document.activeElement as HTMLButtonElement)
      );
      const next = enabled[(at + step + enabled.length) % enabled.length];
      buttons[next]?.focus();
    } else if (event.key === 'Tab') {
      event.preventDefault();
      finish();
    }
  }
</script>

<div
  bind:this={panel}
  role="menu"
  tabindex="-1"
  aria-label={$_('tab-menu.label', { values: { title } })}
  class="fixed top-0 left-0 z-50 flex w-60 flex-col border border-[var(--bn-border)] bg-base-100 p-1"
  onkeydown={onKey}
>
  {#each items as item, index (item.choice)}
    {#if item.choice === 'close-all'}<div
        class="mx-1.5 my-1 h-px bg-base-300"
      ></div>{/if}
    <button
      bind:this={buttons[index]}
      type="button"
      role="menuitem"
      aria-disabled={!item.enabled}
      tabindex={item.enabled ? 0 : -1}
      class={[
        'px-3 py-2 text-start text-sm',
        item.enabled
          ? 'cursor-pointer hover:bg-base-300 focus-visible:bg-base-300 focus-visible:outline-none'
          : 'cursor-default opacity-50',
      ]}
      onclick={() => {
        if (!item.enabled) return;
        onchoose(item.choice);
        onclose();
      }}
    >
      {item.label}
    </button>
  {/each}
</div>
