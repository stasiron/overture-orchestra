<script lang="ts">
  import * as api from "$lib/api/git";
  import { MINI_COLORS, miniBranches } from "$lib/logic/gitMini";
  import type { MiniBranch } from "$lib/logic/gitMini";
  import { configStore } from "$lib/stores/config.svelte";
  import { plansStore } from "$lib/stores/plans.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import type { RepoSnapshot } from "$lib/types";
  import { untrack } from "svelte";

  const REFRESH_MS = 30_000;

  let rows = $state<MiniBranch[]>([]);
  let projectId = $derived(
    configStore.view === "project" ? configStore.selectedId : null,
  );
  /** Changes when a session of the project starts, ends or changes state. */
  let pulse = $derived(
    sessionsStore.list
      .filter((s) => s.projectId === projectId)
      .map((s) => `${s.id}:${s.status}`)
      .join(","),
  );

  async function load(id: string) {
    const repos = await api.gitRepos(id).catch(() => [] as string[]);
    const snaps = await Promise.all(
      repos.map((repo) =>
        api.gitSnapshot({ projectId: id, repo }).catch(() => null),
      ),
    );
    if (id === projectId)
      rows = miniBranches(snaps.filter((s): s is RepoSnapshot => !!s));
  }

  $effect(() => {
    const id = projectId;
    void pulse;
    if (!id) {
      rows = [];
      return;
    }
    untrack(() => load(id));
    const timer = setInterval(() => untrack(() => load(id)), REFRESH_MS);
    return () => clearInterval(timer);
  });
</script>

{#if rows.length}
  <section class="mini" aria-label="Branches">
    <header>Branches</header>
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
  small {
    color: var(--text-muted);
    white-space: nowrap;
  }
</style>
