<script lang="ts">
  import { isWaiting, questionError } from "$lib/logic/chat";
  import { chatStore } from "$lib/stores/chat.svelte";
  import { localAnswersStore } from "$lib/stores/localAnswers.svelte";

  let { projectId }: { projectId: string } = $props();

  let chat = $derived(chatStore.of(projectId));
  let error = $derived(questionError(chat.draft));
  let waiting = $derived(isWaiting(chat.turns, localAnswersStore.answers));
  let input: HTMLTextAreaElement;

  $effect(() => {
    void chatStore.focusSeq;
    input.focus();
  });

  function submit() {
    if (chatStore.send(projectId, chat.draft))
      chatStore.setDraft(projectId, "");
    input.focus();
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key !== "Enter" || e.shiftKey || e.isComposing) return;
    e.preventDefault();
    submit();
  }
</script>

<div class="input">
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <div class="row">
    <textarea
      bind:this={input}
      rows="3"
      placeholder="Ask… (Enter sends, Shift+Enter: new line)"
      aria-label="Question"
      bind:value={() => chat.draft, (v) => chatStore.setDraft(projectId, v)}
      {onkeydown}></textarea>
    <button
      class="primary"
      disabled={waiting || error !== null}
      onclick={submit}
    >
      Send
    </button>
  </div>
  <p class="note">
    Small local model. It can be wrong and sees only this topic. It cannot run
    anything.
  </p>
</div>

<style>
  .input {
    flex: none;
    padding: 10px 16px 12px;
    border-top: 1px solid var(--border);
  }
  .row {
    display: flex;
    align-items: flex-end;
    gap: 8px;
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
  .error {
    margin: 0 0 8px;
    font-size: 12px;
  }
  .note {
    margin: 6px 0 0;
    font-size: 11px;
    color: var(--text-muted);
  }
</style>
