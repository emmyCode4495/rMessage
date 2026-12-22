"use client";

import { useStore } from "@/lib/store";
import clsx from "clsx";

function chatTitle(chat: { type: string; name: string | null }, userId?: string) {
  if (chat.type === "group") return chat.name || "Group";
  return "Direct message";
}

export function Sidebar({
  onNewGroup,
  onNewDm,
}: {
  onNewGroup: () => void;
  onNewDm: () => void;
}) {
  const chats = useStore((s) => s.chats);
  const activeChatId = useStore((s) => s.activeChatId);
  const setActiveChat = useStore((s) => s.setActiveChat);
  const user = useStore((s) => s.user);
  const logout = useStore((s) => s.logout);

  return (
    <aside className="flex h-full w-72 flex-col border-r border-surface-200 bg-surface-50">
      <div className="flex items-center justify-between border-b border-surface-200 px-4 py-3">
        <span className="text-sm font-semibold tracking-wide">rMessage</span>
        <div className="flex gap-1">
          <button
            onClick={onNewDm}
            title="New DM"
            className="rounded-md px-2 py-1 text-xs text-gray-300 hover:bg-surface-100"
          >
            DM
          </button>
          <button
            onClick={onNewGroup}
            title="New group"
            className="rounded-md px-2 py-1 text-xs text-gray-300 hover:bg-surface-100"
          >
            Group
          </button>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto">
        {chats.length === 0 && (
          <p className="px-4 py-6 text-center text-xs text-gray-500">
            No chats yet. Start a DM or create a group.
          </p>
        )}
        {chats.map((chat) => (
          <button
            key={chat.id}
            onClick={() => setActiveChat(chat.id)}
            className={clsx(
              "flex w-full items-center gap-3 px-4 py-3 text-left transition-colors",
              activeChatId === chat.id
                ? "bg-surface-100"
                : "hover:bg-surface-100/60"
            )}
          >
            <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-accent/30 text-xs font-medium">
              {(chat.name || "DM").slice(0, 2).toUpperCase()}
            </div>
            <div className="min-w-0 flex-1">
              <div className="truncate text-sm font-medium">
                {chatTitle(chat, user?.id)}
              </div>
              <div className="truncate text-xs text-gray-500">
                {chat.type === "group" ? "Group" : "Direct message"}
              </div>
            </div>
          </button>
        ))}
      </div>

      <div className="border-t border-surface-200 px-4 py-3">
        <div className="flex items-center justify-between">
          <div className="min-w-0">
            <div className="truncate text-sm font-medium">
              {user?.display_name || user?.username}
            </div>
            <div className="text-xs text-gray-500">@{user?.username}</div>
          </div>
          <button
            onClick={logout}
            className="rounded-md px-2 py-1 text-xs text-gray-400 hover:bg-surface-100 hover:text-gray-200"
          >
            Log out
          </button>
        </div>
      </div>
    </aside>
  );
}
