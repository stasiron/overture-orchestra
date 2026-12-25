import { untrack } from "svelte";
import type { GitAction } from "$lib/logic/gitCommands";
import {
  addBubble,
  afterKnown,
  inView,
  visitOrder,
  withoutStale,
  type View,
} from "$lib/logic/learnBubbles";
import * as engine from "$lib/logic/learnEngine";
import { watchApp } from "$lib/stores/buddy-watch.svelte";
import { configStore } from "$lib/stores/config.svelte";
import { learningStore } from "$lib/stores/learning.svelte";
import type { LearnEvent } from "$lib/types-learning";

/** The robot's bubbles. It speaks while `start()` runs. */
class BuddyStore {
  bubbles = $state<engine.Bubble[]>([]);
  /** Bubbles in the order the robot visits them. */
  visits = $derived(visitOrder(this.bubbles));
  /** For the view: new bubbles wait while the human types. */
  lastKeyMs = $state(0);
  lastActiveMs = 0;
  private lastOrdinaryMs = 0;
  private quietUntilMs = 0;
  private nextId = 0;

  constructor() {
    // Outside start(): a mode switched off also takes the view away.
    $effect.root(() => {
      $effect(() => {
        void [learningStore.pack, configStore.config];
        untrack(() => this.prune());
      });
    });
  }

  start(): () => void {
    return watchApp(this, {
      emit: (event) => this.emit(event),
      view: (view: View) => {
        this.bubbles = inView(this.bubbles, view);
      },
      sessions: (list) => {
        this.bubbles = withoutStale(this.bubbles, list);
      },
    });
  }

  emit(event: LearnEvent) {
    const config = configStore.config?.learning;
    if (!config) return;
    const nowMs = Date.now();
    const human = {
      visible: document.visibilityState === "visible",
      focused: document.hasFocus(),
      lastActiveMs: this.lastActiveMs,
    };
    const bubble = engine.decide(event, {
      pack: learningStore.active(event.projectId) ? learningStore.pack : null,
      config,
      progress: learningStore.progress?.concepts ?? {},
      present: engine.isPresent(human, nowMs),
      nowMs,
      lastOrdinaryMs: this.lastOrdinaryMs,
      quietUntilMs: this.quietUntilMs,
    });
    if (!bubble) return;
    const added = { ...bubble, id: String(++this.nextId) };
    const next = addBubble(this.bubbles, added);
    if (next === this.bubbles) return;
    if (!bubble.important) this.lastOrdinaryMs = nowMs;
    this.bubbles = next;
  }

  /** A Git command was started in the Git terminal. */
  gitRan(action: GitAction, projectId: string) {
    this.emit({ name: `git.${action}`, projectId, anchor: "tab.git" });
  }

  /** The only moment a concept counts as seen. */
  async open(id: string) {
    const bubble = this.bubbles.find((b) => b.id === id);
    if (!bubble || bubble.open) return;
    const entry = learningStore.progress?.concepts[bubble.concept.id];
    const level = engine.levelOf(entry, bubble.important) ?? "short";
    this.bubbles = this.bubbles.map((b) =>
      b.id === id ? { ...b, level, open: true } : b,
    );
    const { concept, event, projectId, text } = bubble;
    await learningStore.record(concept.id, event, projectId, text);
  }

  close(id: string) {
    this.bubbles = this.bubbles.filter((b) => b.id !== id);
  }

  async known(id: string) {
    const bubble = this.bubbles.find((b) => b.id === id);
    if (!bubble) return;
    this.bubbles = afterKnown(this.bubbles, id);
    await learningStore.setKnown(bubble.concept.id, true);
  }

  /** No ordinary reactions for `ms`; warnings and "waiting for you" still come. */
  quietFor(ms: number) {
    this.quietUntilMs = Date.now() + ms;
    this.bubbles = this.bubbles.filter((b) => b.important);
  }

  private prune() {
    const muted = configStore.config?.learning.mutedTopics ?? [];
    this.bubbles = this.bubbles.filter(
      (b) =>
        learningStore.active(b.projectId) && !muted.includes(b.concept.topic),
    );
  }
}

export const buddyStore = new BuddyStore();
