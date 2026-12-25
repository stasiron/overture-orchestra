// The chat with the robot: the saved talk (`chat.json`), the question in flight and "Show me".
import { untrack } from "svelte";
import * as api from "$lib/api/buddy";
import { confirmWarning } from "$lib/api/dialog";
import { configStore } from "$lib/stores/config.svelte";
import { localAnswersStore } from "$lib/stores/localAnswers.svelte";
import type {
  BuddyAnswer,
  BuddyChat,
  BuddyChatEntry,
  BuddyRequest,
} from "$lib/types-buddy";

class BuddyChatStore {
  isOpen = $state(false);
  messages = $state.raw<BuddyChatEntry[]>([]);
  draft = $state("");
  /** The id of the question the model works on. */
  pending = $state<string | null>(null);
  error = $state<string | null>(null);
  /** The place "Show me" leads to. */
  shown = $state<string | null>(null);
  /** Set by a click: the input takes the keyboard once, never on its own. */
  wantsFocus = false;

  constructor() {
    // Outside the chat window: an answer is saved also when it is closed.
    $effect.root(() => {
      $effect(() => {
        const answer = localAnswersStore.answers[this.pending ?? ""];
        if (!answer || answer.state === "pending") return;
        untrack(() => void this.finish(answer));
      });
    });
  }

  open() {
    this.isOpen = true;
    this.shown = null;
    this.wantsFocus = true;
    void this.run(api.buddyChat);
  }

  close() {
    this.isOpen = false;
    this.wantsFocus = false;
  }

  toSettings() {
    this.close();
    configStore.openSettings("local");
  }

  show(place: string) {
    this.close();
    this.shown = place;
  }

  async send(req: Omit<BuddyRequest, "id">) {
    if (this.pending) return;
    const id = `buddy:${Date.now()}`;
    this.pending = id;
    this.error = null;
    this.draft = "";
    const question = req.question.trim();
    const saved = await this.run(() => api.buddyChatAdd("user", question));
    // Cleared in the meantime.
    if (this.pending !== id) return;
    if (!saved) {
      this.pending = null;
      this.draft = question;
      return;
    }
    await localAnswersStore.ask(id, () => api.buddyAsk({ ...req, id }));
  }

  async clear(message: string, title: string) {
    if (!(await confirmWarning(message, title))) return;
    // A late answer is dropped, so it cannot reach the empty chat.
    if (this.pending) localAnswersStore.remove(this.pending);
    this.pending = null;
    this.error = null;
    await this.run(api.buddyChatClear);
  }

  private async finish(answer: BuddyAnswer) {
    this.pending = null;
    localAnswersStore.remove(answer.id);
    if (answer.state === "error") {
      this.error = answer.error;
      return;
    }
    const { text, place } = answer;
    await this.run(() => api.buddyChatAdd("bot", text ?? "", place ?? null));
  }

  private async run(op: () => Promise<BuddyChat>): Promise<boolean> {
    try {
      this.messages = (await op()).messages;
      return true;
    } catch (e) {
      this.error = String(e);
      return false;
    }
  }
}

export const buddyChatStore = new BuddyChatStore();
