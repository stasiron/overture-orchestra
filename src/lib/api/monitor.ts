import { invoke } from "@tauri-apps/api/core";
import type { UsageSample } from "$lib/types-monitor";

export const usageSample = () => invoke<UsageSample>("usage_sample");
