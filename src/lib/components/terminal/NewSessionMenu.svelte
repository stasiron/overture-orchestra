<script lang="ts">
  import { configStore } from "$lib/stores/config.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";

  let open = $state(false);
  /** "" = PowerShell. */
  let agentId = $state<string | null>(null);
  let prompt = $state("");
  let busy = $state(false);

  /** Defaults to the project selected in the sidebar. */
  let projectId = $state<string | null>(null);
  const project = $derived(
    configStore.projects.find((p) => p.id === projectId) ??
      configStore.selected ??
      configStore.projects[0],
  );
  const agents = $derived(configStore.config?.agents ?? []);
  const chosen = $derived(agentId ?? agents[0]?.id ?? "");

  async function start() {
    if (!project || busy) return;
    busy = true;
    const ok = await ss.start({
      projectId: project.id,
      agentId: chosen || null,
      prompt: prompt.trim() ? prompt : null,
      conversation: { mode: "new" },
      external: false,
      cols: 120,
      rows: 30,
    });
    busy = false;
    if (ok) {
      open = false;
      prompt = "";
    }
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Escape") open = false;
    if (e.key === "Enter" && e.ctrlKey) start();
  }
</script>

<div class="wrap">
  <button
    class="primary"
    disabled={!project}
    title={project
      ? `New terminal in ${project.name}`
      : "Select a project first"}
    onclick={() => (open = !open)}
  >
    + New
  </button>
  {#if open && project}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div
      class="menu"
      role="dialog"
      aria-label="New terminal"
      tabindex="-1"
      {onkeydown}
    >
      <label>
        Project
        <select
          value={project.id}
          style="border-left: 4px solid {project.color}"
          onchange={(e) => (projectId = e.currentTarget.value)}
        >
          {#each configStore.projects as p (p.id)}
            <option value={p.id}>{p.name}</option>
          {/each}
        </select>
      </label>
      <label>
        Program
        <select
          value={chosen}
          onchange={(e) => (agentId = e.currentTarget.value)}
        >
          {#each agents as a (a.id)}
            <option value={a.id}>{a.label}</option>
          {/each}
          <option value="">PowerShell</option>
        </select>
      </label>
      {#if chosen}
        <label>
          Prompt (optional)
          <textarea
            rows="3"
            bind:value={prompt}
            placeholder="What should the agent do? Ctrl+Enter starts."
          ></textarea>
        </label>
      {/if}
      <div class="actions">
        <button onclick={() => (open = false)}>Cancel</button>
        <button class="primary" disabled={busy} onclick={start}>Start</button>
      </div>
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
    flex-shrink: 0;
  }
  .menu {
    position: absolute;
    bottom: calc(100% + 8px);
    right: 0;
    z-index: 10;
    width: 340px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.45);
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    color: var(--text-muted);
    font-size: 12px;
  }
  select,
  textarea {
    font-size: 14px;
  }
  textarea {
    resize: vertical;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
