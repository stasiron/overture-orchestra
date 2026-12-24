<script lang="ts">
  import type { Box } from "$lib/logic/buddyPosition";

  let { box }: { box: Box } = $props();
</script>

<div
  class="glow"
  aria-hidden="true"
  style="left: {box.left}px; top: {box.top}px; width: {box.width}px; height: {box.height}px"
></div>

<style>
  .glow {
    position: fixed;
    pointer-events: none;
    border: 2px solid var(--accent);
    border-radius: var(--radius);
    box-shadow: 0 0 12px var(--accent);
  }
</style>
