<script lang="ts">
  import { onMount } from "svelte";
  import { planChecks } from "$lib/logic/checks";
  import { checksStore as cs } from "$lib/stores/checks.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import CheckItem from "./CheckItem.svelte";

  let sections = $derived(planChecks(ps.plans, cs.marks));

  onMount(() => {
    if (!cs.loaded) cs.load();
  });

  function pct(done: number, total: number): number {
    return total > 0 ? Math.round((done / total) * 100) : 0;
  }
</script>

<div class="checks">
  {#if cs.error}<p class="error">{cs.error}</p>{/if}

  {#if !sections.length}
    <p class="empty">
      No manual checks yet — add a <code>checks</code> list to any plan file to track
      them here.
    </p>
  {:else}
    <div class="scroll">
      {#each sections as plan (plan.planId)}
        <section class="plan">
          <header class="head">
            <div class="title-row">
              <h2>{plan.title}</h2>
              <span class="ratio" class:all={plan.done === plan.total}>
                {plan.done}/{plan.total}
              </span>
            </div>
            <div class="track" aria-hidden="true">
              <div
                class="fill"
                class:all={plan.done === plan.total}
                style:width={`${pct(plan.done, plan.total)}%`}
              ></div>
            </div>
          </header>

          {#each plan.groups as group (group.name)}
            <div class="group">
              {#if group.name}<h3>{group.name}</h3>{/if}
              <ul class="list">
                {#each group.items as item (item.key)}
                  <CheckItem
                    {item}
                    onSave={(done, note) =>
                      cs.setMark(item.key, item.check.text, done, note)}
                  />
                {/each}
              </ul>
            </div>
          {/each}
        </section>
      {/each}
    </div>
  {/if}
</div>

<style>
  .checks,
  .scroll,
  .plan,
  .head,
  .group,
  .list {
    display: flex;
    flex-direction: column;
  }
  .checks {
    flex: 1;
    min-height: 0;
    gap: 10px;
    padding: 14px 16px 0;
  }
  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    gap: 20px;
    padding-bottom: 20px;
  }
  .empty {
    color: var(--text-muted);
    margin: 4px 0;
  }
  .plan {
    gap: 12px;
    max-width: 820px;
  }
  .head,
  .group,
  .list {
    gap: 6px;
  }
  .title-row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
  }
  h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
  }
  .ratio {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-muted);
  }
  .ratio.all {
    color: var(--state-done);
  }
  .track {
    height: 5px;
    border-radius: 999px;
    background: var(--meter-track);
    overflow: hidden;
  }
  .fill {
    height: 100%;
    background: var(--accent);
    transition: width 0.2s ease;
  }
  .fill.all {
    background: var(--state-done);
  }
  h3 {
    margin: 2px 0 0;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .list {
    list-style: none;
    margin: 0;
    padding: 0;
  }
</style>
