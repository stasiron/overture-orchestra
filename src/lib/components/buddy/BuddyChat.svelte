<script lang="ts">
  import { hasModel } from "$lib/logic/buddyChat";
  import {
    EDGE,
    GAP,
    ROBOT,
    stackStyle,
    type Size,
    type Spot,
  } from "$lib/logic/buddyPosition";
  import { buddyChatStore as chat } from "$lib/stores/buddy-chat.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import type { LearningPack } from "$lib/types-learning";
  import BuddyChatForm from "./BuddyChatForm.svelte";
  import BuddyChatMessages from "./BuddyChatMessages.svelte";
  import { anchorBox } from "./buddy-stage.svelte";

  let {
    pack,
    labels,
    spot,
    win,
    moves,
    folded,
  }: {
    pack: LearningPack;
    labels: Record<string, string>;
    spot: Spot;
    win: Size;
    /** Grows when things on screen may have moved. */
    moves: number;
    /** The human types elsewhere: nothing may cover that. */
    folded: boolean;
  } = $props();

  const seen = (anchor: string) => {
    void moves;
    return anchorBox(anchor, win) !== null;
  };
  let ready = $derived(!!configStore.config && hasModel(configStore.config));
  let height = $derived(
    spot.up ? spot.y - GAP - EDGE : win.height - spot.y - ROBOT - GAP - EDGE,
  );

  // Escape as in the bubbles: only from inside, and nothing behind it closes.
  function onkeydown(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.isComposing) return;
    e.stopPropagation();
    chat.close();
  }
</script>

<!-- Its own mousedown: a click here may take the focus, unlike on the rest of the robot. -->
<div
  class="chat"
  class:folded
  role="dialog"
  aria-label={pack.buddy.name}
  tabindex="-1"
  style={stackStyle(spot, win)}
  style:max-height="min(60vh, {height}px)"
  onmousedown={(e) => e.stopPropagation()}
  {onkeydown}
>
  <header>
    <strong>{pack.buddy.name}</strong>
    <button
      disabled={!chat.messages.length}
      onclick={() => chat.clear(labels.clearConfirm, pack.buddy.name)}
    >
      {labels.clearChat}
    </button>
    <button onclick={() => chat.close()}>{labels.close}</button>
  </header>
  <BuddyChatMessages {labels} places={pack.places} {seen} />
  <footer>
    {#if ready}
      <BuddyChatForm {labels} places={pack.places} {seen} />
    {:else}
      <p>{labels.needModel}</p>
      <button class="primary" onclick={() => chat.toSettings()}>
        {labels.openSettings}
      </button>
    {/if}
  </footer>
</div>

<style>
  .chat {
    position: fixed;
    display: flex;
    flex-direction: column;
    width: min(340px, calc(100vw - 16px));
    pointer-events: auto;
    border: 1px solid var(--accent);
    border-radius: var(--radius-lg);
    background: var(--bg-elevated);
    box-shadow: var(--shadow);
    outline: none;
  }
  .chat.folded {
    display: none;
  }
  header,
  footer {
    flex: none;
    padding: 8px 10px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 6px;
    border-bottom: 1px solid var(--border);
  }
  strong {
    flex: 1;
  }
  footer {
    border-top: 1px solid var(--border);
  }
  p {
    margin: 0 0 8px;
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
