<script lang="ts">
  import TipTooltip from '$lib/components/shared/tip-tooltip.svelte';
  import TabScroller from '$lib/components/shared/tab-scroller.svelte';
  import { ChevronDown, Plus, X } from '@lucide/svelte';
  import { onMount, tick } from 'svelte';
  import TabMenu, {
    type TabChoice,
  } from '$lib/components/shared/tab-menu.svelte';
  import { themeService } from '$lib/services/settings/theme-service.svelte.js';
  import AppActions from '$lib/components/app/app-actions.svelte';
  import AppLogo from '$lib/components/app/app-logo.svelte';
  import WindowEdges from '$lib/components/app/window-edges.svelte';
  import { windowFrame } from '$lib/services/app/window-frame.svelte';
  import { applyReadingStyle } from '$lib/services/settings/reading-style';
  import { appSettingsService } from '$lib/services/settings/app-settings-service.svelte';
  import { _ } from 'svelte-i18n';
  import SearchView from '$lib/components/search/search-view.svelte';
  import ModulesFolderNotice from '$lib/components/modules/modules-folder-notice.svelte';
  import { SearchTabs } from '$lib/services/search/search-tabs.svelte';
  import { moduleFolderService } from '$lib/services/modules/module-folder-service.svelte';
  import { testamentScope } from '$lib/services/modules/testament-scope';
  import ModuleMenu, {
    type MenuSection,
  } from '$lib/components/modules/module-menu.svelte';

  /** The text a new search reads. */
  const defaultModuleId = 'eng_kjv';
  const searches = new SearchTabs(defaultModuleId);

  const label = (text: string) => text || $_('search-tabs.new');

  const modules = $derived(moduleFolderService.status?.modules ?? []);
  const abbreviationOf = (moduleId: string) =>
    modules.find((module) => module.id === moduleId)?.abbreviation ?? '';

  /** The module a plain + opens: the last tab's, as SearchTabs.add does. */
  const nextModuleId = $derived(
    searches.tabs[searches.tabs.length - 1]?.moduleId ?? defaultModuleId
  );

  let newSearchGroup = $state<HTMLElement | undefined>();
  let newSearchMenuOpen = $state(false);
  const newSearchSections = $derived<MenuSection[]>([
    {
      heading: $_('module-menu.new-search-in'),
      items: modules
        .filter((module) => module.moduleType === 'bible')
        .map((module) => ({
          key: module.id,
          abbreviation: module.abbreviation,
          name: module.name,
          scope: testamentScope(module.testaments, $_),
          detail:
            module.id === nextModuleId
              ? $_('module-menu.same-as-now')
              : undefined,
          pick: () => searches.add(module.id),
        })),
    },
  ]);

  onMount(async () => {
    await themeService.loadTheme();
    applyReadingStyle(await appSettingsService.getSettings());
    await windowFrame.load();
  });

  let searchTabList = $state<HTMLElement>();

  /** The search whose tab menu is open, and the tab it opens under. */
  let tabMenu = $state<{ id: number; anchor: HTMLElement } | undefined>();

  function onTabKey(event: KeyboardEvent, id: number) {
    const menuKey =
      event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10');
    if (!menuKey) return;
    event.preventDefault();
    tabMenu = { id, anchor: event.currentTarget as HTMLElement };
  }

  async function chooseTab(id: number, choice: TabChoice) {
    if (choice === 'close') searches.close(id);
    else if (choice === 'close-others') searches.closeOthers(id);
    else if (choice === 'close-after') searches.closeAfter(id);
    // The menu gives focus back to its tab; if that tab went, to the
    // selected one.
    await tick();
    searchTabList
      ?.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]')
      ?.focus();
  }

  /** A search tab's whole label, only when its 200px limit cut it short. */
  function fullLabelIfCut(tab: HTMLElement): string | undefined {
    const shown = tab.querySelector('.search-tab-label');
    if (!shown || shown.scrollWidth <= shown.clientWidth) return undefined;
    return tab.dataset.fullLabel;
  }
</script>

