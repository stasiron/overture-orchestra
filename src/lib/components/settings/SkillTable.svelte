<script lang="ts">
  import type { Provider } from "$lib/types";
  import type { SkillInfo } from "$lib/types-skills";

  let {
    skills,
    providers,
    onCopy,
    onUpdate,
    onRemove,
  }: {
    skills: SkillInfo[];
    providers: { id: Provider; label: string }[];
    onCopy: (skill: SkillInfo, missing: Provider[]) => void;
    onUpdate: (skill: SkillInfo) => void;
    onRemove: (skill: SkillInfo) => void;
  } = $props();

  const missingFor = (skill: SkillInfo): Provider[] =>
    providers.map((p) => p.id).filter((id) => !skill.providers.includes(id));
</script>

{#if skills.length === 0}
  <p class="muted">No skills found.</p>
{:else}
  <table class="skills">
    <thead>
      <tr>
        <th>Skill</th>
        <th>Source</th>
        <th>Providers</th>
        <th></th>
      </tr>
    </thead>
    <tbody>
      {#each skills as skill (skill.name)}
        {@const missing = missingFor(skill)}
        <tr title={skill.description || skill.name}>
          <td class="name">{skill.name}</td>
          <td class="muted">{skill.source ?? "local"}</td>
          <td>
            <div class="badges">
              {#each providers as p (p.id)}
                {@const have = skill.providers.includes(p.id)}
                <span
                  class="badge"
                  class:have
                  class:miss={!have}
                  title={have ? `Installed in ${p.label}` : `Not in ${p.label}`}
                >
                  {have ? "✓" : "–"}
                  {p.label}
                </span>
              {/each}
            </div>
          </td>
          <td class="act nowrap">
            {#if missing.length > 0}
              <button
                title={`Copy to ${missing.join(", ")}`}
                onclick={() => onCopy(skill, missing)}
              >
                Copy to all
              </button>
            {/if}
            {#if skill.managed}
              <button onclick={() => onUpdate(skill)}>Update</button>
              <button class="danger" onclick={() => onRemove(skill)}>
                Remove
              </button>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
{/if}

<style>
  .skills {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }
  th,
  td {
    text-align: left;
    padding: 5px 8px;
    border-bottom: 1px solid var(--border);
  }
  th {
    color: var(--text-muted);
    font-weight: 500;
    font-size: 12px;
  }
  .name {
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: 12px;
  }
  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }
  .badges {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .badge {
    font-size: 11px;
    padding: 1px 6px;
    border-radius: var(--radius);
    border: 1px solid var(--border);
    white-space: nowrap;
  }
  .badge.have {
    background: var(--bg-elevated);
    color: var(--meter-ok);
    border-color: var(--meter-ok);
  }
  .badge.miss {
    color: var(--text-muted);
    opacity: 0.6;
  }
  .nowrap {
    white-space: nowrap;
  }
  .act {
    text-align: right;
  }
  .act button {
    padding: 2px 8px;
    font-size: 12px;
    margin-left: 4px;
  }
</style>
