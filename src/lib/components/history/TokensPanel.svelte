<script lang="ts">
  import { sumUsd, usd } from "$lib/logic/cost";
  import { formatTokens, modelTip, summarizeTokens } from "$lib/logic/tokens";
  import { configStore } from "$lib/stores/config.svelte";
  import type { TokenStats } from "$lib/types-history";
  import TokenBar from "./TokenBar.svelte";

  let {
    tokens,
    showProjects,
  }: { tokens: TokenStats[]; showProjects: boolean } = $props();

  let summary = $derived(
    summarizeTokens(tokens, configStore.config?.agents ?? []),
  );
  let claudeUsd = $derived(
    sumUsd(tokens.filter((t) => t.input === null).map((t) => t.costUsd)),
  );
  const projectName = (id: string) =>
    configStore.projects.find((p) => p.id === id)?.name ?? id;
  const ioText = (input: number, output: number) =>
    `${formatTokens(input)} in / ${formatTokens(output)} out`;
</script>

<section class="panel">
  <h2>Tokens and cost</h2>
  {#if claudeUsd !== null}
    <div class="headline">
      <span class="total">{usd(claudeUsd)}</span>
      <span class="muted">Claude, estimate at API list prices</span>
    </div>
  {/if}
  {#if summary.total.total === 0}
    {#if claudeUsd === null}
      <p class="muted">No token or cost data yet</p>
    {/if}
  {:else}
    <div class="headline">
      <span class="total">{formatTokens(summary.total.total)}</span>
      <span class="muted">
        {ioText(summary.total.input, summary.total.output)}
      </span>
    </div>
    <TokenBar models={summary.total.models} />
    <div class="legend">
      {#each summary.total.models as m (m.model)}
        <span class="item" title={modelTip(m)}>
          <span class="dot" style:background={m.color}></span>
          <span>{m.model}</span>
          <span class="muted">{formatTokens(m.total)} ({m.pct}%)</span>
        </span>
      {/each}
    </div>
    {#if showProjects && summary.projects.length > 0}
      <div class="projects">
        {#each summary.projects as p (p.projectId)}
          <div class="proj-row">
            <span class="proj-name" title={projectName(p.projectId)}>
              {projectName(p.projectId)}
            </span>
            <TokenBar models={p.models} />
            <span class="muted" title={ioText(p.input, p.output)}>
              {formatTokens(p.total)}
            </span>
          </div>
        {/each}
      </div>
    {/if}
  {/if}
</section>

<style>
  .panel,
  .projects {
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-width: 720px;
    font-variant-numeric: tabular-nums;
  }
  h2,
  .muted {
    margin: 0;
    font-size: 13px;
    color: var(--text-muted);
  }
  .headline {
    display: flex;
    align-items: baseline;
    gap: 10px;
  }
  .total {
    font-size: 26px;
    font-weight: 700;
    line-height: 1.1;
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    font-size: 12px;
  }
  .item {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }
  .projects {
    gap: 6px;
    padding-top: 8px;
    border-top: 1px solid var(--border);
  }
  .proj-row {
    display: grid;
    grid-template-columns: minmax(90px, 150px) 1fr 56px;
    align-items: center;
    gap: 10px;
    font-size: 12px;
  }
  .proj-row > :last-child {
    text-align: right;
  }
  .proj-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
