<script lang="ts">
  import UsagePanel from "$lib/components/monitor/UsagePanel.svelte";
  import { groupByProject } from "$lib/logic/sessions";
  import { configStore as cs } from "$lib/stores/config.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import NowPlans from "./NowPlans.svelte";

  let live = $derived(ss.list.filter((s) => s.status !== "exited"));
  let groups = $derived(groupByProject(live, cs.projects));
  function openSession(projectId: string, id: string) {
    cs.select(projectId);
    ps.showTerminal(id);
  }
</script>

<div class="now">
  <h1>Now</h1>
  <UsagePanel />
  <section>
    <h2>Sessions</h2>
    {#if groups.length === 0}<p class="muted">Nothing is running.</p>{/if}
    {#each groups as g (g.project.id)}
      <div class="group" style="--c: {g.project.color}">
        <h3>{g.project.name}</h3>
        {#each g.sessions as s (s.id)}
          <button
            class="row {s.status}"
            onclick={() => openSession(g.project.id, s.id)}
          >
            <span class="dot"></span>
            <span class="title">{s.title}</span>
            {#if s.branch}<code>{s.branch}</code>{/if}
            <span class="state">
              {s.status === "waiting" ? "Needs you" : "Running"}
            </span>
          </button>
        {/each}
      </div>
    {/each}
  </section>
  <NowPlans />
</div>

<style>
  .now {
    flex: 1;
    overflow-y: auto;
    padding: 20px 24px;
    max-width: 900px;
  }
  h1 {
    margin: 0 0 16px;
    font-size: 22px;
  }
  h2 {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  h3 {
    margin: 0 0 6px;
    font-size: 14px;
    border-left: 3px solid var(--c);
    padding-left: 8px;
  }
  .group {
    margin-bottom: 14px;
  }
  .row {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 4px;
    text-align: left;
    background: var(--bg-elevated);
  }
  .title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--status-running);
  }
  .waiting .dot {
    background: var(--status-waiting);
  }
  .waiting {
    border-color: var(--status-waiting);
  }
  code,
  .state,
  .muted {
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
