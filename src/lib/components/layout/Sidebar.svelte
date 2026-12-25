<script lang="ts">
  import GitMini from "$lib/components/layout/GitMini.svelte";
  import { glossaryDialog } from "$lib/components/layout/glossary-dialog.svelte";
  import LimitRings from "$lib/components/layout/LimitRings.svelte";
  import MissingPrograms from "$lib/components/layout/MissingPrograms.svelte";
  import VersionInfo from "$lib/components/layout/VersionInfo.svelte";
  import UsageMini from "$lib/components/monitor/UsageMini.svelte";
  import CloneDialog from "$lib/components/projects/CloneDialog.svelte";
  import { cloneDialog } from "$lib/components/projects/clone-dialog.svelte";
  import ProjectList from "$lib/components/projects/ProjectList.svelte";
  import { configStore as store } from "$lib/stores/config.svelte";
  import { learningStore } from "$lib/stores/learning.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
</script>

<VersionInfo />
<div class="nav-links">
  <button
    class="nav-link"
    class:active={store.view === "now"}
    data-learn="screen.now"
    onclick={() => store.openNow()}
  >
    Now
    <span class="now-count">
      {sessionsStore.list.filter((s) => s.status !== "exited").length}
    </span>
    {#if sessionsStore.list.some((s) => s.status === "waiting")}
      <span class="now-waiting">needs you</span>
    {/if}
  </button>
  <button
    class="nav-link"
    class:active={store.view === "skills"}
    data-learn="screen.skills"
    onclick={() => store.openSkills()}
  >
    Skills
  </button>
  {#if learningStore.available && store.config?.learning.enabled}
    <button
      class="nav-link"
      class:active={store.view === "learn"}
      data-learn="screen.learn"
      onclick={() => store.openLearn()}
    >
      Learn
    </button>
  {/if}
</div>
<ProjectList
  projects={store.projects}
  selectedId={store.view === "project" ? store.selectedId : null}
  onselect={(id) => store.select(id)}
  onadd={() => store.pickAndAddProject()}
  onclone={() => cloneDialog.show()}
/>
<CloneDialog />
<GitMini />
<MissingPrograms />
<div class="usage-frames">
  <UsageMini />
  <LimitRings />
</div>
<div class="footer-links">
  <button
    class="settings-link"
    class:active={store.view === "settings"}
    data-learn="screen.settings"
    onclick={() => store.openSettings()}
  >
    <span aria-hidden="true">⚙</span> Settings
  </button>
  <button
    class="settings-link"
    type="button"
    onclick={() => glossaryDialog.open()}
  >
    <span aria-hidden="true">?</span> Glossary
  </button>
</div>

<style>
  .nav-links {
    margin: 10px 8px 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .nav-link {
    padding: 8px 12px;
    display: flex;
    gap: 8px;
    align-items: center;
    text-align: left;
  }
  .nav-link.active {
    background: var(--bg-selected);
    border-color: var(--accent);
  }
  .now-count {
    color: var(--text-muted);
    font-size: 12px;
  }
  .now-waiting {
    margin-left: auto;
    font-size: 11px;
    padding: 0 8px;
    border-radius: 999px;
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  /* Both frames stay together at the bottom: LimitRings' auto margin is 0 in here. */
  .usage-frames {
    margin-top: auto;
    display: flex;
    flex-direction: column;
  }
  .footer-links {
    margin: 0 8px 8px;
    display: flex;
    gap: 6px;
  }
  .settings-link {
    flex: 1;
    padding: 8px 10px;
    text-align: left;
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .settings-link.active {
    background: var(--bg-selected);
    border-color: var(--accent);
  }
</style>
