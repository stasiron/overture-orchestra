<script lang="ts">
  import { MAX_PROMPT_CHARS, type Addition } from "$lib/logic/promptWizard";
  import type { Wizard } from "$lib/types-learning";
  import WizardRules from "./WizardRules.svelte";
  import WizardWhy from "./WizardWhy.svelte";

  let {
    wizard,
    original,
    text,
    tooLong,
    missing,
    added,
    ruleIds,
    askFirst,
    onedit,
    ontogglerule,
    ontoggleask,
  }: {
    wizard: Wizard;
    original: string;
    text: string;
    tooLong: boolean;
    missing: string[];
    added: Addition[];
    ruleIds: string[];
    askFirst: boolean;
    onedit: (value: string) => void;
    ontogglerule: (id: string) => void;
    ontoggleask: () => void;
  } = $props();

  let labels = $derived(wizard.labels);
  let length = $derived([...text].length);
</script>

<section class="result">
  <h3>{labels.resultStep}</h3>

  <div class="compare">
    <div class="pane">
      <span class="label">{labels.before}</span>
      <div class="before">{original.trim()}</div>
    </div>
    <label class="pane">
      <span class="label">
        <span>{labels.after}</span>
        <span class:over={tooLong}>{length} / {MAX_PROMPT_CHARS}</span>
      </span>
      <textarea
        rows="5"
        value={text}
        aria-label={labels.after}
        oninput={(e) => onedit(e.currentTarget.value)}></textarea>
    </label>
  </div>

  {#if tooLong}
    <p class="error" role="alert">{labels.tooLong}</p>
  {/if}

  <WizardWhy {labels} {missing} {added} />
  <WizardRules {wizard} {ruleIds} {askFirst} {ontogglerule} {ontoggleask} />
</section>

<style>
  .result {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: 16px;
  }
  .compare {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.4fr);
    gap: 10px;
  }
  .pane {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .label {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    color: var(--text-muted);
  }
  .over {
    color: var(--danger);
  }
  .before,
  textarea {
    min-height: 96px;
  }
  .before {
    padding: 6px 8px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--bg);
    color: var(--text-muted);
    white-space: pre-wrap;
    word-break: break-word;
  }
  textarea {
    resize: vertical;
  }
</style>
