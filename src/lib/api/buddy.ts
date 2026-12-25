import { invoke } from "@tauri-apps/api/core";
import type {
  BuddyAnswer,
  BuddyChat,
  BuddyChatEntry,
  BuddyRequest,
} from "$lib/types-buddy";

/** Resolves with `pending`; the `BuddyAnswer` comes with `onLocalAnswer` of `api/local` (id `req.id`). */
export const buddyAsk = (req: BuddyRequest) =>
  invoke<BuddyAnswer>("buddy_ask", { req });

export const buddyChat = () => invoke<BuddyChat>("buddy_chat");

export const buddyChatAdd = (
  role: BuddyChatEntry["role"],
  text: string,
  place: string | null = null,
) => invoke<BuddyChat>("buddy_chat_add", { role, text, place });

export const buddyChatClear = () => invoke<BuddyChat>("buddy_chat_clear");
