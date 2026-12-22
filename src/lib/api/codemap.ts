import { invoke } from "@tauri-apps/api/core";
import type { MapStatus, MapViewer } from "$lib/types-codemap";

export const codemapStatus = (projectId: string) =>
  invoke<MapStatus>("codemap_status", { projectId });

export const codemapPrepare = (projectId: string) =>
  invoke<MapViewer>("codemap_prepare", { projectId });
