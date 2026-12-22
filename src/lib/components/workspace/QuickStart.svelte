<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { agentSubtitle, canContinue, enabledAgents } from "$lib/logic/agents";
  import { visibleAgents } from "$lib/logic/projectAi";
  import { configStore } from "$lib/stores/config.svelte";
  import { launcherStore } from "$lib/stores/launcher.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { AgentProfile, ConversationMode, Project } from "$lib/types";

  let { project }: { project: Project } = $props();

  let agents = $derived(
    visibleAgents(project, enabledAgents(configStore.config)),
  );

  function start(agent: AgentProfile | null, conversation: ConversationMode) {
    ss.start({
      projectId: project.id,
      agentId: agent?.id ?? null,
      prompt: null,
      conversation,
      external: false,
      cols: 120,
      rows: 30,
    });
  }
</script>

<div class="empty">
  <h2>Start a terminal in {project.name}</h2>
  <p class="hint">
    Open as many as you need: they tile side by side and scroll when there are
    many. Press <kbd>Ctrl+Shift+T</kbd> for all options.
  </p>
  <div class="cards">
    {#each agents as a (a.id)}
      <div class="agent" style="--agent-color: {a.color}">
        <button class="main" onclick={() => start(a, { mode: "new" })}>
          <span class="swatch"></span>
          <strong>{a.label}</strong>
          <small>{agentSubtitle(a)}</small>
        </button>
        {#if canContinue(a.provider)}
          <button class="link" onclick={() => start(a, { mode: "continue" })}>
            <Icon name="history" size={14} /> Continue last
          </button>
        {/if}
      </div>
    {/each}
    <div class="agent" style="--agent-color: var(--text-muted)">
      <button class="main" onclick={() => start(null, { mode: "new" })}>
        <span class="swatch"><Icon name="terminal" /></span>
        <strong>PowerShell</strong>
        <small>Plain shell in the project folder</small>
      </button>
    </div>
  </div>
  <button
    class="more"
    onclick={() => launcherStore.open({ projectId: project.id })}
  >
    {project.hideAi
      ? "More options: Windows Terminal…"
      : "More options: prompt, past conversations, Windows Terminal…"}
  </button>
</div>

<style>
  .empty {
    margin: auto;
    max-width: 880px;
    width: 100%;
    padding: 24px;
    text-align: center;
  }
  h2 {
    margin: 0 0 6px;
    font-size: 22px;
  }
  .hint {
    color: var(--text-muted);
    margin: 0 0 24px;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 12px;
    text-align: left;
  }
  .agent {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-elevated);
    overflow: hidden;
    transition: border-color 0.15s;
  }
  .agent:hover {
    border-color: var(--agent-color);
  }
  .main {
    border: none;
    background: transparent;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    text-align: left;
  }
  .swatch {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    background: color-mix(in srgb, var(--agent-color) 22%, transparent);
    border: 1px solid var(--agent-color);
  }
  small {
    color: var(--text-muted);
  }
  .link {
    border: none;
    border-top: 1px solid var(--border);
    border-radius: 0;
    background: transparent;
    color: var(--text-muted);
    padding: 8px 16px;
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .link:hover,
  .more:hover {
    color: var(--text);
  }
  .more {
    margin-top: 20px;
    border: none;
    background: transparent;
    color: var(--accent);
  }
</style>
