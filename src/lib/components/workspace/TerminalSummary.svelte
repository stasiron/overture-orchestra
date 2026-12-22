<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { canAsk, terminalSubject } from "$lib/logic/chat";
  import { terminalAnswerId } from "$lib/logic/localAnswers";
  import { chatStore } from "$lib/stores/chat.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { localAnswersStore } from "$lib/stores/localAnswers.svelte";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import { summarizeTerminal, terminalText } from "$lib/stores/terminalText";
  import type { SessionInfo } from "$lib/types";

  let { session }: { session: SessionInfo } = $props();

  let id = $derived(terminalAnswerId(session.id));
  let answer = $derived(localAnswersStore.answers[id]);
  let off = $derived(!summariesStore.enabled && answer?.state === "error");
  let time = $derived(
    answer?.at
      ? new Date(answer.at).toLocaleTimeString([], {
          hour: "2-digit",
          minute: "2-digit",
        })
      : "",
  );

  let askable = $derived(
    answer?.state === "done" &&
      canAsk(
        summariesStore.enabled,
        !!configStore.projects.find((p) => p.id === session.projectId)?.hideAi,
      ),
  );

  // The terminal's text is read at the moment of the click.
  function ask() {
    const text = terminalText(session.id);
    chatStore.open(
      session.projectId,
      terminalSubject(session.id, session.title, text),
    );
  }

  // A click in the bar must not take the focus from the terminal.
  const keepFocus = (e: MouseEvent) => e.preventDefault();
</script>

{#if answer}
  <div class="bar" role="status">
    <span class="text {answer.state}">
      {#if answer.state === "pending"}
        Summarizing…
      {:else if off}
        Local summaries are off
      {:else}
        {answer.state === "done" ? answer.text : answer.error}
      {/if}
    </span>
    {#if off}
      <button
        onmousedown={keepFocus}
        onclick={() => configStore.openSettings("general")}
      >
        Turn on summaries
      </button>
    {:else if answer.state !== "pending"}
      <span class="time">{time}</span>
      <button
        onmousedown={keepFocus}
        onclick={() => summarizeTerminal(session)}
      >
        Summarize again
      </button>
      {#if askable}
        <button onclick={ask}>Ask about this</button>
      {/if}
    {/if}
    <button
      class="close"
      title="Close summary"
      aria-label="Close summary"
      onmousedown={keepFocus}
      onclick={() => localAnswersStore.remove(id)}
    >
      <Icon name="close" size={12} />
    </button>
  </div>
{/if}

<style>
  .bar {
    flex: none;
    max-height: 40%;
    overflow-y: auto;
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: 8px;
    padding: 6px 8px 6px 12px;
    background: var(--bg-elevated);
    border-top: 1px solid var(--border);
    font-size: 12px;
    line-height: 1.4;
  }
  .text {
    flex: 1 1 220px;
    min-width: 0;
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  .text.pending {
    font-style: italic;
    color: var(--text-muted);
  }
  .text.error {
    color: var(--danger);
  }
  .time,
  button {
    flex: none;
    font-size: 11px;
    color: var(--text-muted);
  }
  button {
    padding: 1px 6px;
    background: transparent;
  }
  .close {
    display: grid;
    place-items: center;
    padding: 2px;
    border: none;
  }
</style>
