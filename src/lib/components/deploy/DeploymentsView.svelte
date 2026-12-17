<script lang="ts">
  import { deployStore as ds } from "$lib/stores/deploy.svelte";
  import type { Project } from "$lib/types";
  import { untrack } from "svelte";
  import DeployToolbar from "./DeployToolbar.svelte";
  import DeployMatrix from "./DeployMatrix.svelte";
  import DeployTimeline from "./DeployTimeline.svelte";
  import EnvironmentCard from "./EnvironmentCard.svelte";
  import OrchestratorNotes from "./OrchestratorNotes.svelte";
  import PreparePromptButton from "./PreparePromptButton.svelte";

  let { project }: { project: Project } = $props();

  const REFRESH_MS = 60_000;
  let o = $derived(ds.overview);
  let latestIds = $derived(
    new Set(o?.environments.map((e) => e.latest.id) ?? []),
  );
  let empty = $derived(
    !!o &&
      !o.environments.length &&
      !o.releases.length &&
      !o.tags.length &&
      !o.notes.length,
  );

  $effect(() => {
    const id = project.id;
    untrack(() => ds.open(id));
    const timer = setInterval(
      () => untrack(() => ds.refresh(false)),
      REFRESH_MS,
    );
    return () => clearInterval(timer);
  });
</script>

<div class="deploy">
  <DeployToolbar />

  {#if ds.error}<p class="note error">{ds.error}</p>{/if}
  {#each o?.warnings ?? [] as w (w)}<p class="note">{w}</p>{/each}

  {#if !o}
    {#if !ds.error}<p class="muted">Reading deployments…</p>{/if}
  {:else if empty}
    <p class="muted">
      No deployments found. 2O reads GitHub deployments (Vercel, GitHub
      Actions), GitHub releases, git tags and what the plans' notes say about
      deployments. It never deploys anything itself.
    </p>
  {:else}
    <div class="scroll">
      {#if o.environments.length}
        <div class="cards">
          {#each o.environments as env (env.name)}
            {@const prev = env.history.find(
              (d, i) => i > 0 && d.state !== "failure",
            )}
            <EnvironmentCard {env} now={o.takenAtMs}>
              {#snippet actions()}
                {#if prev}
                  <PreparePromptButton
                    env={env.name}
                    deployment={prev}
                    label="Roll back…"
                  />
                {/if}
              {/snippet}
            </EnvironmentCard>
          {/each}
        </div>
      {/if}
      <div class="columns">
        <DeployTimeline overview={o}>
          {#snippet actions(d)}
            {#if d.source === "github" && !latestIds.has(d.id)}
              <PreparePromptButton
                env={d.environment}
                deployment={d}
                label="Roll back here…"
              />
            {/if}
          {/snippet}
        </DeployTimeline>
        <div class="side">
          <DeployMatrix rows={o.matrix} />
          <OrchestratorNotes notes={o.notes} />
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .deploy {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 16px 0;
  }
  .note {
    margin: 0;
    padding: 6px 10px;
    border-radius: var(--radius);
    font-size: 12px;
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  .note.error {
    background: var(--danger-bg);
    color: var(--danger);
  }
  .muted {
    color: var(--text-muted);
    max-width: 720px;
  }
  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding-bottom: 16px;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 10px;
  }
  .columns {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    gap: 20px;
  }
  .side {
    display: flex;
    flex-direction: column;
    gap: 16px;
    min-width: 0;
  }
</style>
