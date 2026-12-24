<script lang="ts">
  import PromptHelp from "$lib/components/buddy/PromptHelp.svelte";
  import { enabledAgents } from "$lib/logic/agents";
  import { configStore } from "$lib/stores/config.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { orchestratorDialog as dlg } from "./orchestrator-dialog.svelte";
  import OrchestratorPick, { type Choice } from "./OrchestratorPick.svelte";

  let prompt = $state("");
  let busy = $state(false);
  let choice = $state<Choice>({
    agentId: null,
    effort: null,
    asDefault: false,
  });
  let label = $derived(
    enabledAgents(configStore.config).find((x) => x.id === choice.agentId)
      ?.label,
  );

  async function saveDefault() {
    const cfg = configStore.config;
    if (!cfg || !choice.agentId) return;
    await configStore.save({
      ...cfg,
      orchestrator: {
        ...cfg.orchestrator,
        agentId: choice.agentId,
        effort: choice.effort,
      },
    });
  }

  async function start(e: Event) {
    e.preventDefault();
    busy = true;
    const ok = await ps.startOrchestrator(prompt.trim() || null, {
      agentId: choice.agentId,
      effort: choice.effort,
    });
    if (ok && choice.asDefault) await saveDefault().catch(() => {});
    busy = false;
    if (ok) {
      prompt = "";
      choice.asDefault = false;
      dlg.close();
    }
  }
</script>

<svelte:window
  onkeydown={(e) => e.key === "Escape" && dlg.isOpen && dlg.close()}
/>

{#if dlg.isOpen}
  <div
    class="overlay"
    role="presentation"
    onclick={(e) => e.target === e.currentTarget && dlg.close()}
  >
    <div
      class="dialog"
      role="dialog"
      aria-modal="true"
      aria-label="Start orchestrator"
    >
      <form onsubmit={start}>
        <h2>Start orchestrator</h2>
        <p>
          {label ?? "The orchestrator agent"} starts in this project with 2O's instructions.
          It asks you questions first, then writes the plan.
        </p>
        <OrchestratorPick bind:choice />
        <!-- svelte-ignore a11y_autofocus -->
        <textarea
          bind:value={prompt}
          rows="4"
          autofocus
          placeholder="What should we build? (optional, you can also tell it in the terminal)"
        ></textarea>
        <PromptHelp
          projectId={configStore.selectedId}
          anchor="orchestrator"
          text={prompt}
          onuse={(next) => (prompt = next)}
        />
        {#if ps.error}<p class="error">{ps.error}</p>{/if}
        <footer>
          <button type="button" onclick={() => dlg.close()}>Cancel</button>
          <button class="primary" type="submit" disabled={busy}>Start</button>
        </footer>
      </form>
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
    padding-top: 12vh;
    background: var(--overlay);
    backdrop-filter: blur(3px);
  }
  .dialog {
    width: min(560px, 92vw);
  }
  form {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .dialog {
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
  p {
    margin: 0;
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
