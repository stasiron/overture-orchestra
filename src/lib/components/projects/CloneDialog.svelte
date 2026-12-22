<script lang="ts">
  import { RISK_LABELS } from "$lib/components/git/git-command.svelte";
  import { gitLesson } from "$lib/logic/gitLessons";
  import CloneLesson from "./CloneLesson.svelte";
  import { cloneDialog as ui } from "./clone-dialog.svelte";

  const lesson = gitLesson("clone");
</script>

<svelte:window onkeydown={(e) => ui.open && e.key === "Escape" && ui.close()} />

{#if ui.open}
  <div
    class="overlay"
    role="presentation"
    onclick={(e) => e.target === e.currentTarget && ui.close()}
  >
    <div
      class="dialog"
      role="dialog"
      aria-modal="true"
      aria-label="Clone from address"
    >
      <form
        class="form"
        onsubmit={(e) => (e.preventDefault(), void ui.submit())}
      >
        <header>
          <h2>Clone from address</h2>
          <span class="risk">{RISK_LABELS[lesson.risk]}</span>
        </header>
        <label class="field">
          <span>Repository address</span>
          <input
            type="text"
            placeholder="https://github.com/user/repo.git or git@host:user/repo.git"
            value={ui.url}
            oninput={(e) => ui.setUrl(e.currentTarget.value)}
            disabled={ui.busy}
          />
        </label>
        <label class="field">
          <span>Folder name</span>
          <input
            type="text"
            placeholder="repo"
            value={ui.name}
            oninput={(e) => ui.setName(e.currentTarget.value)}
            disabled={ui.busy}
          />
        </label>
        <div class="field">
          <span>Parent folder</span>
          <div class="folder-row">
            <input
              type="text"
              readonly
              placeholder="Choose where to create the project folder…"
              value={ui.parent}
            />
            <button
              type="button"
              onclick={() => ui.pickParent()}
              disabled={ui.busy}
            >
              Choose…
            </button>
          </div>
        </div>
        <CloneLesson command={ui.preview} {lesson} />
        {#if ui.shownError}
          <p class="error" role="alert">{ui.shownError}</p>
        {/if}
        <footer>
          <button type="button" onclick={() => ui.close()} disabled={ui.busy}>
            Cancel
          </button>
          <button class="primary" type="submit" disabled={!ui.canSubmit}>
            Clone
          </button>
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
    padding-top: 8vh;
    background: var(--overlay);
  }
  .form,
  .field {
    display: flex;
    flex-direction: column;
  }
  .dialog {
    width: min(560px, 92vw);
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
    box-shadow: var(--shadow);
  }
  .form {
    gap: 10px;
  }
  header,
  footer,
  .folder-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  header {
    justify-content: space-between;
  }
  footer {
    justify-content: flex-end;
  }
  .field {
    gap: 4px;
    font-size: 12px;
    color: var(--text-muted);
  }
  .folder-row input {
    flex: 1;
    min-width: 0;
  }
  h2,
  .error {
    margin: 0;
  }
  .risk {
    font-size: 12px;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: var(--radius);
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  .error {
    font-size: 12px;
  }
</style>
