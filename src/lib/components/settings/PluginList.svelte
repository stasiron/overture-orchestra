<script lang="ts">
  import rawPlugins from "../../../../src-tauri/resources/agent-plugins.json";
  import { openLink } from "$lib/api/deploy";
  import { pluginCommands, type AgentPlugin } from "$lib/logic/skillCommands";
  import type { Provider } from "$lib/types";

  let {
    providers,
    onRun,
    onError,
  }: {
    providers: Provider[];
    onRun: (command: string) => void;
    onError: (message: string) => void;
  } = $props();

  const plugins = rawPlugins as AgentPlugin[];

  function labelFor(provider: Provider): string {
    return provider === "claude"
      ? "Install for Claude"
      : "Install for Antigravity";
  }

  function install(plugin: AgentPlugin, provider: Provider) {
    const res = pluginCommands(plugin, [provider]);
    if (!res.ok) {
      onError(res.error);
      return;
    }
    const entry = res.commands[0];
    if (entry) onRun(entry.command);
  }
</script>

<fieldset>
  <legend>Plugins</legend>
  {#each plugins as plugin (plugin.id)}
    {@const res = pluginCommands(plugin, providers)}
    <div class="plugin">
      <div class="head">
        <strong>{plugin.name}</strong>
        <button class="link" onclick={() => openLink(plugin.homepage)}>
          {plugin.homepage}
        </button>
      </div>
      <p class="desc">{plugin.description}</p>
      <p class="warning">{plugin.notes}</p>
      <div class="actions">
        {#if res.ok && res.commands.length > 0}
          {#each res.commands as item (item.provider)}
            <button onclick={() => install(plugin, item.provider)}>
              {labelFor(item.provider)}
            </button>
          {/each}
        {:else if !res.ok}
          <span class="muted">{res.error}</span>
        {:else}
          <span class="muted">
            Turn on Claude or Antigravity in General settings to install.
          </span>
        {/if}
      </div>
    </div>
  {/each}
</fieldset>

<style>
  fieldset {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .plugin {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 10px;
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
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }
  .muted {
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
