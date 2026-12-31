<script lang="ts">
  /**
   * Invisible resize edges and corners around the window, for when the app
   * draws its own title bar (window-frame.svelte.ts, `resizeEdges`).
   * Pressing one hands the drag to the window manager
   * (`startResizeDragging`), which resizes as it would with its own frame.
   * Mouse only: the keyboard resizes through the window manager's own
   * shortcuts (Alt+F8 on GNOME), so these are hidden from screen readers.
   */
  import { getCurrentWindow } from '@tauri-apps/api/window';

  type Direction =
    | 'North'
    | 'South'
    | 'East'
    | 'West'
    | 'NorthEast'
    | 'NorthWest'
    | 'SouthEast'
    | 'SouthWest';

  // Edges are 5px deep, corners 12px square, laid over the page's edge.
  const edges: { direction: Direction; place: string }[] = [
    { direction: 'North', place: 'top-0 inset-x-3 h-1.25 cursor-n-resize' },
    { direction: 'South', place: 'bottom-0 inset-x-3 h-1.25 cursor-s-resize' },
    { direction: 'West', place: 'left-0 inset-y-3 w-1.25 cursor-w-resize' },
    { direction: 'East', place: 'right-0 inset-y-3 w-1.25 cursor-e-resize' },
    { direction: 'NorthWest', place: 'top-0 left-0 size-3 cursor-nw-resize' },
    { direction: 'NorthEast', place: 'top-0 right-0 size-3 cursor-ne-resize' },
    {
      direction: 'SouthWest',
      place: 'bottom-0 left-0 size-3 cursor-sw-resize',
    },
    {
      direction: 'SouthEast',
      place: 'bottom-0 right-0 size-3 cursor-se-resize',
    },
  ];

  function start(event: PointerEvent, direction: Direction) {
    if (event.button !== 0) return;
    event.preventDefault();
    getCurrentWindow()
      .startResizeDragging(direction)
      .catch((error) => console.error('Could not resize the window', error));
  }
</script>

<!-- Physical sides (left, right), not logical ones: these are the window's
     own edges, whatever the interface's direction. -->
{#each edges as edge (edge.direction)}
  <div
    aria-hidden="true"
    class="fixed z-[60] {edge.place}"
    onpointerdown={(event) => start(event, edge.direction)}
  ></div>
{/each}
