<script lang="ts">
  import { confirmWarning } from "$lib/api/dialog";
  import {
    TOPIC_LABELS,
    TOPIC_ORDER,
    toggleMutedTopic,
  } from "$lib/logic/learnView";
  import { learningStore } from "$lib/stores/learning.svelte";
  import type { LearningConfig, Topic } from "$lib/types-learning";

  let { cfg }: { cfg: LearningConfig } = $props();

  const FREQUENCIES: { id: LearningConfig["frequency"]; label: string }[] = [
    { id: "often", label: "Often" },
    { id: "normal", label: "Normal" },
    { id: "rare", label: "Rare" },
  ];
  const MOTIONS: { id: LearningConfig["motion"]; label: string }[] = [
    { id: "move", label: "Move" },
    { id: "still", label: "Still" },
  ];

  function toggleTopic(topic: Topic) {
    learningStore.saveConfig({
      mutedTopics: toggleMutedTopic(cfg.mutedTopics, topic),
    });
  }

  async function resetProgress() {
    const ok = await confirmWarning(
      "Reset all learning progress and conversation history?",
      "Start over",
    );
    if (ok) await learningStore.reset();
  }
</script>

<fieldset>
  <legend>Companion</legend>
  <label class="inline">
    <input
      type="checkbox"
      checked={cfg.enabled}
      onchange={(e) =>
        learningStore.saveConfig({ enabled: e.currentTarget.checked })}
    />
    Enable educational mode
  </label>
  <div class="field">
    <span>Frequency</span>
    <div class="segmented" role="group" aria-label="Frequency">
      {#each FREQUENCIES as f (f.id)}
        <button
          type="button"
          class:on={cfg.frequency === f.id}
          aria-pressed={cfg.frequency === f.id}
          onclick={() => learningStore.saveConfig({ frequency: f.id })}
        >
          {f.label}
        </button>
      {/each}
    </div>
  </div>
  <div class="field">
    <span>Robot moves</span>
    <div class="segmented" role="group" aria-label="Robot moves">
      {#each MOTIONS as m (m.id)}
        <button
          type="button"
          class:on={cfg.motion === m.id}
          aria-pressed={cfg.motion === m.id}
          onclick={() => learningStore.saveConfig({ motion: m.id })}
        >
          {m.label}
        </button>
      {/each}
    </div>
  </div>
</fieldset>

<fieldset>
  <legend>Topics</legend>
  <p class="hint">Unchecked topics are muted.</p>
  <div class="topics">
    {#each TOPIC_ORDER as topic (topic)}
      <label class="inline">
        <input
          type="checkbox"
          checked={!cfg.mutedTopics.includes(topic)}
          onchange={() => toggleTopic(topic)}
        />
        {TOPIC_LABELS[topic]}
      </label>
    {/each}
  </div>
</fieldset>

<div class="actions">
  <button class="danger" onclick={resetProgress}>Start over</button>
</div>

<style>
  fieldset {
    display: flex;
    flex-direction: column;
    gap: 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .field,
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
  .topics {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 18px;
  }
  label.inline {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  .hint {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
