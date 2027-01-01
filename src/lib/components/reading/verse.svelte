<script lang="ts">
  // The {' '} below are deliberate: they put spaces between verse numbers
  // and verses, which the template would otherwise not keep.
  /* eslint-disable svelte/no-useless-mustaches */
  import type { Verse } from '$lib/model/verse';
  import type BibleTextService from '$lib/services/reading/bible-text-service.svelte.js';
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

  // Reading chapters grouped by verse, each verse shows only its number, as
  // a printed Bible does: the chapter's label above says where it is. A list
  // of verses can cross chapters and books, so each verse there names its
  // place: the book's short name (toc3, 'Gen 1:8') in verse grouping, the
  // full name in paragraph grouping.
  const label = $derived(
    bibleTextService?.mode === 'chapters'
      ? String(verse.nbr)
      : bibleTextService?.groupingMode === 'verse'
        ? bibleTextService.formatAbbreviatedRefFromSid(verse.sid)
        : bibleTextService?.formatRefFromSid(verse.sid)
  );

  // In a list of verses (a word search, or a reference range or list) the
  // label opens the verse in its chapter, in a new search tab (decided
  // 2026-12-02); the search view handles the click (`data-context`).
  const inList = $derived(bibleTextService?.mode === 'list');
  const fullRef = $derived(bibleTextService?.formatRefFromSid(verse.sid));

  /**
   * Verse 1 while reading chapters opens its chapter as in paragraph
   * grouping: the chapter's label stands above it in place of its own, and
   * its first letter becomes the versal (or, in Greek and Hebrew, the
   * chapter's number), drawn by CSS so the text stays exactly the module's.
   */
  const opening = $derived(
    bibleTextService?.mode === 'chapters' && verse.nbr === 1
  );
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
      'my-1',
      opening && 'chapter-opening',
      bibleTextService?.highlightSid === verse.sid && 'pair-highlight',
    ]}
  >
    {#if opening}<span data-chapter-number={verse.chapter}
        ><VerseText {verse} /></span
      >{:else}{#if inList && fullRef}<button
          type="button"
          class="context-link quiet-link font-sans text-[0.875rem]"
          data-context={fullRef}
          data-tip={$_('verse.show-in-context')}
          aria-label={$_('verse.show-ref-in-context', {
            values: { ref: fullRef },
          })}>{label}</button
        >{:else}<span class="font-sans text-[0.875rem] text-[var(--bn-muted)]"
          >{label}</span
        >{/if}{' '}<VerseText {verse} />{/if}
  </p>
  {#each verse.headingsAfter as heading (heading.id)}
    <HeadingText {heading} />
  {/each}
</div>
