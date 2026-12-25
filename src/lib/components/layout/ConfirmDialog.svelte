<script lang="ts">
  import { confirmDialog as dlg } from "./confirm-dialog.svelte";

  /** `showModal` traps the focus; closing by hand puts it back where it was. */
  function modal(node: HTMLDialogElement) {
    const before = document.activeElement as HTMLElement | null;
    node.showModal();
    return () => {
      node.close();
      before?.focus();
    };
  }
</script>

{#if dlg.question}
  <dialog
    aria-modal="true"
    aria-label={dlg.question.action}
    aria-describedby="confirm-message"
    oncancel={(e) => (e.preventDefault(), dlg.answer(false))}
    {@attach modal}
  >
    <p id="confirm-message">{dlg.question.message}</p>
    <footer>
      <!-- svelte-ignore a11y_autofocus -->
      <button type="button" autofocus onclick={() => dlg.answer(false)}>
        Cancel
      </button>
      <button type="button" class="danger" onclick={() => dlg.answer(true)}>
        {dlg.question.action}
      </button>
    </footer>
  </dialog>
{/if}

<style>
  dialog {
    width: min(440px, 92vw);
    margin-top: 12vh;
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
    color: var(--text);
    box-shadow: var(--shadow);
  }
  dialog::backdrop {
    background: var(--overlay);
    backdrop-filter: blur(3px);
  }
  p {
    margin: 0 0 16px;
    overflow-wrap: anywhere;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
