<script lang="ts">
  import type { Plan } from "$lib/types";

  let { plan }: { plan: Plan } = $props();
</script>

{#if plan.errors.length}
  <section class="errors" role="alert">
    <strong>
      {plan.file} has errors — fix the file (or ask the orchestrator); steps cannot
      start until then.
    </strong>
    <ul>
      {#each plan.errors as e (e)}<li>{e}</li>{/each}
    </ul>
  </section>
{/if}
{#if plan.status === "draft" && !plan.errors.length}
  <section class="draft">
    <strong>This plan is a draft — steps cannot start yet.</strong>
    The orchestrator sets <code>"status": "ready"</code> in {plan.file} when they
    may.
  </section>
{/if}
{#if plan.warnings.length}
  <section class="warnings">
    <strong>Warnings</strong>
    <ul>
      {#each plan.warnings as w (w)}<li>{w}</li>{/each}
    </ul>
  </section>
{/if}

<style>
  section {
    padding: 8px 12px;
    border-radius: var(--radius);
    font-size: 12px;
  }
  .errors {
    background: var(--danger-bg);
    color: var(--danger);
  }
  .draft {
    background: var(--bg-selected);
    color: var(--text-muted);
  }
  .warnings {
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  ul {
    margin: 4px 0 0;
    padding-left: 18px;
  }
</style>
