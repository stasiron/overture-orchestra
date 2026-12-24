<script lang="ts">
  import { activeEfforts, effortFor, enabledAgents } from "$lib/logic/agents";
  import { configStore as store } from "$lib/stores/config.svelte";
  import type { AppConfig, ParallelLimits } from "$lib/types";

  const limitKeys: { key: keyof ParallelLimits; label: string }[] = [
    { key: "claude", label: "Claude" },
    { key: "antigravity", label: "Antigravity" },
    { key: "codex", label: "Codex" },
    { key: "custom", label: "Other" },
  ];

  let draft = $state<AppConfig | null>(
    store.config ? structuredClone($state.snapshot(store.config)) : null,
  );
  let available = $derived(enabledAgents(store.config));
  let orch = $derived(
    available.find((a) => a.id === draft?.orchestrator.agentId) ?? null,
  );
  let levels = $derived(orch ? activeEfforts(orch) : []);
  let error = $state<string | null>(null);
  let saved = $state(false);

  async function save() {
    if (!draft || !store.config) return;
    error = null;
    saved = false;
    try {
      const d = $state.snapshot(draft);
      // Only this form's fields; projects and agents come from the live config.
      await store.save({
        ...store.config,
        orchestrator: {
          ...d.orchestrator,
          review: store.config.orchestrator.review, // saved by ReviewSettings
          effort: effortFor(orch, d.orchestrator.effort),
        },
        taskPromptTemplate: d.taskPromptTemplate,
        parallelLimits: d.parallelLimits,
        ui: { ...store.config.ui, closeToTray: d.ui.closeToTray },
      });
      saved = true;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }
</script>

{#if draft}
  <section>
    <label>
      Orchestrator agent
      <select bind:value={draft.orchestrator.agentId}>
        {#each available as a (a.id)}<option value={a.id}>
            {a.label}
          </option>{/each}
      </select>
    </label>
    {#if orch && levels.length > 0}
      <label>
        Orchestrator level
        <select
          value={effortFor(orch, draft.orchestrator.effort)}
          onchange={(e) =>
            draft && (draft.orchestrator.effort = e.currentTarget.value)}
        >
          {#each levels as l (l)}<option value={l}>{l}</option>{/each}
        </select>
      </label>
    {/if}
    <label>
      Orchestrator instructions template
      <textarea rows="8" bind:value={draft.orchestrator.instructionsTemplate}
      ></textarea>
    </label>
    <label>
      Task prompt template <span class="hint">
        placeholders: {"{step} {plan_path} {plan_title} {project_name} {branch}"}
      </span>
      <input bind:value={draft.taskPromptTemplate} />
    </label>
    <fieldset>
      <legend>Parallel task limits per provider (1–20)</legend>
      <p class="hint">
        Limits protect your subscription quotas, RAM/CPU (every agent builds and
        tests in its own worktree) and your attention (more tasks mean more
        reviews and conflicts). A single task can still be started over the
        limit with "Run anyway".
      </p>
      <div class="limits">
        {#each limitKeys as l (l.key)}
          <label>
            {l.label}
            <input
              type="number"
              min="1"
              max="20"
              bind:value={draft.parallelLimits[l.key]}
            />
          </label>
        {/each}
      </div>
    </fieldset>
    <label class="inline">
      <input type="checkbox" bind:checked={draft.ui.closeToTray} />
      Closing the window hides 2O to the tray (agents keep running)
    </label>
    <div class="actions">
      <button onclick={save}>Save orchestrator settings</button>
      {#if saved}<span class="hint">Saved</span>{/if}
    </div>
    {#if error}<p class="error">{error}</p>{/if}
  </section>
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  label.inline {
    flex-direction: row;
    align-items: center;
    gap: 8px;
  }
  .hint {
    color: var(--text-muted);
    font-size: 12px;
  }
  fieldset {
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .limits {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 10px;
  }
  .actions {
    display: flex;
    gap: 8px;
    align-items: center;
  }
</style>
