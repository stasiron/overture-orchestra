<script lang="ts">
  import { createVariantCommand } from "$lib/logic/localContext";
  import { configStore } from "$lib/stores/config.svelte";
  import { localStore } from "$lib/stores/local.svelte";
  import type { InstalledModel, LocalModelConfig, ModelRole } from "$lib/types";
  import ContextSlider from "./ContextSlider.svelte";

  let { models, vramGb }: { models: InstalledModel[]; vramGb: number } =
    $props();

  const ROLES: Record<ModelRole, string> = {
    summary: "Summaries only",
    coding: "Summaries and coding",
  };
  let error = $state<string | null>(null);

  async function save(change: (cur: LocalModelConfig) => LocalModelConfig) {
    const cur = configStore.config?.localModel;
    if (!cur) return;
    error = null;
    try {
      await localStore.saveConfig(change(cur));
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }

  function setRole(name: string, role: string) {
    save((cur) => {
      const roles = { ...cur.roles };
      if (role) roles[name] = role as ModelRole;
      else delete roles[name];
      return { ...cur, roles };
    });
  }

  function setContext(name: string, context: number) {
    save((cur) => ({
      ...cur,
      contexts: { ...cur.contexts, [name]: context },
    }));
  }

  function prepare(m: InstalledModel) {
    error = null;
    try {
      const cmd = configStore.config?.localModel.command ?? "ollama";
      localStore.runInTerminal(
        createVariantCommand(cmd, m.name, m.variant, m.context),
      );
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }
</script>

{#if models.length > 0}
  <h3>Your models</h3>
  <ul>
    {#each models as m (m.name)}
      <li>
        <div class="row">
          <span class="name">{m.name}</span>
          <select
            aria-label={`Role of ${m.name}`}
            value={configStore.config?.localModel.roles[m.name] ?? ""}
            onchange={(e) => setRole(m.name, e.currentTarget.value)}
          >
            <option value="">Recommended ({ROLES[m.recommendedRole]})</option>
            <option value="summary">{ROLES.summary}</option>
            <option value="coding">{ROLES.coding}</option>
          </select>
          <span class="reason">{m.reason}</span>
        </div>
        {#if m.role === "coding"}
          {#if !m.tools}
            <p class="warning">
              This model cannot use tools, so the agent will not be able to edit
              files
            </p>
          {/if}
          <ContextSlider
            model={m}
            {vramGb}
            onCommit={(c) => setContext(m.name, c)}
          />
          <div class="row">
            {#if m.variantReady}
              <span class="ready">Ready</span>
            {:else}
              <button onclick={() => prepare(m)}>Prepare for coding</button>
            {/if}
          </div>
        {/if}
      </li>
    {/each}
  </ul>
{/if}
{#if error}<p class="error">{error}</p>{/if}

<style>
  h3 {
    margin: 0;
    font-size: 14px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 0;
    border-bottom: 1px solid var(--border);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .name {
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: 12px;
  }
  .reason {
    color: var(--text-muted);
    font-size: 12px;
  }
  .warning {
    margin: 0;
    font-size: 12px;
    color: var(--warning-text);
  }
  .ready {
    font-size: 12px;
    color: var(--meter-ok);
  }
</style>
