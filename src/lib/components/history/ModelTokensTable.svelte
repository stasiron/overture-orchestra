<script lang="ts">
  import { formatTokens } from "$lib/logic/tokens";
  import { byModel } from "$lib/logic/tokensByModel";
  import { configStore } from "$lib/stores/config.svelte";
  import type { TokenStats } from "$lib/types-history";

  let { tokens }: { tokens: TokenStats[] } = $props();

  let rows = $derived(byModel(tokens, configStore.config?.agents ?? []));
</script>

{#if rows.length > 0}
  <section>
    <h2>Tokens by model</h2>
    <table>
      <thead>
        <tr>
          <th>Model</th>
          <th class="num">Sent</th>
          <th class="num">Received</th>
          <th class="num">Total</th>
          <th class="num">Share</th>
          <th class="num">Conversations</th>
        </tr>
      </thead>
      <tbody>
        {#each rows as r (r.model)}
          <tr>
            <td>
              <span class="model" title={r.model}>
                <span class="dot" style:background={r.color}></span>
                <span class="name">{r.label}</span>
              </span>
            </td>
            <td class="num" title={String(r.input)}>{formatTokens(r.input)}</td>
            <td class="num" title={String(r.output)}>
              {formatTokens(r.output)}
            </td>
            <td class="num" title={String(r.total)}>{formatTokens(r.total)}</td>
            <td class="num muted">{r.share}%</td>
            <td class="num">{r.conversations}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
{/if}

<style>
  h2 {
    margin: 0 0 6px;
    font-size: 13px;
    color: var(--text-muted);
    font-weight: 600;
  }
  table {
    border-collapse: collapse;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    text-align: left;
    padding: 5px 14px 5px 0;
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
  }
  th {
    color: var(--text-muted);
    font-weight: 500;
  }
  .num {
    text-align: right;
  }
  .model {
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
  .muted {
    color: var(--text-muted);
  }
</style>
