<script lang="ts" generics="T extends string | number">
  /**
   * One setting's choice among a few options (docs/style-guide.md, "A
   * choice among a few options is a joined group"): buttons sharing their
   * borders, the chosen one filled and edged in primary, raised so its
   * whole edge shows. They're real radio buttons, so Tab enters the group
   * and the arrow keys change the choice.
   */
  import type { Snippet } from 'svelte';

  let {
    name,
    labelledBy,
    options,
    value,
    onpick,
    item,
    itemClass = '',
  }: {
    /** The radio group's name, unique in the dialog. */
    name: string;
    /** The id of the element naming the setting. */
    labelledBy: string;
    options: readonly T[];
    value: T;
    onpick: (value: T) => void;
    /** Draws an option's content. */
    item: Snippet<[T]>;
    /** Extra classes for an option (a font shown in itself). */
    itemClass?: string | ((value: T) => string);
  } = $props();

  const choice =
    'join-item relative -ms-px first:ms-0 flex h-9 cursor-pointer items-center gap-2 border border-[var(--bn-border)] px-3.5 text-sm text-[var(--bn-strong)] hover:bg-base-200 has-checked:z-10 has-checked:border-primary has-checked:bg-base-300 has-focus-visible:z-20 has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-primary';

  function extra(option: T): string {
    return typeof itemClass === 'function' ? itemClass(option) : itemClass;
  }
</script>

<div
  role="radiogroup"
  aria-labelledby={labelledBy}
  class="join self-start justify-self-start max-narrow:flex-wrap"
>
  {#each options as option (option)}
    <label class="{choice} {extra(option)}">
      <input
        type="radio"
        {name}
        class="sr-only"
        checked={value === option}
        onchange={() => onpick(option)}
      />
      {@render item(option)}
    </label>
  {/each}
</div>
