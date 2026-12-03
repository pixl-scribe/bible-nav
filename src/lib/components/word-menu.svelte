<script lang="ts" module>
  /** What the reader chose in a Greek or Hebrew word's menu. */
  export type WordChoice = 'every-form' | 'exactly' | 'look-up';
</script>

<script lang="ts">
  /**
   * The menu of a word in an original-language Bible (decided 2026-11-22),
   * shown beside the word when it's clicked: search for every form of it
   * (the default, first, so Enter picks it), search for exactly this word,
   * or look it up in a lexicon. Each search item says, with this word, what
   * it will find. Arrow keys move, Enter picks, Escape or a press elsewhere
   * closes it.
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
    word,
    lemma,
    strong,
    lexiconName,
    onchoose,
    onclose,
  }: {
    /** The word that was clicked. */
    anchor: HTMLElement;
    /** The word as printed, such as λόγον. */
    word: string;
    /** Its dictionary form, or its parts' (ἵνα + τίς). */
    lemma: string;
    /** Its Strong's number(s), in normal form, such as "G3056". */
    strong: string;
    /** The lexicon it opens in, such as "Strong's Greek"; none installed. */
    lexiconName: string | undefined;
    onchoose: (choice: WordChoice) => void;
    onclose: () => void;
  } = $props();

  let panel = $state<HTMLElement>();
  let buttons = $state<HTMLButtonElement[]>([]);

  const items = $derived<
    { choice: WordChoice; label: string; detail: string }[]
  >([
    {
      choice: 'every-form',
      label: $_('word-menu.every-form'),
      detail: $_('word-menu.every-form-detail', { values: { lemma } }),
    },
    {
      choice: 'exactly',
      label: $_('word-menu.exactly'),
      detail: $_('word-menu.exactly-detail', { values: { word } }),
    },
    {
      choice: 'look-up',
      label: lexiconName
        ? $_('word-menu.look-up', { values: { lexicon: lexiconName } })
        : $_('word-menu.look-up-none'),
      detail: strong,
    },
  ]);

  $effect(() => {
    if (!panel) return;
    const box = panel;
    const place = async () => {
      const placed = await computePosition(anchor, box, {
        strategy: 'fixed',
        placement: 'bottom-start',
        middleware: [offset(6), flip({ padding: 8 }), shift({ padding: 8 })],
      });
      box.style.left = `${placed.x}px`;
      box.style.top = `${placed.y}px`;
    };
    return autoUpdate(anchor, box, place);
  });

  $effect(() => {
    buttons[0]?.focus();
    const onPress = (event: PointerEvent) => {
      if (panel && !panel.contains(event.target as Node)) onclose();
    };
    window.addEventListener('pointerdown', onPress, true);
    return () => window.removeEventListener('pointerdown', onPress, true);
  });

  function onKey(event: KeyboardEvent) {
    const index = buttons.indexOf(document.activeElement as HTMLButtonElement);
    if (event.key === 'Escape') {
      event.preventDefault();
      onclose();
      anchor.focus?.();
    } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      const step = event.key === 'ArrowDown' ? 1 : -1;
      buttons[(index + step + buttons.length) % buttons.length]?.focus();
    }
  }
</script>

<div
  bind:this={panel}
  role="menu"
  tabindex="-1"
  aria-label={$_('word-menu.label', { values: { word } })}
  class="fixed top-0 left-0 z-50 flex w-80 max-w-[calc(100vw-2rem)] flex-col gap-0.5 rounded-box border border-base-content/15 bg-base-100 p-1.5 shadow-xl"
  onkeydown={onKey}
>
  <div class="px-2.5 pt-1 pb-1.5 text-base font-bold">{word}</div>
  {#each items as item, index (item.choice)}
    {#if index === 2}<div
        class="mx-1.5 my-1 h-px bg-base-content/10"
      ></div>{/if}
    <button
      bind:this={buttons[index]}
      type="button"
      role="menuitem"
      class="btn btn-ghost h-auto flex-col items-start gap-0 py-1.5 text-left font-normal"
      onclick={() => {
        onchoose(item.choice);
        onclose();
      }}
    >
      <span>{item.label}</span>
      <span class="text-xs text-base-content/60">{item.detail}</span>
    </button>
  {/each}
</div>
