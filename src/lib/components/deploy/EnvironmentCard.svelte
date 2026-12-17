<script lang="ts">
  import { openLink } from "$lib/api/deploy";
  import { shortSha, stateColor } from "$lib/logic/deploy";
  import { ago } from "$lib/logic/gitLabels";
  import type { EnvironmentView } from "$lib/types";
  import type { Snippet } from "svelte";

  let {
    env,
    now,
    actions,
  }: { env: EnvironmentView; now: number; actions?: Snippet } = $props();
  let d = $derived(env.latest);
</script>

<article class="card" style="--c: {stateColor(d.state)}">
  <header>
    <span class="dot" title={d.state}></span>
    <h3 title={env.name}>{env.name}</h3>
    {#if env.production}<span class="prod">production</span>{/if}
  </header>
  <p class="line">
    <code title={d.sha ?? ""}>{shortSha(d.sha)}</code>
    {#if d.gitRef}<span class="ref">{d.gitRef}</span>{/if}
    <small>{d.state} · {ago(d.createdMs, now)}</small>
  </p>
  {#if d.description}<p class="muted">{d.description}</p>{/if}
  {#if env.branchesContaining === null}
    <p class="muted" title="Run git fetch to compare it with local branches">
      Commit not fetched locally
    </p>
  {:else if env.branchesContaining.length}
    <p class="muted">In: {env.branchesContaining.join(", ")}</p>
  {/if}
  <footer>
    {#if d.url}
      <button
        class="link"
        title={d.url}
        onclick={() => d.url && openLink(d.url)}
      >
        Open ↗
      </button>
    {/if}
    {@render actions?.()}
    <small class="count">
      {env.history.length} deployment{env.history.length === 1 ? "" : "s"}
    </small>
  </footer>
</article>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
    padding: 12px 14px;
    border: 1px solid var(--border);
    border-top: 3px solid var(--c);
    border-radius: var(--radius-lg);
    background: var(--bg-elevated);
    font-size: 12px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  h3 {
    margin: 0;
    font-size: 14px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dot {
    flex: none;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--c);
  }
  .prod {
    margin-left: auto;
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--accent);
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .line {
    display: flex;
    gap: 8px;
    align-items: baseline;
  }
  .ref {
    font-family: "Cascadia Mono", Consolas, monospace;
  }
  small,
  .muted {
    color: var(--text-muted);
  }
  footer {
    display: flex;
    gap: 6px;
    align-items: center;
    margin-top: auto;
  }
  .count {
    margin-left: auto;
  }
</style>
