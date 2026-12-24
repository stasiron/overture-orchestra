import * as api from "$lib/api/learning";
import { configStore } from "$lib/stores/config.svelte";
import type {
  LearningConfig,
  LearningStatus,
  Progress,
} from "$lib/types-learning";

function message(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** Educational mode: the downloaded pack and the progress. */
class LearningStore {
  status = $state<LearningStatus | null>(null);
  progress = $state<Progress | null>(null);
  error = $state<string | null>(null);

  pack = $derived(this.status?.pack ?? null);
  available = $derived(this.pack !== null);

  /** `projectId` null = a view without a project. */
  active(projectId: string | null): boolean {
    const config = configStore.config;
    if (!this.available || !config?.learning.enabled) return false;
    return config.projects.find((p) => p.id === projectId)?.learning !== false;
  }

  async init() {
    await this.refresh();
    await this.run(async () => {
      this.progress = await api.learningProgress();
    });
  }

  /** Reads the pack again, e.g. after a download. */
  async refresh() {
    await this.run(async () => {
      this.status = await api.learningStatus();
      this.error = this.status.error;
    });
  }

  async record(
    conceptId: string,
    event: string,
    projectId: string | null,
    text: string,
  ) {
    await this.run(async () => {
      this.progress = await api.learningRecord(
        conceptId,
        event,
        projectId,
        text,
      );
    });
  }

  async setKnown(conceptId: string, known: boolean) {
    await this.run(async () => {
      this.progress = await api.learningSetKnown(conceptId, known);
    });
  }

  async reset() {
    await this.run(async () => {
      this.progress = await api.learningReset();
    });
  }

  async saveConfig(patch: Partial<LearningConfig>) {
    const config = configStore.config;
    if (!config) return;
    await this.run(() =>
      configStore.save({
        ...config,
        learning: { ...config.learning, ...patch },
      }),
    );
  }

  private async run(op: () => Promise<void>) {
    // Drops an earlier failure; a broken pack stays reported.
    if (this.status) this.error = this.status.error;
    try {
      await op();
    } catch (e) {
      this.error = message(e);
    }
  }
}

export const learningStore = new LearningStore();