<main class="flex min-h-0 min-w-0 flex-1 bg-base-200">
  <div class="flex min-w-0 flex-1 flex-col">
    <!-- The title bar (docs/style-guide.md, "Title bar"): the logo, the
         search tabs, empty space to drag the window by (double-click to
         maximise), then Modules, Settings, About and the window buttons.
         Search tabs: flat, divided by rules, on one line (tab-scroller
         pages through them when they don't fit); the open one takes the
         page colour and joins the search below it. -->
    <div
      class="flex h-10 shrink-0 items-stretch border-b border-[var(--bn-border)]"
      data-tauri-drag-region
    >
      <!-- On macOS its own window buttons sit here, over the bar. -->
      <div
        class={[
          'flex shrink-0 items-center justify-center border-e border-[var(--bn-border)]',
          windowFrame.macButtons ? 'ps-[4.5rem] pe-2.5' : 'w-10',
        ]}
        data-tauri-drag-region
      >
        <AppLogo class="pointer-events-none h-6" />
      </div>
      <TabScroller
        label={$_('search-tabs.label')}
        active={searches.activeId}
        bind:viewport={searchTabList}
      >
        {#each searches.tabs as tab (tab.id)}
          {@const selected = tab.id === searches.activeId}
          {@const lone = searches.tabs.length === 1}
          <div
            class={[
              'flex shrink-0 items-center border-e border-b border-[var(--bn-border)] text-sm whitespace-nowrap',
              selected
                ? 'border-b-transparent bg-base-100 text-[var(--bn-strong)]'
                : 'text-[var(--bn-muted)] hover:text-[var(--bn-strong)]',
            ]}
            role="presentation"
            oncontextmenu={(event) => {
              event.preventDefault();
              tabMenu = { id: tab.id, anchor: event.currentTarget };
            }}
            onauxclick={(event) => {
              if (event.button !== 1) return;
              event.preventDefault();
              if (searches.tabs.length > 1) searches.close(tab.id);
            }}
          >
            <button
              type="button"
              role="tab"
              id="search-tab-{tab.id}"
              aria-selected={selected}
              aria-controls="search-panel-{tab.id}"
              aria-haspopup="menu"
              aria-keyshortcuts="Shift+F10"
              class={[
                'flex h-full cursor-pointer items-center ps-3.5',
                lone ? 'pe-3.5' : 'pe-1',
              ]}
              data-full-label={label(tab.label)}
              onclick={() => searches.select(tab.id)}
              onkeydown={(event) => onTabKey(event, tab.id)}
              ><span class="search-tab-label max-w-[200px] truncate"
                >{label(tab.label)}</span
              >{#if abbreviationOf(tab.moduleId)}<span
                  class="ms-2 border border-[var(--bn-border)] px-1.5 text-xs text-[var(--bn-muted)]"
                  >{abbreviationOf(tab.moduleId)}</span
                >{/if}</button
            >
            <!-- The only search can't be closed (it would just be replaced
                 by a new one), so it has no close button: in a narrow
                 window the room goes to its label. -->
            {#if !lone}
              <button
                type="button"
                class="btn btn-ghost btn-xs btn-square me-1.5"
                aria-label={$_('search-tabs.close', {
                  values: { label: label(tab.label) },
                })}
                onclick={() => searches.close(tab.id)}
              >
                <X size={14} />
              </button>
            {/if}
          </div>
        {/each}
      </TabScroller>
      <!-- A label cut short (a long list of references) shows in full. -->
      <TipTooltip
        root={searchTabList}
        placement="bottom"
        selector="[data-full-label], [data-tip]"
        textOf={(element) => element.dataset.tip ?? fullLabelIfCut(element)}
      />
      <div
        class="relative flex shrink-0 items-stretch border-e border-[var(--bn-border)]"
        bind:this={newSearchGroup}
      >
        <button
          type="button"
          class="flex w-10 cursor-pointer items-center justify-center text-primary hover:bg-base-100/60"
          aria-label={$_('main.new-search-in', {
            values: { abbr: abbreviationOf(nextModuleId) },
          })}
          data-tip={$_('main.new-search-in', {
            values: { abbr: abbreviationOf(nextModuleId) },
          })}
          onclick={() => searches.add()}
        >
          <Plus size={18} />
        </button>
        <button
          type="button"
          class="flex w-6 cursor-pointer items-center justify-center text-primary hover:bg-base-100/60"
          aria-label={$_('main.new-search-choose')}
          data-tip={$_('main.new-search-choose')}
          aria-haspopup="menu"
          aria-expanded={newSearchMenuOpen}
          onclick={(event) => {
            event.stopPropagation();
            newSearchMenuOpen = !newSearchMenuOpen;
          }}
        >
          <ChevronDown size={14} />
        </button>
        {#if newSearchMenuOpen}
          <ModuleMenu
            sections={newSearchSections}
            label={$_('module-menu.new-search-in')}
            class="top-10 left-0"
            onclose={() => (newSearchMenuOpen = false)}
          />
        {/if}
      </div>
      <TipTooltip root={newSearchGroup} placement="bottom" />
      <!-- Room to drag the window by, kept even when tabs crowd the bar;
           a tiling window manager places windows itself, so there it
           gives the room to the tabs. -->
      <div
        class={['flex-1', windowFrame.tiling ? 'min-w-4' : 'min-w-12']}
        data-tauri-drag-region
      ></div>
      <AppActions />
    </div>
    <div class="flex min-h-0 flex-1 bg-base-100">
      {#each searches.tabs as tab (tab.id)}
        <SearchView
          {tab}
          hidden={tab.id !== searches.activeId}
          id="search-panel-{tab.id}"
          labelledBy="search-tab-{tab.id}"
          onLabel={(text) => searches.setLabel(tab.id, text)}
          onModuleChange={(moduleId) => searches.setModule(tab.id, moduleId)}
          onNewSearch={(moduleId, opening) =>
            searches.add(moduleId, { ...opening, afterId: tab.id })}
        />
      {/each}
    </div>
  </div>
  <ModulesFolderNotice />
  {#if windowFrame.resizeEdges}
    <WindowEdges />
  {/if}
</main>
{#if tabMenu}
  {@const menuId = tabMenu.id}
  {@const index = searches.tabs.findIndex((tab) => tab.id === menuId)}
  {#if index >= 0}
    <TabMenu
      anchor={tabMenu.anchor}
      title={label(searches.tabs[index].label)}
      hasOthers={searches.tabs.length > 1}
      hasAfter={index < searches.tabs.length - 1}
      canClose={searches.tabs.length > 1}
      offerCloseAll={false}
      onchoose={(choice) => chooseTab(menuId, choice)}
      onclose={() => (tabMenu = undefined)}
    />
  {/if}
{/if}

<style>
  /* min-width 0: flex items otherwise grow to fit their content, and a long
     row of tabs would widen the whole window instead of paging. */
  :global(html, body) {
    display: flex;
    flex: 1;
    height: 100%;
    min-width: 0;
  }
</style>
