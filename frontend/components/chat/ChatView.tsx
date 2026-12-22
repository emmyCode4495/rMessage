"use client";

import { useEffect, useState } from "react";
import clsx from "clsx";
import { api } from "@/lib/api";
import { useStore } from "@/lib/store";
import { joinChat, leaveChat } from "@/lib/ws";
import { MessageList } from "./MessageList";
import { Composer } from "./Composer";
import { Avatar } from "./Avatar";
import { ProfileModal } from "./ProfileModal";
import type { ChatMember } from "@/lib/types";

const nameOf = (m?: ChatMember) => m?.nickname || m?.display_name || m?.username || "Unknown";

export function ChatView() {
  const { token, user, activeChatId, chats, setMessages, setActiveChat, typing, presence, setChats } = useStore();
  const [selected, setSelected] = useState<ChatMember | null>(null);
  const [members, setMembers] = useState<ChatMember[]>([]);
  const [showMembers, setShowMembers] = useState(true);
  const chat = chats.find((c) => c.id === activeChatId);

  useEffect(() => {
    setMembers([]);
    setSelected(null);
    if (!token || !activeChatId) return;
    joinChat(activeChatId);
    api.getMessages(token, activeChatId, { limit: 50 })
      .then((msgs) => setMessages(activeChatId, msgs))
      .catch(console.error);
    api.listMembers(token, activeChatId).then(setMembers).catch(() => setMembers([]));
    return () => leaveChat(activeChatId);
  }, [token, activeChatId, setMessages]);

  if (!activeChatId || !chat) {
    return (
      <main className="hidden flex-1 items-center justify-center bg-dc-chat text-dc-muted md:flex">
        Pick a conversation or a group to start messaging.
      </main>
    );
  }

  async function message(userId: string) {
    if (!token) return;
    const dm = await api.createDm(token, userId);
    setChats(await api.listChats(token));
    setSelected(null);
    setActiveChat(dm.id);
  }

  const isGroup = chat.type === "group";
  const title = isGroup ? "general" : nameOf(members.find((m) => m.user_id !== user?.id));
  const typers = (typing[activeChatId] || [])
    .filter((id) => id !== user?.id)
    .map((id) => nameOf(members.find((m) => m.user_id === id)));

  return (
    <main className="flex h-full min-w-0 flex-1 flex-col bg-dc-chat">
      <header className="flex h-12 shrink-0 items-center gap-2 border-b border-dc-rail px-4 shadow-sm">
        <button onClick={() => setActiveChat(null)} aria-label="Back" className="text-xl md:hidden">‹</button>
        <span className="text-xl text-dc-muted">{isGroup ? "#" : "@"}</span>
        <h2 className="truncate font-semibold">{title}</h2>
        {chat.description && <p className="hidden truncate border-l border-dc-active pl-3 text-sm text-dc-muted sm:block">{chat.description}</p>}
        {isGroup && (
          <button onClick={() => setShowMembers((v) => !v)} aria-pressed={showMembers}
            className="ml-auto hidden rounded px-2 py-1 text-sm text-dc-muted hover:text-white lg:block">
            Members
          </button>
        )}
      </header>

      <div className="flex min-h-0 flex-1">
        <div className="flex min-w-0 flex-1 flex-col">
          <MessageList key={activeChatId} chatId={activeChatId} title={title} isGroup={isGroup} members={members} />
          <Composer key={"c" + activeChatId} chatId={activeChatId} placeholder={`Message ${isGroup ? "#" : "@"}${title}`} />
          <div className="h-6 truncate px-4 text-xs font-medium">
            {typers.length > 0 && `${typers.join(", ")} ${typers.length > 1 ? "are" : "is"} typing…`}
          </div>
        </div>

        {isGroup && (
          <aside className={clsx("hidden w-60 shrink-0 overflow-y-auto bg-dc-side px-2 pb-4", showMembers && "lg:block")}>
            {(["owner", "admin", "member"] as const).map((role) => {
              const list = members.filter((m) => m.role === role);
              if (!list.length) return null;
              return (
                <section key={role}>
                  <h3 className="px-2 pb-1 pt-6 text-xs font-semibold capitalize text-dc-muted">{role}s ({list.length})</h3>
                  {list.map((m) => (
                    <button key={m.user_id} onClick={() => setSelected(m)} className="flex w-full text-left items-center gap-3 rounded px-2 py-1.5 font-medium text-dc-muted hover:bg-dc-hover hover:text-dc-text">
                      <Avatar name={nameOf(m)} status={m.user_id === user?.id ? "online" : presence[m.user_id]?.status} />
                      <span className="truncate">{nameOf(m)}</span>
                    </button>
                  ))}
                </section>
              );
            })}
          </aside>
        )}
      </div>
      {selected && (
        <ProfileModal
          profile={{ id: selected.user_id, name: nameOf(selected), username: selected.username }}
          onClose={() => setSelected(null)}
          onMessage={selected.user_id === user?.id ? undefined : () => message(selected.user_id)}
        />
      )}
    </main>
  );
}
