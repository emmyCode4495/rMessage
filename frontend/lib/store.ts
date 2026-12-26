"use client";

import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { Chat, Message, User } from "./types";

type PresenceMap = Record<string, { status: string; last_seen_at?: string | null }>;

type AppState = {
  token: string | null;
  refreshToken: string | null;
  user: User | null;
  chats: Chat[];
  activeChatId: string | null;
  messages: Record<string, Message[]>;
  presence: PresenceMap;
  typing: Record<string, string[]>; // chatId -> userIds
  membersVersion: number; // bumped when any membership changes
  bumpMembers: () => void;
  setAuth: (token: string, refresh: string, user: User) => void;
  logout: () => void;
  setChats: (chats: Chat[]) => void;
  setActiveChat: (id: string | null) => void;
  setMessages: (chatId: string, msgs: Message[]) => void;
  prependMessages: (chatId: string, msgs: Message[]) => void;
  appendMessage: (msg: Message) => void;
  setPresence: (userId: string, status: string, lastSeen?: string | null) => void;
  setTyping: (chatId: string, userId: string, isTyping: boolean) => void;
};

export const useStore = create<AppState>()(
  persist(
    (set, get) => ({
      token: null,
      refreshToken: null,
      user: null,
      chats: [],
      activeChatId: null,
      messages: {},
      presence: {},
      typing: {},
      membersVersion: 0,
      bumpMembers: () => set((s) => ({ membersVersion: s.membersVersion + 1 })),

      setAuth: (token, refreshToken, user) =>
        set({ token, refreshToken, user }),

      logout: () =>
        set({
          token: null,
          refreshToken: null,
          user: null,
          chats: [],
          activeChatId: null,
          messages: {},
        }),

      setChats: (chats) => set({ chats }),

      setActiveChat: (id) => set({ activeChatId: id }),

      setMessages: (chatId, msgs) =>
        set((s) => ({ messages: { ...s.messages, [chatId]: msgs } })),

      prependMessages: (chatId, msgs) =>
        set((s) => {
          const existing = s.messages[chatId] || [];
          const ids = new Set(existing.map((m) => m.id));
          const merged = [...msgs.filter((m) => !ids.has(m.id)), ...existing];
          return { messages: { ...s.messages, [chatId]: merged } };
        }),

      appendMessage: (msg) =>
        set((s) => {
          const list = s.messages[msg.chat_id] || [];
          if (list.some((m) => m.id === msg.id)) return s;
          return {
            messages: {
              ...s.messages,
              [msg.chat_id]: [...list, msg],
            },
          };
        }),

      setPresence: (userId, status, lastSeen) =>
        set((s) => ({
          presence: {
            ...s.presence,
            [userId]: { status, last_seen_at: lastSeen },
          },
        })),

      setTyping: (chatId, userId, isTyping) =>
        set((s) => {
          const current = new Set(s.typing[chatId] || []);
          if (isTyping) current.add(userId);
          else current.delete(userId);
          return {
            typing: { ...s.typing, [chatId]: Array.from(current) },
          };
        }),
    }),
    {
      name: "rmessage-auth",
      partialize: (s) => ({
        token: s.token,
        refreshToken: s.refreshToken,
        user: s.user,
      }),
    }
  )
);
