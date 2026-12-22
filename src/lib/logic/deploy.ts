import type { Deployment, DeployState } from "$lib/types";

/** CSS colour of a deployment state. */
export function stateColor(state: DeployState): string {
  switch (state) {
    case "success":
      return "var(--state-running)";
    case "failure":
      return "var(--danger)";
    case "pending":
      return "var(--state-waiting)";
    case "inactive":
      return "var(--state-blocked)";
    default:
      return "var(--text-muted)";
  }
}

export const shortSha = (sha: string | null) => (sha ? sha.slice(0, 7) : "—");

/** Text typed into a terminal must not contain Enter: one line, single spaces. */
export function oneLine(text: string): string {
  return text.replace(/\s+/g, " ").trim();
}

/** Local time as `YYYY-MM-DD HH:MM`. */
export function formatDateTime(ms: number): string {
  const d = new Date(ms);
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
}

/** Request for the orchestrator (for the model, so in Polish); the human reads it and presses Enter. */
export function rollbackPrompt(env: string, d: Deployment): string {
  const ref = d.gitRef ? ` (ref \`${d.gitRef}\`)` : "";
  return oneLine(
    `Przygotuj cofnięcie środowiska \`${env}\` do wdrożenia z ${formatDateTime(d.createdMs)}: commit \`${shortSha(d.sha)}\`${ref}.
     Zrób to według zasad wdrożeń tego projektu. Najpierw opisz mi, co dokładnie zrobisz, i poczekaj na moją zgodę.`,
  );
}
