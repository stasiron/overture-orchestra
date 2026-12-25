<script lang="ts">
  import { stackStyle, type Size } from "$lib/logic/buddyPosition";
  import type { Stack } from "$lib/logic/buddyScene";
  import { buddyStore } from "$lib/stores/buddy.svelte";
  import BuddyBubble from "./BuddyBubble.svelte";

  let {
    stack,
    win,
    labels,
    onopen,
  }: {
    stack: Stack;
    win: Size;
    labels: Record<string, string>;
    onopen: (id: string) => void;
  } = $props();
</script>

<div
  class="stack"
  class:end={stack.spot.end}
  style={stackStyle(stack.spot, win)}
  style:--bubble-w={stack.max && `${stack.max.width}px`}
  style:--bubble-h={stack.max && `${stack.max.height}px`}
>
  {#each stack.items as { bubble, folded } (bubble.id)}
    <BuddyBubble
      {bubble}
      {folded}
      {labels}
      onopen={() => onopen(bubble.id)}
      onclose={() => buddyStore.close(bubble.id)}
      onknown={() => buddyStore.known(bubble.id)}
    />
  {/each}
</div>

<style>
  .stack {
    position: fixed;
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 6px;
    width: max-content;
    max-width: var(--bubble-w, 320px);
  }
  .stack.end {
    justify-content: flex-end;
  }
</style>
