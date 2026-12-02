/** A marker for a Bible that holds one testament only, for module menus. */
export interface TestamentScope {
  /** Short, such as "NT". */
  label: string;
  /** Said in full, such as "New Testament only". */
  tip: string;
}

type Translate = (key: string) => string;

/**
 * "NT" for a Bible with only the New Testament (the TR), "OT" for one with
 * only the Old; nothing for a whole Bible, or a module that isn't a Bible.
 */
export function testamentScope(
  testaments: string[] | undefined,
  t: Translate
): TestamentScope | undefined {
  if (!testaments || testaments.length !== 1) return undefined;
  const which =
    testaments[0] === 'NT' ? 'nt' : testaments[0] === 'OT' ? 'ot' : undefined;
  if (!which) return undefined;
  return {
    label: t(`module-menu.scope-${which}`),
    tip: t(`module-menu.scope-${which}-tip`),
  };
}
