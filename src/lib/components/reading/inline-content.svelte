<script lang="ts">
  /**
   * Draws verse or heading content (module format version 1). Pieces are
   * joined exactly as stored: the source's spacing is kept in its strings,
   * so no spaces are added here. The template has no whitespace between
   * elements: line breaks fall inside tags (the `>` that starts a line), as
   * Prettier writes them. verse-rendering.test.ts checks the drawn text
   * equals `raw`. It calls itself for nested content.
   * `sid` is the verse the content belongs to, which footnotes report when
   * clicked; headings have no footnotes and leave it out. `marks`, for a
   * word search, is a pattern for the matched words, which are wrapped in
   * <mark> without changing the text. A word with a Strong's number keeps
   * it in `data-strong`, and an original-language word its dictionary form
   * and grammar code in `data-lemma` and `data-morph`: its search handles
   * every click and hover on such words at once (search-view.svelte, and
   * the tooltip in bible-text.svelte), so no word needs listeners of its
   * own. Inside the divine name (`nd`), each word's capitals after its first
   * are wrapped to be drawn as small capitals (small-caps.ts), so "LORD"
   * reads as printed Bibles set it while the text stays the same.
   */
  import type { VerseChild } from '$lib/model/verse';
  import InlineContent from './inline-content.svelte';
  import Footnote from './footnote.svelte';
  import { splitMatches } from '$lib/services/reading/highlight';
  import { splitCapitals } from '$lib/services/reading/small-caps';

  let {
    items,
    sid,
    marks,
    nd = false,
  }: {
    items: VerseChild[];
    sid?: string;
    marks?: RegExp;
    /** Inside the divine name. */
    nd?: boolean;
  } = $props();
</script>

{#snippet caps(
  value: string
)}{#if nd}{#each splitCapitals(value) as part, index (index)}{#if part.small}<span
          class="nd-sc">{part.text}</span
        >{:else}{part.text}{/if}{/each}{:else}{value}{/if}{/snippet}

{#snippet text(
  value: string
)}{#if marks}{#each splitMatches(value, marks) as part, index (index)}{#if part.hit}<mark
          class="search-match">{@render caps(part.text)}</mark
        >{:else}{@render caps(part.text)}{/if}{/each}{:else}{@render caps(
      value
    )}{/if}{/snippet}

{#each items as item, index (index)}{#if typeof item === 'string'}{@render text(
      item
    )}{:else if item.style === 'w'}<span
      class="word"
      data-strong={item.strong || undefined}
      data-lemma={item.lemma || undefined}
      data-morph={item.morph || undefined}>{@render text(item.txt)}</span
    >{:else if item.style === 'f'}<Footnote
      note={item}
      {sid}
    />{:else if item.style === 'add'}<em class="add"
      ><InlineContent items={item.children} {sid} {marks} {nd} /></em
    >{:else if item.style === 'wj'}<span class="wj"
      ><InlineContent items={item.children} {sid} {marks} {nd} /></span
    >{:else}<span class={item.style}
      ><InlineContent
        items={item.children}
        {sid}
        {marks}
        nd={nd || item.style === 'nd'}
      /></span
    >{/if}{/each}
