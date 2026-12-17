<script lang="ts">
  import { openLink } from "$lib/api/deploy";
  import { shortSha, stateColor } from "$lib/logic/deploy";
  import { ago } from "$lib/logic/gitLabels";
  import type { Deployment, DeployOverview } from "$lib/types";
  import type { Snippet } from "svelte";

  let {
    overview,
    actions,
  }: { overview: DeployOverview; actions?: Snippet<[Deployment]> } = $props();

  const LIMIT = 60;
  let items = $derived(
    [
      ...overview.environments.flatMap((e) => e.history),
      ...overview.releases,
      ...overview.tags,
    ]
      .sort((a, b) => b.createdMs - a.createdMs)
      .slice(0, LIMIT),
  );
  const label = { github: "deploy", release: "release", tag: "tag" };
</script>

<section>
  <h4>History</h4>
  {#if items.length === 0}<p class="muted">Nothing yet.</p>{/if}
  <ol>
    {#each items as d, i (`${d.source}${d.id}${d.gitRef}${i}`)}
      <li style="--c: {stateColor(d.state)}">
        <span class="dot" title={d.state}></span>
        <span class="src {d.source}">{label[d.source]}</span>
        <span class="what">
          {#if d.source === "github"}<b>{d.environment}</b>{/if}
          {d.gitRef ?? ""}
          <code>{d.source === "release" ? "" : shortSha(d.sha)}</code>
          {#if d.source === "release" && d.environment}<small>
              {d.environment}
            </small>{/if}
          {#if d.description}<small>{d.description}</small>{/if}
        </span>
        {#if d.url}<button
            class="link"
            title={d.url}
            onclick={() => d.url && openLink(d.url)}
          >
            ↗
          </button>{/if}
        {@render actions?.(d)}
        <small class="when">{ago(d.createdMs, overview.takenAtMs)}</small>
      </li>
    {/each}
  </ol>
</section>

<style>
  h4 {
    margin: 0 0 8px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 12px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 3px 6px;
    border-radius: var(--radius);
  }
  li:hover {
    background: var(--bg-hover);
  }
  .dot {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--c);
  }
  .src {
    flex: none;
    width: 54px;
    font-size: 10px;
    text-transform: uppercase;
    color: var(--text-muted);
  }
  .src.release,
  .src.tag {
    color: var(--state-merge);
  }
  .what {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small,
  .muted {
    color: var(--text-muted);
  }
  .when {
    flex: none;
  }
</style>
