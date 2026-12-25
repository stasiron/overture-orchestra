// The chat with the robot, without the screen: its labels, what is sent and what may be offered.
import type { BuddyPlace } from "$lib/types-buddy";
import type { AppConfig } from "$lib/types";
import type { Place } from "$lib/types-learning";

/** For a pack without them; the Polish texts are in `learning-pack/pack.json`. */
export const CHAT_LABELS = {
  ask: "Ask",
  chatEmpty: "Ask me, for example what a commit is or where to make one.",
  chatPlaceholder: "What do you want to know?",
  chatNote: "A small model can be wrong. It clicks and runs nothing.",
  send: "Send",
  thinking: "Bit is thinking…",
  showMe: "Show me",
  includeTerminal: "Include terminal text",
  clearChat: "Clear chat",
  clearConfirm: "Delete the whole chat with Bit? This cannot be undone.",
  needModel: "I need a local model to chat. Turn it on and pick one.",
  openSettings: "Open Settings",
};

export const chatLabels = (
  labels: Record<string, string>,
): Record<string, string> => ({ ...CHAT_LABELS, ...labels });

/** The same choice as the backend's (`summary/buddy.rs`). */
export function hasModel(config: AppConfig): boolean {
  const { localModel, learning } = config;
  const model = learning.model.trim() || localModel.summaryModel.trim();
  return localModel.enabled && model !== "";
}

/** The places as the model reads them: with the name the person sees. */
export const requestPlaces = (places: Place[]): BuddyPlace[] =>
  places.map((p) => ({ id: p.id, about: `${p.label}: ${p.about}` }));

/** The terminal whose text may be offered: the one last typed in, or the only one on screen. */
export function sessionInView(
  visible: string[],
  last: string | null,
): string | null {
  if (last && visible.includes(last)) return last;
  return visible.length === 1 ? visible[0] : null;
}
