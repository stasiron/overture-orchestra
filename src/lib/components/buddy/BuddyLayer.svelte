<script lang="ts">
  import { onMount } from "svelte";
  import { stackStyle } from "$lib/logic/buddyPosition";
  import { standBy } from "$lib/logic/learnBubbles";
  import { buddyStore } from "$lib/stores/buddy.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { learningStore } from "$lib/stores/learning.svelte";
  import AnchorGlow from "./AnchorGlow.svelte";
  import Buddy from "./Buddy.svelte";
  import BuddyMenu from "./BuddyMenu.svelte";
  import BuddyStack from "./BuddyStack.svelte";
  import { boxOf, scene } from "./buddy-scene";
  import { Stage } from "./buddy-stage.svelte";
  import { heldBubbles, idling, typingNow } from "./buddy-timers.svelte";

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
  // Kept by hand: who he stood by last is not something to react to.
  let stood: string | undefined;
  let current = $derived.by(() => {
    const next = standBy(bubbles, stood);
    stood = next?.id;
    return next;
  });
  const typing = typingNow();
  let walks = $derived(
    configStore.config?.learning.motion === "move" && !stage.reduced,
  );
  // A walk only with no bubble at all, also not one that waits for the typing to end.
  const idle = idling(
    stage,
    () => buddyStore.bubbles.length > 0 || menu,
    () => walks,
  );

  let win = $derived({ width: stage.width, height: stage.height });
  let view = $derived.by(() => {
    void stage.moves;
    return {
      ...scene(bubbles, current, typing(), menu, idle.strollX, win),
      glow: open ? boxOf(open, win) : null,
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
    // A click ends "typing", or the bubble would open folded.
    buddyStore.lastKeyMs = 0;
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
    onmousedown={(e) => e.preventDefault()}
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
      <BuddyStack {stack} {win} labels={pack.labels} onopen={openBubble} />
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
</style>
