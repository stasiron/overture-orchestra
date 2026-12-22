<script lang="ts">
  import { tick } from "svelte";
  import { EXAMPLES } from "$lib/logic/chat";
  import { chatStore } from "$lib/stores/chat.svelte";
  import { localAnswersStore } from "$lib/stores/localAnswers.svelte";
  import { summariesStore } from "$lib/stores/summaries.svelte";

  let { projectId }: { projectId: string } = $props();

  let chat = $derived(chatStore.of(projectId));
  let list: HTMLDivElement;

  // The newest question or answer stays in sight.
  $effect(() => {
    const last = chat.turns.at(-1);
    void localAnswersStore.answers[last?.id ?? ""]?.state;
    tick().then(() => list?.scrollTo({ top: list.scrollHeight }));
  });

  function ask(question: string) {
    chatStore.send(projectId, question);
    chatStore.focusSeq += 1;
  }
</script>

<!-- The model's text is shown as plain text only: no HTML, links or commands. -->
<div class="list" bind:this={list} aria-live="polite">
  {#each chat.turns as turn, i (turn.id)}
    {@const answer = localAnswersStore.answers[turn.id]}
    <p class="msg user">{turn.question}</p>
    {#if answer?.state === "done"}
      <p class="msg bot">{answer.text}</p>
    {:else if answer?.state === "error"}
      <p class="msg failed">{answer.error}</p>
      {#if i === chat.turns.length - 1 && summariesStore.enabled}
        <button onclick={() => chatStore.retry(projectId)}>Try again</button>
      {/if}
    {:else if answer}
      <p class="msg thinking">Thinking…</p>
    {/if}
  {:else}
    {#if summariesStore.enabled}
      <p class="hint">Ask a question, for example:</p>
      {#each EXAMPLES[chat.topic.kind] as example (example)}
        <button onclick={() => ask(example)}>{example}</button>
      {/each}
    {/if}
  {/each}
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
    padding: 14px 16px;
  }
  .msg {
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
  .failed {
    color: var(--danger);
  }
  .thinking {
    font-style: italic;
    color: var(--text-muted);
  }
  .hint {
    margin: 0;
    color: var(--text-muted);
  }
  button {
    flex: none;
    text-align: left;
  }
</style>
