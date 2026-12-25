<script lang="ts">
  import { onMount } from "svelte";
  import { chatLabels } from "$lib/logic/buddyChat";
  import { standBy } from "$lib/logic/learnBubbles";
  import { buddyChatStore as chat } from "$lib/stores/buddy-chat.svelte";
  import { buddyStore } from "$lib/stores/buddy.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { learningStore } from "$lib/stores/learning.svelte";
  import AnchorGlow from "./AnchorGlow.svelte";
  import Buddy from "./Buddy.svelte";
  import BuddyStack from "./BuddyStack.svelte";
  import BuddyTalk from "./BuddyTalk.svelte";
  import { boxOf, scene, showing } from "./buddy-scene";
  import { Stage } from "./buddy-stage.svelte";
  import { heldBubbles, idling, typingNow } from "./buddy-timers.svelte";

  const stage = new Stage();
  const mayShow = heldBubbles(stage);
  let menu = $state(false);
  // While he is asked something, bubbles wait as icons and he stays put.
  let quiet = $derived(menu || chat.isOpen);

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
    () => buddyStore.bubbles.length > 0 || quiet || !!chat.shown,
    () => walks,
  );

  let win = $derived({ width: stage.width, height: stage.height });
  let view = $derived.by(() => {
    void stage.moves;
    const by = quiet || chat.shown ? undefined : current;
    return {
      ...scene(bubbles, by, typing(), quiet, idle.strollX, win),
      glow: open ? boxOf(open, win) : null,
      ...(chat.shown ? showing(chat.shown, win) : null),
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
    chat.close();
    for (const b of buddyStore.bubbles)
      if (b.open && b.id !== id) buddyStore.close(b.id);
    // A click ends "typing", or the bubble would open folded.
    buddyStore.lastKeyMs = 0;
    buddyStore.open(id);
  }

  function robotClick() {
    if (chat.isOpen) return chat.close();
    if (chat.shown) return chat.open();
    if (!menu && current && !current.open) return openBubble(current.id);
    // A second click: the bubble has been read, now the menu.
    if (!menu && open) buddyStore.close(open.id);
    menu = !menu;
  }
</script>

<svelte:window
  onpointerdown={(e) => {
    if ((e.target as Element).closest?.(".buddy-layer")) return;
    menu = false;
    chat.shown = null;
  }}
/>

{#if stage.visible && here && learningStore.pack}
  {@const pack = learningStore.pack}
  {@const labels = chatLabels(pack.labels)}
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
      rest={chat.pending
        ? "think"
        : current || chat.isOpen
          ? "talk"
          : idle.asleep
            ? "sleep"
            : "idle"}
      {walks}
      onclick={robotClick}
    />
    {#each view.stacks as stack (stack.key)}
      <BuddyStack {stack} {win} labels={pack.labels} onopen={openBubble} />
    {/each}
    <BuddyTalk
      bind:menu
      {pack}
      {labels}
      {win}
      spot={view.robot}
      moves={stage.moves}
      folded={typing()}
    />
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
