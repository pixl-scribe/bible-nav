/** Classes shared by the Settings sections (settings-dialog.svelte). */

/**
 * A setting's name, in the left column; in a narrow window, above its
 * choices, with room before it to set it apart from the setting above.
 */
export const settingLabel =
  'text-sm text-[var(--bn-strong)] max-narrow:pt-0 max-narrow:not-first:mt-3';

/**
 * A section's grid: names in a column on the left, choices on the right;
 * in a narrow window, one column, each name above its choices.
 */
export const settingGrid =
  'grid grid-cols-[150px_1fr] gap-x-5 max-narrow:grid-cols-1 max-narrow:gap-y-2';

/** A line explaining a setting, under its control. */
export const settingHelp =
  'text-[0.8125rem] leading-normal text-[var(--bn-muted)]';

/** A labelled checkbox. */
export const settingCheck = 'flex cursor-pointer items-center gap-2.5 text-sm';
