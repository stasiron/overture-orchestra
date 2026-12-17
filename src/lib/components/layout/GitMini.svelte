<script lang="ts">
  import { MINI_COLORS, miniBranches } from "$lib/logic/gitMini";
  import { branchesStore as bs } from "$lib/stores/branches.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { plansStore } from "$lib/stores/plans.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import { untrack } from "svelte";

  const REFRESH_MS = 30_000;

  let projectId = $derived(
    configStore.view === "project" ? configStore.selectedId : null,
  );
  let rows = $derived(miniBranches(bs.of(projectId)));
  let cleaned = $derived(projectId === bs.projectId ? bs.cleaned : []);
  /** Changes when a session of the project starts, ends or changes state. */
  let pulse = $derived(
    sessionsStore.list
      .filter((s) => s.projectId === projectId)
      .map((s) => `${s.id}:${s.status}`)
      .join(","),
  );

  $effect(() => {
    const id = projectId;
    void pulse;
    if (!id) {
      untrack(() => bs.clear());
      return;
    }
    untrack(() => bs.load(id));
    const timer = setInterval(() => untrack(() => bs.load(id)), REFRESH_MS);
    return () => clearInterval(timer);
  });
</script>

{#if rows.length || cleaned.length}
  <section class="mini" aria-label="Branches">
    <header>Branches</header>
    {#if cleaned.length}
      <small class="cleaned" title={cleaned.join("\n")}>
        Removed {cleaned.length} merged step branch{cleaned.length === 1
          ? ""
          : "es"} and folders
      </small>
    {/if}
    {#each rows as b (`${b.repo}:${b.name}`)}
      <button
        class="row"
        title={`${b.repo ? `${b.repo}: ` : ""}${b.name} · ${b.label}`}
        onclick={() => (plansStore.view = "git")}
      >
        <span class="dot" style:background={MINI_COLORS[b.state]}></span>
        <span class="name">{b.name}</span>
        <small>{b.label}</small>
      </button>
    {/each}
  </section>
{/if}

<style>
  .mini {
    margin: 0 8px 8px;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  header {
    font-size: 11px;
    color: var(--text-muted);
    padding: 0 4px 4px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 4px;
    border: none;
    background: none;
    text-align: left;
    font-size: 12px;
    min-width: 0;
  }
  .row:hover {
    background: var(--bg-elevated);
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex: none;
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: "Cascadia Mono", monospace;
    font-size: 11px;
  }
  .cleaned {
    padding: 0 4px 4px;
  }
  small {
    color: var(--text-muted);
    white-space: nowrap;
  }
</style>
