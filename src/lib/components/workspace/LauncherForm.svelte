<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import { shouldNudgePrompt } from "$lib/components/buddy/prompt-wizard.svelte";
  import * as ag from "$lib/logic/agents";
  import { isLocalAgent } from "$lib/logic/localTiles";
  import { visibleAgents } from "$lib/logic/projectAi";
  import { configStore as cs } from "$lib/stores/config.svelte";
  import { launcherStore as ls } from "$lib/stores/launcher.svelte";
  import { localStore } from "$lib/stores/local.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import LauncherAgents from "./LauncherAgents.svelte";
  import LauncherConversation from "./LauncherConversation.svelte";
  import LauncherFooter from "./LauncherFooter.svelte";
  import LauncherLocal from "./LauncherLocal.svelte";
  import LauncherPrompt from "./LauncherPrompt.svelte";

  let { note }: { note?: Snippet } = $props();
  // The form is created anew on every opening, so it starts from the preset.
  const p = untrack(() => ls.preset) ?? {};
  const projectOf = (id: string) => cs.projects.find((x) => x.id === id);
  const allowed = (id: string) =>
    visibleAgents(projectOf(id), ag.enabledAgents(cs.config), p.allowAgents);
  const startProject = p.projectId ?? cs.selectedId ?? cs.projects[0]?.id ?? "";
  let projectId = $state(startProject);
  let agentId = $state(ag.pickInitialAgent(allowed(startProject), p.agentId));
  let chat = $state<string | null>(null);
  let chatError = $state<string | null>(null);
  let mode = $state<ag.ModeName>(p.mode ?? "new");
  let resumeId = $state<string | null>(null);
  let effort = $state<string | null>(null);
  let prompt = $state(p.prompt ?? "");
  let external = $state(false);
  let busy = $state(false);
  let nudged = $state(false);
  let agents = $derived(allowed(projectId));
  let agent = $derived(agents.find((a) => a.id === agentId) ?? null);
  let conversation = $derived(chat ? null : ag.toConversation(mode, resumeId));
  let ready = $derived(!!projectId && (!!chat || conversation !== null));
  ss.error = null;
  $effect(() => {
    if (agentId && !agents.some((a) => a.id === agentId)) agentId = null;
  });
  async function doStart() {
    if (!ready || busy) return;
    busy = true;
    chatError = null;
    if (chat) {
      chatError = await localStore.startChat(chat, projectId);
      if (!chatError) ls.finish(false);
    } else if (conversation) {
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
      if (ok) ls.finish(external);
    }
    busy = false;
  }
  async function start(e: Event) {
    e.preventDefault();
    if (!ready || busy) return;
    const check = !chat && agentId && mode === "new" && !nudged;
    if (check && shouldNudgePrompt(projectId, prompt)) return (nudged = true);
    await doStart();
  }
</script>

<form onsubmit={start}>
  <header>
    <h2 id="launcher-title">New terminal</h2>
    <select bind:value={projectId} aria-label="Project">
      {#each cs.projects as pr (pr.id)}<option value={pr.id}>
          {pr.name}
        </option>{/each}
    </select>
  </header>
  {@render note?.()}
  <span class="label">Program</span>
  <LauncherAgents
    agents={agents.filter((a) => !isLocalAgent(a))}
    bind:selected={agentId}
    bind:effort
    otherSelected={!!chat}
    onselect={() => (chat = null)}
  />
  <LauncherLocal
    show={!projectOf(projectId)?.hideAi || !!p.allowAgents}
    agentsOnly={p.agentsOnly}
    {agent}
    bind:agentId
    bind:chat
  />
  {#if agentId && !chat}
    <span class="label">Conversation</span>
    <LauncherConversation
      {projectId}
      {agent}
      {agents}
      bind:mode
      bind:resumeId
    />
    {#if mode === "new"}
      <LauncherPrompt
        bind:prompt
        {projectId}
        bind:nudged
        onsendanyway={doStart}
      />
    {/if}
  {/if}
  <LauncherFooter
    bind:external
    showExternal={!chat}
    error={chat ? chatError : ss.error}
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
</style>
