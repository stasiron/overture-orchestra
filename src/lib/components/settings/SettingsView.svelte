<script lang="ts">
  import AgentSettings from "./AgentSettings.svelte";
  import GeneralSettings from "./GeneralSettings.svelte";
  import OrchestratorSettings from "./OrchestratorSettings.svelte";
  import ProjectSettings from "./ProjectSettings.svelte";
  import SkillsSettings from "./SkillsSettings.svelte";
  import { configStore as store } from "$lib/stores/config.svelte";

  type Tab = "general" | "projects" | "agents" | "orchestrator" | "skills";
  const tabs: { id: Tab; label: string }[] = [
    { id: "general", label: "General" },
    { id: "projects", label: "Projects" },
    { id: "agents", label: "Agents" },
    { id: "orchestrator", label: "Orchestrator" },
    { id: "skills", label: "Skills" },
  ];
  let tab = $state<Tab>("general");
</script>

<div class="settings">
  <div class="title">
    <h1>Settings</h1>
    <button onclick={() => (store.view = "project")}>Close</button>
  </div>
  <div class="tabs" role="tablist">
    {#each tabs as t (t.id)}
      <button
        role="tab"
        aria-selected={tab === t.id}
        class:active={tab === t.id}
        onclick={() => (tab = t.id)}
      >
        {t.label}
      </button>
    {/each}
  </div>
  {#if tab === "general"}
    <GeneralSettings />
  {:else if tab === "projects"}
    <ProjectSettings />
  {:else if tab === "agents"}
    <AgentSettings />
  {:else if tab === "orchestrator"}
    <OrchestratorSettings />
  {:else}
    <SkillsSettings />
  {/if}
</div>

<style>
  .settings {
    padding: 20px;
    max-width: 960px;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }
  .title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 12px;
  }
  h1 {
    margin: 0;
    font-size: 20px;
  }
  .tabs {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid var(--border);
    margin-bottom: 16px;
  }
  .tabs button {
    border: none;
    border-radius: var(--radius) var(--radius) 0 0;
    background: transparent;
    color: var(--text-muted);
  }
  .tabs button.active {
    background: var(--bg-elevated);
    color: var(--text);
  }
</style>
