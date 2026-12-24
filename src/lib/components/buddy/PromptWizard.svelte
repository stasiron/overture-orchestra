<script lang="ts">
  import { learningStore } from "$lib/stores/learning.svelte";
  import { promptWizard as dlg } from "./prompt-wizard.svelte";
  import WizardFooter from "./WizardFooter.svelte";
  import WizardKind from "./WizardKind.svelte";
  import WizardQuestion from "./WizardQuestion.svelte";
  import WizardResult from "./WizardResult.svelte";

  let pack = $derived(learningStore.pack);
  let wizard = $derived(dlg.wizard);
  let req = $derived(dlg.request);
  let flow = $derived(dlg.flow);
  let kind = $derived(dlg.kind);
  let open = $derived(
    req !== null &&
      wizard !== null &&
      flow !== null &&
      learningStore.active(req.projectId),
  );

  function onKey(e: KeyboardEvent) {
    const launcher = e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "t";
    if (!open || (e.key !== "Escape" && !launcher)) return;
    // Stop sibling window listeners so Launcher / OrchestratorDialog stay open.
    e.preventDefault();
    e.stopImmediatePropagation();
    if (!launcher) dlg.cancel();
  }
</script>

<svelte:window onkeydowncapture={onKey} />

{#if open && req && pack && wizard && flow}
  <!-- No closing by a click outside: selecting text past the edge would lose the answers. -->
  <div class="overlay" role="presentation">
    <div
      class="dialog"
      tabindex="-1"
      {@attach (el: HTMLElement) => el.focus()}
      role="dialog"
      aria-modal="true"
      aria-labelledby="prompt-wizard-title"
    >
      <header>
        <!-- From the network: an SVG only ever as an image. -->
        <img
          src="data:image/svg+xml;utf8,{encodeURIComponent(
            pack.buddy.poses.talk,
          )}"
          alt={pack.buddy.name}
          width="48"
          height="48"
        />
        <h2 id="prompt-wizard-title">{wizard.labels.title}</h2>
      </header>

      {#if flow.phase.name === "kind"}
        <WizardKind
          title={wizard.labels.kindStep}
          kinds={wizard.kinds}
          selectedId={flow.kindId}
          onpick={dlg.pickKind}
        />
      {:else if flow.phase.name === "question" && kind}
        {@const q = kind.questions[flow.phase.index]}
        <WizardQuestion
          question={q}
          answer={flow.answers[q.id]}
          index={flow.phase.index}
          total={kind.questions.length}
          labels={wizard.labels}
          onanswer={(value) => dlg.answer(q.id, value)}
          onunknown={() => dlg.unknownAndNext(q.id)}
          onnext={dlg.next}
        />
      {:else if flow.phase.name === "result" && dlg.built}
        <WizardResult
          {wizard}
          original={req.original}
          text={dlg.finalText}
          tooLong={dlg.tooLong}
          missing={dlg.missing}
          added={dlg.built.added}
          ruleIds={flow.ruleIds}
          askFirst={flow.askFirst}
          onedit={dlg.edit}
          ontogglerule={dlg.flipRule}
          ontoggleask={dlg.flipAskFirst}
        />
      {/if}

      {#if dlg.error}<p class="error" role="alert">{dlg.error}</p>{/if}
      <WizardFooter
        phase={flow.phase.name}
        canNext={flow.phase.name !== "kind" || flow.kindId !== null}
        labels={wizard.labels}
        oncancel={dlg.cancel}
        onprev={dlg.prev}
        onnext={dlg.next}
        onuse={dlg.use}
      />
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: grid;
    place-items: start center;
    padding-top: 7vh;
    background: var(--overlay);
    backdrop-filter: blur(3px);
  }
  .dialog {
    width: min(740px, 94vw);
    max-height: 86vh;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
    box-shadow: var(--shadow);
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  img {
    display: block;
    flex: none;
  }
  .dialog:focus {
    outline: none;
  }
  h2,
  p {
    margin: 0;
  }
  h2 {
    font-size: 18px;
  }
</style>
