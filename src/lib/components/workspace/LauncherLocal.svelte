<script lang="ts">
  import { onMount } from "svelte";
  import { agentSubtitle } from "$lib/logic/agents";
  import { buildLocalTiles, isLocalAgent } from "$lib/logic/localTiles";
  import { configStore as cs } from "$lib/stores/config.svelte";
  import { launcherStore as ls } from "$lib/stores/launcher.svelte";
  import { localStore } from "$lib/stores/local.svelte";
  import type { AgentProfile } from "$lib/types";

  let {
    show,
    agentsOnly = false,
    agent = null,
    agentId = $bindable(),
    chat = $bindable(),
  }: {
    show: boolean;
    agentsOnly?: boolean;
    agent?: AgentProfile | null;
    agentId: string | null;
    chat: string | null;
  } = $props();

  let tiles = $derived(
    show
      ? buildLocalTiles({
          models: localStore.models,
          agents: cs.config?.agents ?? [],
          disabledProviders: cs.config?.disabledProviders ?? [],
          agentsOnly,
        })
      : [],
  );
  let mapWarning = $derived(agentsOnly && !!agent && isLocalAgent(agent));
  onMount(() => void localStore.refresh());
  $effect(() => {
    if (chat && !tiles.some((t) => t.kind === "chat" && t.name === chat)) {
      chat = null;
    }
  });
  const openSetup = () => (ls.close(), cs.openSettings("local"));
  const pick = (nextAgent: string | null, nextChat: string | null) => {
    agentId = nextAgent;
    chat = nextChat;
  };
</script>

{#if show && tiles.length > 0}
  <span class="label">Local models</span>
  <div class="tiles" role="radiogroup" aria-label="Local models">
    {#each tiles as t (t.key)}
      {#if t.kind === "agent"}
        <button
          type="button"
          role="radio"
          aria-checked={agentId === t.agent.id && !chat}
          class:on={agentId === t.agent.id && !chat}
          style="--tile-color: {t.agent.color}"
          onclick={() => pick(t.agent.id, null)}
        >
          <strong>{t.agent.label}</strong>
          <small>{agentSubtitle(t.agent)}</small>
        </button>
      {:else if t.kind === "chat"}
        <button
          type="button"
          role="radio"
          aria-checked={chat === t.name}
          class:on={chat === t.name}
          style="--tile-color: var(--usage-own)"
          onclick={() => pick(null, t.name)}
        >
          <strong>{t.name}</strong><small>Chat only</small>
        </button>
      {:else}
        <button type="button" onclick={openSetup}>
          <strong>
            {t.kind === "setup" ? t.name : "Set up a local model"}
          </strong>
          <small>{t.kind === "setup" ? "Set up" : t.subtitle}</small>
        </button>
      {/if}
    {/each}
  </div>
{/if}
{#if mapWarning}
  <p class="warning">
    A local model can be slow and may not finish the map of a larger project
  </p>
{/if}

<style>
  .label {
    margin-top: 8px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 8px;
  }
  button {
    --tile-color: var(--text-muted);
    display: flex;
    flex-direction: column;
    gap: 2px;
    text-align: left;
    padding: 10px 12px;
    border-radius: var(--radius);
    border-left: 3px solid var(--tile-color);
    background: var(--bg-elevated);
  }
  button.on {
    background: color-mix(in srgb, var(--tile-color) 16%, var(--bg-elevated));
    border-color: var(--tile-color);
  }
  strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    color: var(--text-muted);
    font-size: 11px;
  }
  .warning {
    margin: 2px 0 0;
    padding: 6px 10px;
    border-radius: var(--radius);
    background: var(--warning-bg);
    color: var(--warning-text);
    font-size: 12px;
  }
</style>
