<script lang="ts">
  // The {' '} below are deliberate: they put spaces between verse numbers
  // and verses, which the template would otherwise not keep.
  /* eslint-disable svelte/no-useless-mustaches */
  /**
   * One paragraph, laid out by its style (see the module format contract):
   * p flows as prose, q1 is an indented poetic line whose wrapped lines hang
   * further in, b is a blank line between stanzas, and d / s1 hold a heading.
   */
  import type { Paragraph } from '$lib/model/verse';
  import type BibleTextService from '$lib/services/reading/bible-text-service.svelte.js';
  import VerseText from '$lib/components/reading/verse-text.svelte';
  import HeadingText from '$lib/components/reading/heading-text.svelte';

  let {
    paragraph,
    class: className = '',
    bibleTextService,
  }: {
    paragraph: Paragraph;
    class?: string;
    bibleTextService: BibleTextService | undefined;
  } = $props();

  const poetry = $derived(paragraph.style === 'q1');

  /**
   * The paragraph that opens a chapter. Its first verse has no number: the
   * chapter's label stands above it, and in a Latin-script Bible its first
   * letter becomes a versal (app.css), drawn from the text's own letter so
   * the text stays exactly the module's. A Greek or Hebrew Bible shows the
   * chapter's number enlarged instead, drawn by CSS from
   * `data-chapter-number`, so it isn't part of the text either.
   */
  const opening = $derived(paragraph.verses[0]?.nbr === 1);

  /**
   * The first verse of a prose paragraph shows its full reference. Each
   * poetic line holds one verse, so poetry shows the full reference only at
   * the start of a chapter, and verse numbers otherwise.
   */
  function showFullRef(index: number, verseNumber: number): boolean {
    return index === 0 && (!poetry || verseNumber === 1);
  }
</script>

{#if paragraph.heading}
  <HeadingText heading={paragraph.heading} />
{:else if paragraph.style === 'b'}
  <div class="h-3" aria-hidden="true"></div>
{:else}
  <p
    class={[
      className,
      // A poetic line hangs its verse number out to the left. The one that
      // opens a chapter doesn't: the hanging indent would pull its first
      // line back under the versal, which sits at the margin as in prose.
      poetry ? ['my-0.5', !opening && 'pl-10 -indent-6'] : 'my-2',
      opening && 'chapter-opening',
    ]}
  >
    {#each paragraph.verses as verse, i (verse.sid)}
      <span
        data-sid={verse.sid}
        class={[
          'box-decoration-clone',
          bibleTextService?.highlightSid === verse.sid && 'pair-highlight',
        ]}
        >{#if opening && i === 0}<!-- The anchor holds the text: WebKit
            draws no ::first-letter after an empty element. --><span
            id={verse.sid}
            data-chapter-number={verse.chapter}><VerseText {verse} /></span
          >{:else}<span
            class="font-sans text-[0.875rem] text-[var(--bn-muted)]"
            id={verse.sid}
            >{showFullRef(i, verse.nbr)
              ? bibleTextService?.formatRefFromSid(verse.sid)
              : verse.nbr}</span
          >{' '}<VerseText {verse} />{/if}</span
      >{' '}
    {/each}
  </p>
{/if}
