<script lang="ts">
  import { onMount } from "svelte";
  import { stackStyle } from "$lib/logic/buddyPosition";
  import { buddyStore } from "$lib/stores/buddy.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { learningStore } from "$lib/stores/learning.svelte";
  import AnchorGlow from "./AnchorGlow.svelte";
  import Buddy from "./Buddy.svelte";
  import BuddyBubble from "./BuddyBubble.svelte";
  import BuddyMenu from "./BuddyMenu.svelte";
  import { scene } from "./buddy-scene";
  import { anchorBox, Stage } from "./buddy-stage.svelte";
  import { heldBubbles, idling, visiting } from "./buddy-timers.svelte";

  const HOUR_MS = 3_600_000;
  const stage = new Stage();
  const mayShow = heldBubbles(stage);
  let menu = $state(false);

  // Off on the screen of a project that has the mode switched off.
  let here = $derived(
    learningStore.active(
      configStore.view === "project" ? configStore.selectedId : null,
    ),
  );
  let bubbles = $derived(
    buddyStore.visits.filter((b) => b.open || mayShow(b.id)),
  );
  let open = $derived(bubbles.find((b) => b.open));
  let knocking = $derived(open ? 0 : bubbles.length);
  let firstId = $derived(bubbles[0]?.id);
  const turn = visiting(
    stage,
    () => knocking,
    () => firstId,
  );
  let current = $derived(open ?? bubbles[turn() % bubbles.length]);
  let busy = $derived(current !== undefined || menu);
  let walks = $derived(
    configStore.config?.learning.motion === "move" && !stage.reduced,
  );
  const idle = idling(
    stage,
    () => busy,
    () => walks,
  );

  let win = $derived({ width: stage.width, height: stage.height });
  let view = $derived.by(() => {
    void stage.moves;
    return {
      ...scene(bubbles, current, menu, idle.strollX, win),
      glow: open ? anchorBox(open.anchor, win) : null,
    };
  });

  onMount(() => {
    const stopStore = buddyStore.start();
    const stopStage = stage.start();
    return () => {
      stopStore();
      stopStage();
    };
  });

  /** One open bubble at a time. */
  function openBubble(id: string) {
    menu = false;
    for (const b of buddyStore.bubbles)
      if (b.open && b.id !== id) buddyStore.close(b.id);
    buddyStore.open(id);
  }
</script>

<svelte:window
  onpointerdown={(e) => {
    if (!(e.target as Element).closest?.(".buddy-layer")) menu = false;
  }}
/>

{#if stage.visible && here && learningStore.pack}
  {@const pack = learningStore.pack}
  <!-- A mouse click must not take the focus away from a terminal. -->
  <div
    class="buddy-layer"
    role="presentation"
    onmousedown={(e) =>
      (e.target as Element).closest("button") && e.preventDefault()}
    onkeydown={(e) => e.key === "Escape" && (menu = false)}
  >
    {#if view.glow}<AnchorGlow box={view.glow} />{/if}
    <Buddy
      buddy={pack.buddy}
      x={view.robot.x}
      y={view.robot.y}
      rest={current ? "talk" : idle.asleep ? "sleep" : "idle"}
      {walks}
      onclick={() => (current ? openBubble(current.id) : (menu = !menu))}
    />
    {#if menu && !current}
      <BuddyMenu
        labels={pack.labels}
        style={stackStyle(view.robot, win)}
        onlearn={() => {
          menu = false;
          configStore.openLearn();
        }}
        onquiet={() => {
          menu = false;
          buddyStore.quietFor(HOUR_MS);
        }}
      />
    {/if}
    {#each view.stacks as stack (stack.key)}
      <div class="stack" style={stackStyle(stack.spot, win)}>
        {#each stack.bubbles as bubble (bubble.id)}
          <BuddyBubble
            {bubble}
            labels={pack.labels}
            onopen={() => openBubble(bubble.id)}
            onclose={() => buddyStore.close(bubble.id)}
            onknown={() => buddyStore.known(bubble.id)}
          />
        {/each}
      </div>
    {/each}
  </div>
{/if}

<style>
  .buddy-layer {
    position: fixed;
    inset: 0;
    /* Over the chat (30) and the glossary (40), under the dialogs (50). */
    z-index: 45;
    pointer-events: none;
  }
  .stack {
    position: fixed;
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 6px;
    width: max-content;
    max-width: 320px;
  }
</style>
