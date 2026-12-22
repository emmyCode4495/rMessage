"use client";

import { useEffect, useState } from "react";
import { api } from "@/lib/api";
import { useStore } from "@/lib/store";
import { joinChat, leaveChat } from "@/lib/ws";
import { MessageList } from "./MessageList";
import { Composer } from "./Composer";
import type { ChatMember } from "@/lib/types";

export function ChatView() {
  const token = useStore((s) => s.token);
  const activeChatId = useStore((s) => s.activeChatId);
  const chats = useStore((s) => s.chats);
  const setMessages = useStore((s) => s.setMessages);
  const typing = useStore((s) => s.typing);
  const [members, setMembers] = useState<ChatMember[]>([]);
  const [showMembers, setShowMembers] = useState(false);

  const chat = chats.find((c) => c.id === activeChatId);

  useEffect(() => {
    if (!token || !activeChatId) return;

    joinChat(activeChatId);
    api
      .getMessages(token, activeChatId, { limit: 50 })
      .then((msgs) => setMessages(activeChatId, msgs.reverse()))
      .catch(console.error);

    api
      .listMembers(token, activeChatId)
      .then(setMembers)
      .catch(() => setMembers([]));

    return () => {
      leaveChat(activeChatId);
    };
  }, [token, activeChatId, setMessages]);

  if (!activeChatId || !chat) {
    return (
      <div className="flex flex-1 items-center justify-center text-sm text-gray-500">
        Select a chat to start messaging
      </div>
    );
  }

  const typingUsers = (typing[activeChatId] || []).filter(Boolean);

  return (
    <div className="flex h-full flex-1 flex-col">
      <header className="flex items-center justify-between border-b border-surface-200 px-4 py-3">
        <div>
          <h2 className="text-sm font-semibold">
            {chat.type === "group" ? chat.name || "Group" : "Direct message"}
          </h2>
          {chat.description && (
            <p className="text-xs text-gray-500">{chat.description}</p>
          )}
        </div>
        <button
          onClick={() => setShowMembers((v) => !v)}
          className="rounded-md px-2 py-1 text-xs text-gray-400 hover:bg-surface-100"
        >
          Members ({members.length})
        </button>
      </header>

      <div className="flex min-h-0 flex-1">
        <div className="flex min-w-0 flex-1 flex-col">
          <MessageList chatId={activeChatId} />
          {typingUsers.length > 0 && (
            <div className="px-4 pb-1 text-xs text-gray-500">
              Someone is typing…
            </div>
          )}
          <Composer chatId={activeChatId} />
        </div>

        {showMembers && (
          <aside className="w-56 border-l border-surface-200 bg-surface-50 p-3">
            <h3 className="mb-2 text-xs font-semibold uppercase tracking-wide text-gray-500">
              Members
            </h3>
            <ul className="space-y-2">
              {members.map((m) => (
                <li key={m.user_id} className="flex items-center gap-2 text-sm">
                  <div className="flex h-7 w-7 items-center justify-center rounded-full bg-surface-200 text-[10px]">
                    {(m.display_name || m.username || "?").slice(0, 2).toUpperCase()}
                  </div>
                  <div className="min-w-0 flex-1">
                    <div className="truncate">
                      {m.display_name || m.username}
                    </div>
                    <div className="text-[10px] uppercase text-gray-500">
                      {m.role}
                    </div>
                  </div>
                </li>
              ))}
            </ul>
          </aside>
        )}
      </div>
    </div>
  );
}
