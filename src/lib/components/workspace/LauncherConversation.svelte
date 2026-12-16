<script lang="ts">
  import { conversationsRecent } from "$lib/api/sessions";
  import {
    MODE_LABELS,
    conversationModes,
    type ModeName,
  } from "$lib/logic/agents";
  import type { AgentProfile, RecentConversation } from "$lib/types";

  let {
    projectId,
    agent,
    agents,
    mode = $bindable(),
    resumeId = $bindable(),
  }: {
    projectId: string;
    agent: AgentProfile | null;
    agents: AgentProfile[];
    mode: ModeName;
    resumeId: string | null;
  } = $props();

  let recent = $state<RecentConversation[]>([]);
  let modes = $derived(conversationModes(agent?.provider ?? null));
  /** Conversations of the same program (any profile of it can resume them). */
  let mine = $derived(
    recent.filter(
      (c) =>
        agents.find((a) => a.id === c.agentId)?.provider === agent?.provider,
    ),
  );

  $effect(() => {
    conversationsRecent(projectId)
      .then((r) => (recent = r))
      .catch(() => (recent = []));
  });

  $effect(() => {
    if (!modes.includes(mode)) mode = "new";
  });

  const when = (ms: number) =>
    new Date(ms).toLocaleString([], {
      dateStyle: "medium",
      timeStyle: "short",
    });
</script>

<div class="segmented" role="group" aria-label="Conversation">
  {#each modes as m (m)}
    <button type="button" class:on={mode === m} onclick={() => (mode = m)}>
      {MODE_LABELS[m]}
    </button>
  {/each}
</div>

{#if mode === "pick"}
  <p class="note">The agent opens its own list of past conversations.</p>
{:else if mode === "continue"}
  <p class="note">Opens the most recent conversation in this folder.</p>
{:else if mode === "resume"}
  {#if mine.length === 0}
    <p class="note">No conversations started from 2O in this project yet.</p>
  {:else}
    <ul class="recent">
      {#each mine as c (c.id)}
        <li>
          <button
            type="button"
            class:on={resumeId === c.id}
            onclick={() => (resumeId = c.id)}
          >
            <span>{c.title}</span>
            <small>{when(c.startedAtMs)}</small>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
{/if}

<style>
  .note {
    margin: 8px 0 0;
    color: var(--text-muted);
    font-size: 12px;
  }
  .recent {
    list-style: none;
    margin: 8px 0 0;
    padding: 0;
    max-height: 180px;
    overflow-y: auto;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .recent button {
    width: 100%;
    display: flex;
    justify-content: space-between;
    gap: 12px;
    border: none;
    border-radius: 0;
    background: transparent;
    padding: 8px 10px;
    text-align: left;
  }
  .recent button:hover {
    background: var(--bg-hover);
  }
  .recent button.on {
    background: var(--bg-selected);
  }
  .recent span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    color: var(--text-muted);
    white-space: nowrap;
  }
</style>
