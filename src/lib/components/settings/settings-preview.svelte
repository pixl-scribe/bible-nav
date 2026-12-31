<script lang="ts">
  /**
   * The Appearance section's preview: Genesis 1:1-2 from the bundled KJV,
   * drawn as the reading panes draw a chapter's opening, so it follows the
   * theme, reading font, text size and line spacing as they change, and
   * grows to hold both verses whole. Nothing is shown if the KJV can't be
   * read.
   */
  import { _ } from 'svelte-i18n';
  import { onMount } from 'svelte';
  import InlineContent from '$lib/components/reading/inline-content.svelte';
  import ModuleDbService from '$lib/services/modules/module-db-service.svelte';
  import type { Verse, VerseChild } from '$lib/model/verse';

  let verses = $state<Verse[]>([]);

  onMount(async () => {
    try {
      verses = await new ModuleDbService('eng_kjv').getVersesForSids([
        'GEN 1:1',
        'GEN 1:2',
      ]);
    } catch {
      verses = [];
    }
  });

  /** Without footnote markers, which would open nothing here. */
  function withoutNotes(children: VerseChild[]): VerseChild[] {
    return children.filter(
      (child) => typeof child === 'string' || child.style !== 'f'
    );
  }
</script>

{#if verses.length === 2}
  <div
    lang="en"
    role="img"
    aria-label={$_('settings.preview')}
    class="reading-text reading-preview shrink-0 border border-base-300 px-4.5 py-3.5"
  >
    <p class="chapter-label mt-0! mb-1">{$_('settings.preview.label')}</p>
    <p class="chapter-opening">
      <InlineContent items={withoutNotes(verses[0].children)} />&#32;<span
        class="font-sans text-sm text-[var(--bn-muted)]">2</span
      >&#32;<InlineContent items={withoutNotes(verses[1].children)} />
    </p>
  </div>
{/if}
