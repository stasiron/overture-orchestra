<script lang="ts">
  import Term from "$lib/components/ui/Term.svelte";
  import { providerEnabled } from "$lib/logic/agents";
  import { groupLabel } from "$lib/logic/usage";
  import { configStore as cs } from "$lib/stores/config.svelte";
  import { usageStore as us } from "$lib/stores/usage.svelte";
  import LimitRow from "./LimitRow.svelte";

  let claudeOn = $derived(providerEnabled(cs.config, "claude"));
  let agyOn = $derived(providerEnabled(cs.config, "antigravity"));
  let agyMissing = $derived(us.agyError?.includes("not found") ?? false);
</script>

{#if claudeOn || agyOn}
  <section class="limits" aria-label="Plan limits left">
    <header>
      <span class="heading">
        <span class="title">Limits left</span>
        <Term term="Limits left" />
      </span>
      {#if agyOn}
        <button
          class="refresh"
          title={us.agyError
            ? `Antigravity: ${us.agyError}`
            : "Refresh Antigravity limits (agy usage, no tokens)"}
          disabled={us.agyLoading}
          onclick={() => us.refreshAgy()}
        >
          {us.agyLoading ? "…" : "↻"}
        </button>
      {/if}
    </header>
    {#if claudeOn}
      <LimitRow
        name="Claude Code"
        fiveHour={us.limits?.fiveHour ?? null}
        weekly={us.limits?.sevenDay ?? null}
        now={us.now}
        unknown="shown after a Claude Code session in 2O gets a reply"
      />
    {/if}
    {#if agyOn}
      {#if us.agy}
        {#each us.agy.groups as g (g.name)}
          <LimitRow
            name="Antigravity"
            detail={groupLabel(g.name)}
            fiveHour={g.fiveHour}
            weekly={g.weekly}
            now={us.now}
            unknown="no data from agy"
          />
        {/each}
      {:else if !agyMissing}
        <LimitRow
          name="Antigravity"
          fiveHour={null}
          weekly={null}
          now={us.now}
          unknown={us.agyError ?? "reading agy usage…"}
        />
      {/if}
    {/if}
  </section>
{/if}

<style>
  .limits {
    margin: auto 8px 8px;
    padding: 8px 10px 6px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .heading {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .title {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .refresh {
    border: none;
    background: transparent;
    color: var(--text-muted);
    padding: 0 4px;
  }
  .refresh:hover {
    color: var(--text);
  }
</style>
