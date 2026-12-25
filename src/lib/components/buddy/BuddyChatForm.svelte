<script lang="ts">
  import { requestPlaces, sessionInView } from "$lib/logic/buddyChat";
  import { questionError } from "$lib/logic/chat";
  import { buddyChatStore as chat } from "$lib/stores/buddy-chat.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import { terminalText } from "$lib/stores/terminalText";
  import type { Place } from "$lib/types-learning";

  let {
    labels,
    places,
    seen,
  }: {
    labels: Record<string, string>;
    places: Place[];
    /** Whether an anchor is on screen. */
    seen: (anchor: string) => boolean;
  } = $props();

  const focusedSession = () =>
    document.activeElement
      ?.closest('[data-learn^="session."]')
      ?.getAttribute("data-learn")
      ?.slice("session.".length) ?? null;
  // Read before the input takes the focus.
  let last = $state(focusedSession());
  let input = $state<HTMLTextAreaElement>();
  /** The session whose text goes with the questions; another one is not ticked. */
  let included = $state<string | null>(null);

  let session = $derived.by(() => {
    const ids = sessionsStore.list.map((s) => s.id);
    const visible = ids.filter((id) => seen(`session.${id}`));
    return sessionsStore.byId(sessionInView(visible, last));
  });
  let problem = $derived(questionError(chat.draft));

  $effect(() => {
    if (!input || !chat.wantsFocus) return;
    chat.wantsFocus = false;
    input.focus();
  });

  function send() {
    if (problem !== null || chat.pending) return;
    const inProject = configStore.view === "project";
    const read = session && included === session.id ? session : null;
    void chat.send({
      projectId:
        read?.projectId ?? ((inProject && configStore.selectedId) || ""),
      question: chat.draft,
      places: requestPlaces(places),
      terminal: read && terminalText(read.id),
    });
    input?.focus();
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key !== "Enter" || e.shiftKey || e.isComposing) return;
    e.preventDefault();
    send();
  }
</script>

<svelte:window onfocusin={() => (last = focusedSession() ?? last)} />

{#if session}
  <label>
    <input
      type="checkbox"
      checked={included === session.id}
      onchange={(e) =>
        (included = e.currentTarget.checked ? session!.id : null)}
    />
    {labels.includeTerminal} ({session.title})
  </label>
{/if}
{#if chat.draft.trim() && problem}<p class="error" role="alert">
    {problem}
  </p>{/if}
<div class="row">
  <textarea
    bind:this={input}
    bind:value={chat.draft}
    rows="2"
    placeholder={labels.chatPlaceholder}
    aria-label={labels.chatPlaceholder}
    {onkeydown}></textarea>
  <button
    class="primary"
    disabled={!!chat.pending || problem !== null}
    onclick={send}
  >
    {labels.send}
  </button>
</div>
<p class="note">{labels.chatNote}</p>

<style>
  label {
    display: block;
    margin-bottom: 6px;
    font-size: 12px;
  }
  .error {
    margin: 0 0 8px;
    font-size: 12px;
  }
  .row {
    display: flex;
    align-items: flex-end;
    gap: 6px;
  }
  textarea {
    flex: 1;
    min-width: 0;
    resize: none;
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .note {
    margin: 6px 0 0;
    font-size: 11px;
    color: var(--text-muted);
  }
</style>
