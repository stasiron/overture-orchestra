<script lang="ts">
  import GitMini from "$lib/components/layout/GitMini.svelte";
  import GlossaryDialog from "$lib/components/layout/GlossaryDialog.svelte";
  import { glossaryDialog } from "$lib/components/layout/glossary-dialog.svelte";
  import LimitRings from "$lib/components/layout/LimitRings.svelte";
  import ProjectList from "$lib/components/projects/ProjectList.svelte";
  import { configStore as store } from "$lib/stores/config.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
</script>

<div class="brand">2O</div>
<button
  class="now-link"
  class:active={store.view === "now"}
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
<ProjectList
  projects={store.projects}
  selectedId={store.view === "project" ? store.selectedId : null}
  onselect={(id) => store.select(id)}
  onadd={() => store.pickAndAddProject()}
/>
<GitMini />
<LimitRings />
<div class="footer-links">
  <button
    class="settings-link"
    class:active={store.view === "settings"}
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
<GlossaryDialog />

<style>
  .brand {
    font-weight: 700;
    font-size: 18px;
    padding: 14px 16px 0;
  }
  .now-link {
    margin: 10px 8px 0;
    padding: 8px 12px;
    display: flex;
    gap: 8px;
    align-items: center;
    text-align: left;
  }
  .now-link.active {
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
