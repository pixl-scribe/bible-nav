<script lang="ts">
  // The {' '} below are deliberate: they put spaces between verse numbers
  // and verses, which the template would otherwise not keep.
  /* eslint-disable svelte/no-useless-mustaches */
  import type { Verse } from '$lib/model/verse';
  import type BibleTextService from '$lib/services/bible-text-service.svelte.js';
  import VerseText from './verse-text.svelte';
  import HeadingText from './heading-text.svelte';
  import { _ } from 'svelte-i18n';

  let {
    verse,
    class: className = '',
    bibleTextService,
  }: {
    verse: Verse;
    class?: string;
    bibleTextService: BibleTextService | undefined;
  } = $props();

  // Grouping by verse puts a reference before every verse, so it uses the
  // book's short name (toc3, 'Gen 1:8'). Reference searches show verses with
  // this component in paragraph grouping too; they keep the full name.
  const label = $derived(
    bibleTextService?.groupingMode === 'verse'
      ? bibleTextService.formatAbbreviatedRefFromSid(verse.sid)
      : bibleTextService?.formatRefFromSid(verse.sid)
  );

  // In a list of verses (a word search, or a reference range or list) the
  // label opens the verse in its chapter, in a new search tab (decided
  // 2026-12-02); the search view handles the click (`data-context`).
  const inList = $derived(bibleTextService?.mode === 'list');
  const fullRef = $derived(bibleTextService?.formatRefFromSid(verse.sid));
</script>

<!-- The verse's id is on this wrapper, so going to a verse shows the
     headings before it, such as a Psalm title, instead of scrolling past. -->
<div id={verse.sid} data-sid={verse.sid}>
  {#each verse.headingsBefore as heading (heading.id)}
    <HeadingText {heading} />
  {/each}
  <p
    class={[
      className,
      'my-1 rounded-sm',
      bibleTextService?.highlightSid === verse.sid && 'pair-highlight',
    ]}
  >
    {#if inList && fullRef}<button
        type="button"
        class="context-link font-sans -mx-0.5 cursor-pointer rounded px-0.5 text-xs text-primary hover:bg-primary/15 focus-visible:bg-primary/15"
        data-context={fullRef}
        data-tip={$_('verse.show-in-context')}
        aria-label={$_('verse.show-ref-in-context', {
          values: { ref: fullRef },
        })}>{label}</button
      >{:else}<span class="font-sans text-xs text-base-content/60">{label}</span
      >{/if}{' '}<VerseText {verse} />
  </p>
  {#each verse.headingsAfter as heading (heading.id)}
    <HeadingText {heading} />
  {/each}
</div>
