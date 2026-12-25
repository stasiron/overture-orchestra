import { describe, expect, it } from "vitest";
import pack from "../../../learning-pack/pack.json";
import type { AppConfig } from "$lib/types";
import {
  CHAT_LABELS,
  chatLabels,
  hasModel,
  requestPlaces,
  sessionInView,
} from "./buddyChat";

const config = (enabled: boolean, summaryModel: string, model = "") =>
  ({
    localModel: { enabled, summaryModel },
    learning: { model },
  }) as AppConfig;

describe("buddyChat", () => {
  it("has a Polish text for every label of the chat", () => {
    const missing = Object.keys(CHAT_LABELS).filter(
      (key) => !(key in pack.labels),
    );
    expect(missing).toEqual([]);
  });

  it("takes the pack's labels over the English ones", () => {
    const labels = chatLabels({ ask: "Zapytaj" });
    expect([labels.ask, labels.send]).toEqual(["Zapytaj", "Send"]);
  });

  it("needs the local model on and a model chosen", () => {
    expect(hasModel(config(true, "qwen"))).toBe(true);
    expect(hasModel(config(true, " ", "gemma"))).toBe(true);
    expect(hasModel(config(true, ""))).toBe(false);
    expect(hasModel(config(false, "qwen", "gemma"))).toBe(false);
  });

  it("names a place for the model", () => {
    const places = [{ id: "git.commit", label: "Commit", about: "Zapis." }];
    expect(requestPlaces(places)).toEqual([
      { id: "git.commit", about: "Commit: Zapis." },
    ]);
  });

  it("offers only a terminal that is clearly meant", () => {
    expect(sessionInView(["a", "b"], "b")).toBe("b");
    expect(sessionInView(["a"], null)).toBe("a");
    expect(sessionInView(["a"], "gone")).toBe("a");
    expect(sessionInView(["a", "b"], null)).toBeNull();
    expect(sessionInView([], "a")).toBeNull();
  });
});
