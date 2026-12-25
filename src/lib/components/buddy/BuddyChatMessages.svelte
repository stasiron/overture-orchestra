<script lang="ts">
  import { tick } from "svelte";
  import { buddyChatStore as chat } from "$lib/stores/buddy-chat.svelte";
  import type { Place } from "$lib/types-learning";

  let {
    labels,
    places,
    seen,
  }: {
    labels: Record<string, string>;
    places: Place[];
    /** Whether the element of a place is on screen. */
    seen: (id: string) => boolean;
  } = $props();

  let list: HTMLDivElement;

  // The newest question or answer stays in sight.
  $effect(() => {
    void [chat.messages, chat.pending, chat.error];
    tick().then(() => list?.scrollTo({ top: list.scrollHeight }));
  });
</script>

<!-- The model's text is shown as plain text only: no HTML, links or commands. -->
<div class="list" bind:this={list} aria-live="polite">
  {#each chat.messages as message, i (i)}
    <p class="msg {message.role}">{message.text}</p>
    {@const place = places.find((p) => p.id === message.place)}
    {#if place}
      {#if seen(place.id)}
        <button title={place.label} onclick={() => chat.show(place.id)}>
          {labels.showMe}: {place.label}
        </button>
      {:else}
        <p class="muted">{place.label}</p>
      {/if}
    {/if}
  {:else}
    <p class="muted">{labels.chatEmpty}</p>
  {/each}
  {#if chat.pending}<p class="muted">{labels.thinking}</p>{/if}
  {#if chat.error}
    <p class="error" role="alert">{chat.error}</p>
    <button onclick={() => chat.toSettings()}>
      {labels.openSettings}
    </button>
  {/if}
</div>

<style>
  .list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    padding: 10px;
  }
  p {
    flex: none;
    max-width: 100%;
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
  }
  .user {
    align-self: flex-end;
    max-width: 85%;
    padding: 6px 10px;
    border-radius: var(--radius-lg);
    background: var(--bg-selected);
  }
  .muted {
    color: var(--text-muted);
  }
  button {
    flex: none;
  }
</style>
