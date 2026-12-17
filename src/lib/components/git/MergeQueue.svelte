<script lang="ts">
  import { queueColumns } from "$lib/logic/mergeQueue";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { BranchInfo } from "$lib/types";

  let { branches }: { branches: BranchInfo[] } = $props();

  let q = $derived(queueColumns(branches, ps.plans, ss.list));
  let columns = $derived([
    {
      key: "working",
      title: "Working",
      hint: "A task session works on it",
      items: q.working,
    },
    {
      key: "open",
      title: "Open",
      hint: "Has its own commits; no session works on it and its step is not marked done",
      items: q.open,
    },
    {
      key: "review",
      title: "Review",
      hint: "Step done in its branch, merges cleanly",
      items: q.review,
    },
    {
      key: "conflict",
      title: "Conflict",
      hint: "Merging into its base would conflict",
      items: q.conflict,
    },
    {
      key: "merged",
      title: "Merged",
      hint: "All its commits are in its base",
      items: q.merged,
    },
  ]);
</script>

{#if columns.some((c) => c.items.length)}
  <section class="queue" aria-label="Merge queue">
    {#each columns as c (c.key)}
      <div class="col {c.key}">
        <h4 title={c.hint}>{c.title} <span>{c.items.length}</span></h4>
        {#each c.items as b (b.name)}
          <button
            class="chip"
            class:on={gs.selected === b.name}
            class:clash={b.conflictsWith.length > 0}
            title="{b.name} → {b.base}{b.conflictsWith
              .map((c) => `\nconflicts with ${c.branch}`)
              .join('')}"
            onclick={() => gs.select(b.name)}
          >
            {b.task ? `#${b.task.step} ${b.task.stepTitle ?? b.name}` : b.name}
            {b.conflictsWith.length ? " ⚠" : ""}
          </button>
        {/each}
      </div>
    {/each}
  </section>
{/if}

<style>
  .queue {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 10px;
  }
  .col {
    --c: var(--state-running);
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    padding: 8px;
    border-top: 2px solid var(--c);
    border-radius: var(--radius);
    background: var(--bg-elevated);
  }
  .open {
    --c: var(--text-muted);
  }
  .review {
    --c: var(--state-merge);
  }
  .conflict {
    --c: var(--danger);
  }
  .merged {
    --c: var(--state-done);
  }
  h4 {
    margin: 0 0 2px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--c);
  }
  h4 span {
    color: var(--text-muted);
  }
  .chip {
    padding: 3px 8px;
    font-size: 12px;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chip.clash {
    color: var(--danger);
  }
  .chip.on {
    border-color: var(--c);
  }
</style>
