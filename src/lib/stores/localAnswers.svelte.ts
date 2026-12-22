import * as api from "$lib/api/local";
import * as logic from "$lib/logic/localAnswers";

/** Answers of the local model by id (terminal summaries, chat). In memory only. */
class LocalAnswersStore {
  answers = $state.raw<logic.Answers>({});
  private started = false;
  private listening: Promise<unknown> = Promise.resolve();

  init() {
    if (this.started) return;
    this.started = true;
    this.listening = api.onLocalAnswer((a) => this.apply(a));
  }

  private apply(answer: Parameters<typeof logic.applyAnswer>[1]) {
    this.answers = logic.applyAnswer(this.answers, answer, Date.now());
  }

  /** Marks `id` pending and calls `send`; the text comes with the event. */
  async ask(id: string, send: () => Promise<unknown>) {
    this.answers = { ...this.answers, [id]: logic.pendingAnswer(id) };
    try {
      await this.listening;
      await send();
    } catch (e) {
      this.fail(id, String(e));
    }
  }

  /** Shows `error` under `id` without asking the model. */
  fail(id: string, error: string) {
    const failed = { ...logic.pendingAnswer(id), state: "error" as const };
    this.answers = { ...this.answers, [id]: failed };
    this.apply({ ...failed, error });
  }

  remove(id: string) {
    this.answers = logic.removeAnswer(this.answers, id);
  }

  prune(sessionIds: string[]) {
    this.answers = logic.pruneTerminalAnswers(this.answers, sessionIds);
  }
}

export const localAnswersStore = new LocalAnswersStore();
