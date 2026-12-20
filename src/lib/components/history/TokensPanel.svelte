<script lang="ts">
  import { formatTokens, modelTip, summarizeTokens } from "$lib/logic/tokens";
  import type { ModelShare } from "$lib/logic/tokens";
  import { configStore } from "$lib/stores/config.svelte";
  import type { TokenStats } from "$lib/types-history";

  let {
    tokens,
    showProjects,
  }: { tokens: TokenStats[]; showProjects: boolean } = $props();

  let summary = $derived(
    summarizeTokens(tokens, configStore.config?.agents ?? []),
  );
  const projectName = (id: string) =>
    configStore.projects.find((p) => p.id === id)?.name ?? id;
  const ioText = (input: number, output: number) =>
    `${formatTokens(input)} in / ${formatTokens(output)} out`;
</script>

{#snippet bar(models: ModelShare[], small = false)}
  <div class="bar" class:small role="img" aria-label="Tokens by model">
    {#each models as m (m.model)}
      <div
        class="seg"
        style:flex={m.total}
        style:background={m.color}
        title={modelTip(m)}
      ></div>
    {/each}
  </div>
{/snippet}

<section class="panel">
  <h2>Tokens</h2>
  {#if summary.total.total === 0}
    <p class="muted">
      No token data yet — Claude sessions report it through the status line
    </p>
  {:else}
    <div class="headline">
      <span class="total">{formatTokens(summary.total.total)}</span>
      <span class="muted">
        {ioText(summary.total.input, summary.total.output)}
      </span>
    </div>
    {@render bar(summary.total.models)}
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
            {@render bar(p.models, true)}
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
  h2 {
    font-weight: 600;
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
  .bar {
    display: flex;
    gap: 1px;
    height: 10px;
    border-radius: 5px;
    overflow: hidden;
    background: var(--meter-track);
  }
  .bar.small {
    height: 8px;
  }
  .seg {
    min-width: 3px;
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
