<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import * as ag from "$lib/logic/agents";
  import { configStore as cs } from "$lib/stores/config.svelte";
  import { launcherStore as ls } from "$lib/stores/launcher.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import LauncherAgents from "./LauncherAgents.svelte";
  import LauncherConversation from "./LauncherConversation.svelte";

  let { note }: { note?: Snippet } = $props();
  const agents = ag.enabledAgents(cs.config);
  // The form is created anew on every opening, so it starts from the preset.
  const p = untrack(() => ls.preset) ?? {};
  let projectId = $state(
    p.projectId ?? cs.selectedId ?? cs.projects[0]?.id ?? "",
  );
  let agentId = $state(ag.pickInitialAgent(agents, p.agentId));
  let mode = $state<ag.ModeName>(p.mode ?? "new");
  let resumeId = $state<string | null>(null);
  let effort = $state<string | null>(null);
  let prompt = $state(p.prompt ?? "");
  let external = $state(false);
  let busy = $state(false);

  let agent = $derived(agents.find((a) => a.id === agentId) ?? null);
  let conversation = $derived(ag.toConversation(mode, resumeId));
  let ready = $derived(!!projectId && conversation !== null);
  ss.error = null;

  async function start(e: Event) {
    e.preventDefault();
    if (!ready || !conversation || busy) return;
    busy = true;
    const ok = await ss.start({
      projectId,
      agentId,
      prompt: mode === "new" && prompt.trim() ? prompt : null,
      conversation,
      external,
      cols: 120,
      rows: 30,
      effort: ag.effortFor(agent, effort),
    });
    busy = false;
    if (ok) ls.finish(external);
  }
</script>

<form onsubmit={start}>
  <header>
    <h2 id="launcher-title">New terminal</h2>
    <select bind:value={projectId} aria-label="Project">
      {#each cs.projects as pr (pr.id)}
        <option value={pr.id}>{pr.name}</option>
      {/each}
    </select>
  </header>
  {@render note?.()}

  <span class="label">Program</span>
  <LauncherAgents {agents} bind:selected={agentId} bind:effort />

  {#if agentId}
    <span class="label">Conversation</span>
    <LauncherConversation
      {projectId}
      {agent}
      {agents}
      bind:mode
      bind:resumeId
    />
    {#if mode === "new"}
      <!-- svelte-ignore a11y_autofocus -->
      <textarea
        bind:value={prompt}
        rows="3"
        autofocus
        onkeydown={(e) =>
          e.key === "Enter" &&
          e.ctrlKey &&
          e.currentTarget.form?.requestSubmit()}
        placeholder="Task for the agent (optional)"></textarea>
    {/if}
  {/if}

  <footer>
    <div class="segmented" role="group" aria-label="Open in">
      {#each [false, true] as ext (ext)}
        <button
          type="button"
          class:on={external === ext}
          onclick={() => (external = ext)}
        >
          {ext ? "Windows Terminal" : "In 2O"}
        </button>
      {/each}
    </div>
    {#if ss.error}<span class="error" role="alert">{ss.error}</span>{/if}
    <span class="spacer"></span>
    <button type="button" onclick={() => ls.close()}>Cancel</button>
    <button class="primary" type="submit" disabled={!ready || busy}>
      Start <kbd>Ctrl+Enter</kbd>
    </button>
  </footer>
</form>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  h2 {
    margin: 0;
    font-size: 18px;
  }
  .label {
    margin-top: 8px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  textarea {
    margin-top: 6px;
    resize: vertical;
  }
  footer {
    margin-top: 12px;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .spacer {
    flex: 1;
  }
  .error {
    color: var(--danger);
    font-size: 12px;
  }
</style>
