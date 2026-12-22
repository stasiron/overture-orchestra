<script lang="ts">
  import { canAsk } from "$lib/logic/chat";
  import { chatStore } from "$lib/stores/chat.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import ChatInput from "./ChatInput.svelte";
  import ChatMessages from "./ChatMessages.svelte";

  // The chat belongs to a project, so it is shown only on a project's screen.
  let project = $derived(
    configStore.view === "project" ? configStore.selected : null,
  );
  let shown = $derived(
    chatStore.isOpen &&
      !!project &&
      canAsk(summariesStore.enabled, project.hideAi),
  );

  // Escape closes only from inside the panel, and nothing else behind it.
  function onkeydown(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.isComposing) return;
    e.stopPropagation();
    chatStore.close();
  }
</script>

{#if shown && project}
  {@const chat = chatStore.of(project.id)}
  <!-- Not modal: terminals and the graph keep working. -->
  <div class="panel" role="dialog" aria-label="Chat" tabindex="-1" {onkeydown}>
    <header>
      <h2 title={chat.label}>{chat.label}</h2>
      {#if chat.topic.kind !== "project"}
        <button
          title="Ask about the whole project"
          onclick={() => chatStore.openProject(project.id)}
        >
          ← Project
        </button>
      {/if}
      <button onclick={() => chatStore.clear(project.id)}>New chat</button>
      <button onclick={() => chatStore.close()}>Close</button>
    </header>
    <ChatMessages projectId={project.id} />
    {#if summariesStore.enabled}
      <ChatInput projectId={project.id} />
    {:else}
      <div class="off">
        <p>
          Local summaries are off. The chat needs the local model: turn it on in
          Settings.
        </p>
        <button
          class="primary"
          onclick={() => configStore.openSettings("general")}
        >
          Turn on summaries
        </button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .panel {
    position: fixed;
    inset: 0 0 0 auto;
    /* Under the glossary (40) and the dialogs (50). */
    z-index: 30;
    width: min(420px, 100vw);
    display: flex;
    flex-direction: column;
    border-left: 1px solid var(--border);
    background: var(--bg-sidebar);
    box-shadow: var(--shadow);
    outline: none;
  }
  header {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 10px 16px;
    border-bottom: 1px solid var(--border);
  }
  h2 {
    flex: 1;
    min-width: 120px;
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 16px;
  }
  .off {
    flex: none;
    padding: 12px 16px;
    border-top: 1px solid var(--border);
  }
  .off p {
    margin: 0 0 8px;
  }
</style>
