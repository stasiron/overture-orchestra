import { chatSend } from "$lib/api/local";
import * as logic from "$lib/logic/chat";
import { configStore } from "$lib/stores/config.svelte";
import { gitStore } from "$lib/stores/git.svelte";
import { localAnswersStore } from "$lib/stores/localAnswers.svelte";
import { summariesStore } from "$lib/stores/summaries.svelte";

/** The repository picked in the Git tab, when it is one of this project. */
const pickedRepo = (projectId: string) =>
  gitStore.projectId === projectId && gitStore.repos.includes(gitStore.repo)
    ? gitStore.repo
    : undefined;

/** The chat window: one conversation for each project, in memory only. */
class ChatStore {
  isOpen = $state(false);
  /** Grows when the input should take the keyboard. */
  focusSeq = $state(0);
  private chats = $state<Record<string, logic.Conversation>>({});
  private seq = 0;

  /** The conversation of a project, or an empty one about the project itself. */
  of(projectId: string): logic.Conversation {
    const repo = pickedRepo(projectId) ?? "";
    return (
      this.chats[projectId] ??
      logic.openWith(undefined, logic.projectSubject(repo))
    );
  }

  private keep(projectId: string) {
    this.chats[projectId] ??= this.of(projectId);
    return this.chats[projectId];
  }

  /** Shows the chat about `subject`; its project becomes the selected one. */
  open(projectId: string, subject: logic.Subject) {
    const old = this.chats[projectId];
    if (old && old.key !== subject.key) this.forget(old);
    this.chats[projectId] = logic.openWith(old, subject);
    configStore.select(projectId);
    this.isOpen = true;
    this.focusSeq += 1;
  }

  /** "Ask", and the way back from a commit or terminal. */
  openProject(projectId: string) {
    const repo = pickedRepo(projectId) ?? "";
    this.open(projectId, logic.projectSubject(repo));
  }

  close() {
    this.isOpen = false;
  }

  setDraft(projectId: string, draft: string) {
    this.keep(projectId).draft = draft;
  }

  /** "New chat": the same topic, nothing said yet. */
  clear(projectId: string) {
    const c = this.keep(projectId);
    this.forget(c);
    c.turns = [];
    c.draft = "";
    this.focusSeq += 1;
  }

  /** Sends a question; false when it cannot be sent now. */
  send(projectId: string, question: string): boolean {
    const c = this.keep(projectId);
    const answers = localAnswersStore.answers;
    if (!summariesStore.enabled || logic.isWaiting(c.turns, answers))
      return false;
    if (logic.questionError(question) !== null) return false;
    if (c.topic.kind === "project") c.repo = pickedRepo(projectId) ?? c.repo;
    const id = `chat:${Date.now()}:${++this.seq}`;
    const req = logic.chatRequest(c, projectId, id, question, answers);
    c.turns.push({ id, question: question.trim() });
    void localAnswersStore.ask(id, () => chatSend(req));
    return true;
  }

  /** "Try again" for the last question, which failed. */
  retry(projectId: string) {
    const c = this.keep(projectId);
    const last = c.turns.at(-1);
    if (!last || !summariesStore.enabled) return;
    localAnswersStore.remove(last.id);
    c.turns.pop();
    this.send(projectId, last.question);
    this.focusSeq += 1;
  }

  /** Without its answers a late one is dropped, so it cannot reach another chat. */
  private forget(c: logic.Conversation) {
    for (const t of c.turns) localAnswersStore.remove(t.id);
  }
}

export const chatStore = new ChatStore();
