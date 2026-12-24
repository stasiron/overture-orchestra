<script lang="ts">
  import type { Question } from "$lib/types-learning";

  let {
    question,
    answer,
    index,
    total,
    labels,
    onanswer,
    onunknown,
    onnext,
  }: {
    question: Question;
    answer: string | null | undefined;
    index: number;
    total: number;
    labels: Record<string, string>;
    onanswer: (value: string) => void;
    onunknown: () => void;
    onnext: () => void;
  } = $props();

  let inputValue = $derived(typeof answer === "string" ? answer : "");
</script>

<section class="step">
  <p class="count">{labels.questionStep} {index + 1} / {total}</p>
  <h3>{question.ask}</h3>

  {#if question.options.length > 0}
    <div class="options">
      {#each question.options as opt (opt)}
        <button
          type="button"
          class:on={answer === opt}
          aria-pressed={answer === opt}
          onclick={() => onanswer(opt)}
        >
          {opt}
        </button>
      {/each}
    </div>
  {/if}

  <!-- svelte-ignore a11y_autofocus -->
  <input
    type="text"
    autofocus
    value={inputValue}
    placeholder={labels.answerPlaceholder}
    aria-label={question.ask}
    oninput={(e) => onanswer(e.currentTarget.value)}
    onkeydown={(e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        onnext();
      }
    }}
  />

  <div class="meta">
    <button
      type="button"
      class:on={answer === null}
      aria-pressed={answer === null}
      onclick={onunknown}
    >
      {labels.unknown}
    </button>
  </div>

  <p class="why">{question.why}</p>
</section>

<style>
  .step {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .count {
    margin: 0;
    font-size: 12px;
    color: var(--text-muted);
  }
  h3 {
    margin: 0;
    font-size: 16px;
  }
  .options {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  button.on {
    border-color: var(--accent);
    background: var(--bg-selected);
    color: var(--text);
  }
  input {
    width: 100%;
  }
  .meta {
    display: flex;
    gap: 8px;
  }
  .why {
    margin: 0;
    font-size: 13px;
    color: var(--text-muted);
  }
</style>
