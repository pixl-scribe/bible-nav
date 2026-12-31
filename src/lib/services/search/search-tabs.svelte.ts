import { ParallelPane } from '$lib/services/parallel/parallel-pane.svelte';

/**
 * One search: a top-level tab with its own main text, parallel pane, and
 * place in the text. Switching tabs keeps each search's place.
 */
export interface SearchTab {
  id: number;
  moduleId: string;
  /** What the reader typed, or '' for a new search. */
  label: string;
  /** A search to run when the tab opens (a word's menu), then cleared. */
  search?: string;
  /** A verse to highlight once that search has run ("Show in context"). */
  highlightSid?: string;
  parallel: ParallelPane;
}

/** A search opened from another: what it runs, and where its tab goes. */
export interface TabOpening {
  search: string;
  /** A verse to highlight once the search has run. */
  highlightSid?: string;
  /** The search it came from: the new tab goes just right of it. */
  afterId?: number;
}

/** The open searches, any number of them, and which one is shown. */
export class SearchTabs {
  public tabs = $state<SearchTab[]>([]);
  public activeId = $state(0);
  private nextId = 1;

  constructor(private defaultModuleId: string) {
    this.add();
  }

  public get activeIndex(): number {
    return this.tabs.findIndex((tab) => tab.id === this.activeId);
  }

  /**
   * Opens a new, empty search and shows it, in `moduleId`, or by default in
   * the module of the tab nearest the + button (the last one): most new
   * searches stay in the same Bible. With `afterId`, it opens just right
   * of that search.
   */
  public add(moduleId?: string, opening?: TabOpening): SearchTab {
    const tab: SearchTab = {
      id: this.nextId++,
      moduleId:
        moduleId ??
        this.tabs[this.tabs.length - 1]?.moduleId ??
        this.defaultModuleId,
      label: '',
      search: opening?.search,
      highlightSid: opening?.highlightSid,
      parallel: new ParallelPane(),
    };
    // Opened from a search (a word's menu), it goes just right of that
    // search, as a link opened in a new browser tab does; else at the end.
    const after = this.tabs.findIndex((other) => other.id === opening?.afterId);
    if (after >= 0) this.tabs.splice(after + 1, 0, tab);
    else this.tabs.push(tab);
    this.activeId = tab.id;
    return tab;
  }

  /** Sets what a search's tab shows: what the reader typed. */
  public setLabel(id: number, label: string): void {
    const tab = this.tabs.find((t) => t.id === id);
    if (tab && tab.label !== label) tab.label = label;
  }

  /** Switches a search to another module, from its Bible selector. */
  public setModule(id: number, moduleId: string): void {
    const tab = this.tabs.find((t) => t.id === id);
    if (tab) tab.moduleId = moduleId;
  }

  public select(id: number): void {
    if (this.tabs.some((tab) => tab.id === id)) this.activeId = id;
  }

  /**
   * Closes a search. Closing the one shown selects its neighbour (the one to
   * its left, or the new first tab). Closing the last search opens a new one,
   * so there's always a search to show.
   */
  public close(id: number): void {
    const index = this.tabs.findIndex((tab) => tab.id === id);
    if (index < 0) return;
    this.tabs.splice(index, 1);
    if (this.tabs.length === 0) {
      this.add();
    } else if (this.activeId === id) {
      this.activeId = this.tabs[Math.max(0, index - 1)].id;
    }
  }

  /** Closes every search but `id`, and shows it (a tab's menu). */
  public closeOthers(id: number): void {
    this.keep((tab) => tab.id === id, id);
  }

  /**
   * Closes the searches after `id`: to its right, or to its left in a
   * right-to-left interface (a tab's menu). If the one shown goes, `id` is
   * shown.
   */
  public closeAfter(id: number): void {
    const index = this.tabs.findIndex((tab) => tab.id === id);
    if (index < 0) return;
    const kept = this.tabs.slice(0, index + 1).map((tab) => tab.id);
    this.keep((tab) => kept.includes(tab.id), id);
  }

  /**
   * Keeps only the searches `wanted` accepts (always including
   * `fallback`), and shows `fallback` if the one shown went.
   */
  private keep(wanted: (tab: SearchTab) => boolean, fallback: number): void {
    this.tabs = this.tabs.filter(wanted);
    if (!this.tabs.some((tab) => tab.id === this.activeId)) {
      this.activeId = fallback;
    }
  }
}
