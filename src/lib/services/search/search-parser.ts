import { invoke } from '@tauri-apps/api/core';
import type { SearchRequest } from '$lib/model/search';

/**
 * What a search is: a place to go to ("John 3:16", "Gen 1", "Romans"),
 * verses by reference ("John 3:16-18", "Rom 5:8; 8:28"), a reference to a
 * place the book lacks ("John 3:40"), or words ("faith hope", "job
 * patience", anything in quotes). Read by Rust (`parse_search`), so the app
 * and Bible Nav's other interfaces read references alike.
 */
export function parseSearch(search: string): Promise<SearchRequest> {
  return invoke<SearchRequest>('parse_search', { search });
}
