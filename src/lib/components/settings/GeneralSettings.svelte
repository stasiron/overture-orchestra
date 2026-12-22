<script lang="ts">
  import {
    SWITCHABLE_PROVIDERS,
    providerEnabled,
    toggleProvider,
  } from "$lib/logic/agents";
  import { configStore as store } from "$lib/stores/config.svelte";
  import { usageStore } from "$lib/stores/usage.svelte";
  import GitSettings from "./GitSettings.svelte";
  import LocalModelSettings from "./LocalModelSettings.svelte";
  import type { Provider } from "$lib/types";

  let disabled = $state<Provider[]>([
    ...(store.config?.disabledProviders ?? []),
  ]);
  let restoreSessions = $state(store.config?.ui.restoreSessions ?? true);
  let error = $state<string | null>(null);
  let saved = $state(false);
  let orchAgent = $derived(
    store.config?.agents.find(
      (a) => a.id === store.config?.orchestrator.agentId,
    ) ?? null,
  );
  let orchDisabled = $derived(
    orchAgent !== null && disabled.includes(orchAgent.provider),
  );

  function setProvider(p: Provider, enabled: boolean) {
    disabled = toggleProvider(disabled, p, enabled);
    saved = false;
  }

  async function save() {
    if (!store.config) return;
    error = null;
    saved = false;
    try {
      const nextDisabled = $state.snapshot(disabled);
      await store.save({
        ...store.config,
        disabledProviders: nextDisabled,
        ui: { ...store.config.ui, restoreSessions },
      });
      saved = true;
      usageStore.refreshAgy();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }
</script>

{#if store.config}
  <section>
    <fieldset>
      <legend>Providers</legend>
      <p class="hint">
        Turned-off providers are hidden from the launcher, limits and
        orchestrator instructions, and their agents cannot start.
      </p>
      <div class="providers">
        {#each SWITCHABLE_PROVIDERS as p (p.id)}
          <label class="inline">
            <input
              type="checkbox"
              checked={providerEnabled({ disabledProviders: disabled }, p.id)}
              onchange={(e) => setProvider(p.id, e.currentTarget.checked)}
            />
            {p.label}
          </label>
        {/each}
      </div>
      {#if orchDisabled && orchAgent}
        <p class="warning">
          Orchestrator agent "{orchAgent.label}" belongs to a provider that is
          turned off. Pick another agent in the Orchestrator tab.
        </p>
      {/if}
    </fieldset>

    <fieldset>
      <legend>Sessions</legend>
      <label class="inline">
        <input
          type="checkbox"
          bind:checked={restoreSessions}
          onchange={() => (saved = false)}
        />
        Restore sessions on start
      </label>
      <p class="hint">
        Offer to reopen the terminals that were open when 2O last closed, in the
        same folders and conversations.
      </p>
    </fieldset>

    <div class="actions">
      <button onclick={save}>Save general settings</button>
      {#if saved}<span class="hint">Saved</span>{/if}
    </div>
    {#if error}<p class="error">{error}</p>{/if}

    <GitSettings />
    <LocalModelSettings />
  </section>
{/if}

<style>
  section,
  fieldset {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  section {
    gap: 14px;
  }
  fieldset {
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .providers {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
  }
  label.inline {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  .hint {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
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
    gap: 8px;
    align-items: center;
  }
</style>
