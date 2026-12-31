<script lang="ts" module>
  /** What the reader chose in a Greek or Hebrew word's menu: a search, a
   *  look-up in one lexicon (by its module id), or getting a lexicon when
   *  none is installed. */
  export type WordChoice =
    'every-form' | 'exactly' | { lookUp: string } | 'get-lexicon';

  /** A lexicon the word can be looked up in, as the menu shows it. */
  export interface MenuLexicon {
    id: string;
    name: string;
    /** What it will look up, such as "G3870" or "παρακαλέω". */
    detail: string;
  }
</script>

<script lang="ts">
  /**
   * The menu of a word in an original-language Bible (decided 2026-11-22),
   * shown beside the word when it's clicked: search for every form of it
   * (the default, first, so Enter picks it), search for exactly this word,
   * or look it up in each installed lexicon that has it (Strong's first). Each search item says, with this word, what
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
    lexicons,
    onchoose,
    onclose,
  }: {
    /** The word that was clicked. */
    anchor: HTMLElement;
    /** The word as printed, such as λόγον. */
    word: string;
    /** Its dictionary form, or its parts' (ἵνα + τίς). */
    lemma: string;
    /** The lexicons with an entry for the word; empty if none installed. */
    lexicons: MenuLexicon[];
    onchoose: (choice: WordChoice) => void;
    onclose: () => void;
  } = $props();

  let panel = $state<HTMLElement>();
  let buttons = $state<HTMLButtonElement[]>([]);

  const items = $derived<
    { key: string; choice: WordChoice; label: string; detail: string }[]
  >([
    {
      key: 'every-form',
      choice: 'every-form',
      label: $_('word-menu.every-form'),
      detail: $_('word-menu.every-form-detail', { values: { lemma } }),
    },
    {
      key: 'exactly',
      choice: 'exactly',
      label: $_('word-menu.exactly'),
      detail: $_('word-menu.exactly-detail', { values: { word } }),
    },
    ...(lexicons.length > 0
      ? lexicons.map((lexicon) => ({
          key: `look-up:${lexicon.id}`,
          choice: { lookUp: lexicon.id },
          label: $_('word-menu.look-up', { values: { lexicon: lexicon.name } }),
          detail: lexicon.detail,
        }))
      : [
          {
            key: 'get-lexicon',
            choice: 'get-lexicon' as const,
            label: $_('word-menu.look-up-none'),
            detail: '',
          },
        ]),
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
    // Items can change while the menu is open (lexicons that answer late),
    // so only the buttons still on the page count.
    const live = buttons.filter((button) => button?.isConnected);
    const index = live.indexOf(document.activeElement as HTMLButtonElement);
    if (event.key === 'Escape') {
      event.preventDefault();
      onclose();
      anchor.focus?.();
    } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      const step = event.key === 'ArrowDown' ? 1 : -1;
      live[(index + step + live.length) % live.length]?.focus();
    }
  }
</script>

<div
  bind:this={panel}
  role="menu"
  tabindex="-1"
  aria-label={$_('word-menu.label', { values: { word } })}
  class="fixed top-0 left-0 z-50 flex w-80 max-w-[calc(100vw-2rem)] flex-col gap-0.5 border border-[var(--bn-border)] bg-base-100 p-1.5"
  onkeydown={onKey}
>
  <div class="px-2.5 pt-1 pb-1.5 text-base font-bold">{word}</div>
  {#each items as item, index (item.key)}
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
      {#if item.detail}<span class="text-xs text-base-content/60"
          >{item.detail}</span
        >{/if}
    </button>
  {/each}
</div>
