<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import * as ag from "$lib/logic/agents";
  import { visibleAgents } from "$lib/logic/projectAi";
  import { configStore as cs } from "$lib/stores/config.svelte";
  import { launcherStore as ls } from "$lib/stores/launcher.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import LauncherAgents from "./LauncherAgents.svelte";
  import LauncherConversation from "./LauncherConversation.svelte";
  import LauncherFooter from "./LauncherFooter.svelte";

  let { note }: { note?: Snippet } = $props();
  const all = ag.enabledAgents(cs.config);
  // The form is created anew on every opening, so it starts from the preset.
  const p = untrack(() => ls.preset) ?? {};
  const allowed = (id: string) =>
    visibleAgents(
      cs.projects.find((x) => x.id === id),
      all,
      p.allowAgents,
    );
  const startProject = p.projectId ?? cs.selectedId ?? cs.projects[0]?.id ?? "";
  let projectId = $state(startProject);
  let agentId = $state(ag.pickInitialAgent(allowed(startProject), p.agentId));
  let mode = $state<ag.ModeName>(p.mode ?? "new");
  let resumeId = $state<string | null>(null);
  let effort = $state<string | null>(null);
  let prompt = $state(p.prompt ?? "");
  let external = $state(false);
  let busy = $state(false);
  let agents = $derived(allowed(projectId));
  let agent = $derived(agents.find((a) => a.id === agentId) ?? null);
  let conversation = $derived(ag.toConversation(mode, resumeId));
  let ready = $derived(!!projectId && conversation !== null);
  ss.error = null;
  $effect(() => {
    if (agentId !== null && !agents.some((a) => a.id === agentId)) {
      agentId = null;
    }
  });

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

  <LauncherFooter
    bind:external
    error={ss.error}
    {ready}
    {busy}
    oncancel={() => ls.close()}
  />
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
</style>
