<script lang="ts">
  import SkillStates from "$lib/components/skills/SkillStates.svelte";
  import { stepSkillsDialog as dlg } from "./step-skills-dialog.svelte";

  let title = $derived.by(() => {
    const t = dlg.target;
    if (!t) return "";
    if (t.kind === "step") return `Skills for step ${t.steps[0].id}`;
    const unit = t.steps.length === 1 ? "step" : "steps";
    return `Skills for wave ${t.wave} (${t.steps.length} ${unit})`;
  });

  let hint = $derived.by(() => {
    const t = dlg.target;
    if (!t) return "";
    const step = t.kind === "step" ? `step ${t.steps[0].id}` : "step N";
    return `Changes apply from the next "Run" or "Continue ${step} conversation". The plan file is not changed.`;
  });
</script>

<svelte:window
  onkeydown={(e) => e.key === "Escape" && dlg.target && dlg.close()}
/>

{#if dlg.target}
  <div
    class="overlay"
    role="presentation"
    onclick={(e) => e.target === e.currentTarget && dlg.close()}
  >
    <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="ss-h">
      <h2 id="ss-h">{title}</h2>
      <p class="muted">{hint}</p>
      {#if dlg.error}<p class="error">{dlg.error}</p>{/if}
      <div class="body">
        {#if dlg.loading}
          <p class="muted">Loading skills…</p>
        {:else}
          <SkillStates
            items={dlg.items}
            choice={dlg.draft}
            onChange={(next, ids) => dlg.change(next, ids)}
            mixed={dlg.mixed}
            currentLabels={dlg.currentLabels}
            notes={dlg.notes}
          />
        {/if}
      </div>
      <footer>
        <div class="group">
          <button
            type="button"
            disabled={dlg.busy || dlg.loading}
            onclick={() => dlg.resetToPlan()}
          >
            Back to the plan
          </button>
          <button
            type="button"
            disabled={dlg.busy || dlg.loading || dlg.items.length === 0}
            title="Runs the step without any skills, to compare cost and quality"
            onclick={() => dlg.plainAgent()}
          >
            Plain agent
          </button>
        </div>
        <div class="group">
          <button type="button" disabled={dlg.busy} onclick={() => dlg.close()}>
            Cancel
          </button>
          <!-- svelte-ignore a11y_autofocus -->
          <button
            type="button"
            class="primary"
            autofocus
            disabled={dlg.busy || dlg.loading}
            onclick={() => dlg.save()}
          >
            Save
          </button>
        </div>
      </footer>
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: start center;
    padding-top: 8vh;
    background: var(--overlay);
    backdrop-filter: blur(3px);
  }
  .dialog {
    width: min(760px, 94vw);
    max-height: 82vh;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
    box-shadow: var(--shadow);
  }
  h2 {
    margin: 0;
    font-size: 18px;
  }
  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
  .body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  footer {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }
  .group {
    display: flex;
    gap: 8px;
  }
</style>
