<script lang="ts">
  import rawPlugins from "../../../../src-tauri/resources/agent-plugins.json";
  import { openLink } from "$lib/api/deploy";
  import {
    findPluginSkill,
    missingPluginCommands,
    sortRecommended,
  } from "$lib/logic/recommendedSkills";
  import { installedPlugin, updatePlugin } from "$lib/logic/programs";
  import { pluginCommands, type AgentPlugin } from "$lib/logic/skillCommands";
  import { programsStore } from "$lib/stores/programs.svelte";
  import type { Provider } from "$lib/types";
  import type { SkillInfo } from "$lib/types-skills";

  let {
    providers,
    skills,
    onRun,
    onError,
  }: {
    providers: Provider[];
    skills: SkillInfo[];
    onRun: (command: string) => void;
    onError: (message: string) => void;
  } = $props();

  const plugins = sortRecommended(rawPlugins as AgentPlugin[]);
  const labelFor = (p: Provider) =>
    p === "claude" ? "Install for Claude" : "Install for Antigravity";

  function install(plugin: AgentPlugin, provider: Provider) {
    const res = pluginCommands(plugin, [provider]);
    if (!res.ok) return onError(res.error);
    if (res.commands[0]) onRun(res.commands[0].command);
  }
</script>

<section class="recommended">
  <h2>Recommended</h2>
  {#each plugins as plugin (plugin.id)}
    {@const res = pluginCommands(plugin, providers)}
    {@const installed = findPluginSkill(plugin, skills)}
    {@const claudeId = installedPlugin(plugin.id, programsStore.plugins)}
    {@const missing = res.ok
      ? missingPluginCommands(res.commands, installed).filter(
          (c) => !(c.provider === "claude" && claudeId),
        )
      : []}
    <article class="card">
      <div class="head">
        <strong>{plugin.name}</strong>
        {#if installed || claudeId}
          {@const where = installed?.providers ?? ["claude"]}
          <span class="installed" title="Installed in {where.join(', ')}">
            Installed
          </span>
        {/if}
        {#if claudeId}
          <button onclick={() => onRun(updatePlugin(claudeId))}>Update</button>
        {/if}
        <button class="link" onclick={() => openLink(plugin.homepage)}>
          {plugin.homepage}
        </button>
      </div>
      <p class="desc">{plugin.description}</p>
      <p class="warning">{plugin.notes}</p>
      {#if !res.ok}
        <span class="muted">{res.error}</span>
      {:else if missing.length > 0}
        <div class="actions">
          {#each missing as item (item.provider)}
            <button onclick={() => install(plugin, item.provider)}>
              {labelFor(item.provider)}
            </button>
          {/each}
        </div>
      {:else if !installed && !claudeId}
        <span class="muted">
          Turn on Claude or Antigravity in General settings to install.
        </span>
      {/if}
    </article>
  {/each}
</section>

<style>
  .recommended,
  .card {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h2 {
    margin: 0;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .card {
    gap: 8px;
    padding: 12px 14px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
  }
  .head,
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .installed {
    font-size: 11px;
    padding: 1px 6px;
    border-radius: var(--radius);
    border: 1px solid var(--meter-ok);
    background: var(--bg-elevated);
    color: var(--meter-ok);
  }
  .link {
    border: none;
    background: transparent;
    padding: 0;
    color: var(--accent);
    font-size: 12px;
    text-decoration: underline;
  }
  .link:hover {
    background: transparent;
    color: var(--accent-hover);
  }
  .desc {
    margin: 0;
    font-size: 13px;
  }
  .warning {
    margin: 0;
    padding: 6px 10px;
    border-radius: var(--radius);
    background: var(--warning-bg);
    color: var(--warning-text);
    font-size: 12px;
  }
  .muted {
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
