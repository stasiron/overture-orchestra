import * as api from "$lib/api/gitWork";
import { commitDone, type HeadMark } from "$lib/logic/workFiles";
import type { WorkStatus } from "$lib/types-git-work";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** Working-tree status (`WorkStatus`) of the repository currently shown in the Git tab. */
class GitWorkStore {
  projectId = $state<string | null>(null);
  repo = $state("");
  status = $state<WorkStatus | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);
  private seq = 0;
  /** Commit messages being written, one per repository. */
  private drafts = $state<Record<string, string>>({});
  private sent = new Map<string, { before: HeadMark; message: string }>();

  draftOf(key: string): string {
    return this.drafts[key] ?? "";
  }

  setDraft(key: string, message: string) {
    this.drafts[key] = message;
  }

  /** The commit command was typed while HEAD was at `before`. */
  commitSent(key: string, before: HeadMark, message: string) {
    this.sent.set(key, { before, message });
  }

  /** Clears the message once its commit exists; after a failed commit it stays. */
  settle(key: string, now: HeadMark) {
    const sent = this.sent.get(key);
    if (!sent || !commitDone(sent.before, now, sent.message)) return;
    this.sent.delete(key);
    if (this.drafts[key] === sent.message) this.drafts[key] = "";
  }

  async load(projectId: string, repo: string) {
    const switched = this.projectId !== projectId || this.repo !== repo;
    this.projectId = projectId;
    this.repo = repo;
    if (switched) {
      this.status = null;
      this.error = null;
    }
    const token = ++this.seq;
    this.loading = true;
    try {
      const next = await api.gitWorkStatus({ projectId, repo });
      if (token !== this.seq) return;
      this.status = next;
      this.error = null;
    } catch (e) {
      if (token !== this.seq) return;
      this.status = null;
      this.error = message(e);
    } finally {
      if (token === this.seq) this.loading = false;
    }
  }

  clear() {
    this.seq++;
    this.projectId = null;
    this.repo = "";
    this.status = null;
    this.error = null;
    this.loading = false;
  }
}

export const gitWorkStore = new GitWorkStore();
