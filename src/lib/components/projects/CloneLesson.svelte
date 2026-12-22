<script lang="ts">
  import { lessonRows } from "$lib/components/git/git-command.svelte";
  import type { GitLesson } from "$lib/logic/gitLessons";

  let { command, lesson }: { command: string; lesson: GitLesson } = $props();
</script>

<pre class="cmd"><code>{command}</code></pre>
<dl class="lesson">
  {#each lessonRows(lesson) as [label, text] (label)}
    <dt>{label}</dt>
    <dd>{text}</dd>
  {/each}
</dl>

<style>
  .cmd,
  .lesson,
  dd {
    margin: 0;
  }
  .cmd {
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--term-bg);
    font: 12px monospace;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .lesson {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 12px;
  }
  dt {
    margin-top: 4px;
    color: var(--text-muted);
  }
</style>
