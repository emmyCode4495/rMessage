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
import { AddMembersModal } from "./AddMembersModal";
import type { ChatMember } from "@/lib/types";

const nameOf = (m?: ChatMember) => m?.nickname || m?.display_name || m?.username || "Unknown";

export function ChatView() {
  const { token, user, activeChatId, chats, setMessages, setActiveChat, typing, presence, setChats, membersVersion } = useStore();
  const [selected, setSelected] = useState<ChatMember | null>(null);
  const [members, setMembers] = useState<ChatMember[]>([]);
  const [adding, setAdding] = useState(false);
  const [showMembers, setShowMembers] = useState(true);
  const chat = chats.find((c) => c.id === activeChatId);

  useEffect(() => {
    setMembers([]);
    setSelected(null);
    setAdding(false);
    if (!token || !activeChatId) return;
    joinChat(activeChatId);
    api.getMessages(token, activeChatId, { limit: 50 })
      .then((msgs) => setMessages(activeChatId, msgs))
      .catch(console.error);
    return () => leaveChat(activeChatId);
  }, [token, activeChatId, setMessages]);

  useEffect(() => {
    if (!token || !activeChatId) return;
    let stale = false;
    api.listMembers(token, activeChatId)
      .then((m) => !stale && setMembers(m))
      .catch(() => !stale && setMembers([]));
    return () => { stale = true; };
  }, [token, activeChatId, membersVersion]);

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
  const peer = isGroup ? undefined : members.find((m) => m.user_id !== user?.id);
  const myRole = members.find((m) => m.user_id === user?.id)?.role;
  const canAdd = isGroup && (myRole === "owner" || myRole === "admin");
  const title = isGroup ? chat.name || "Group" : nameOf(peer);
  const online = !!peer && presence[peer.user_id]?.status === "online";
  const typers = (typing[activeChatId] || [])
    .filter((id) => id !== user?.id)
    .map((id) => nameOf(members.find((m) => m.user_id === id)));

  return (
    <main className="flex h-full min-w-0 flex-1 flex-col bg-dc-chat">
      <header className="flex h-20 shrink-0 items-center gap-3 border-b border-dc-active px-5">
        <button onClick={() => setActiveChat(null)} aria-label="Back" className="text-2xl md:hidden">‹</button>
        <Avatar name={title} size={44} src={peer?.avatar_url} />
        <div className="min-w-0">
          <h2 className="truncate font-semibold">{title}</h2>
          <p className={clsx("text-sm", online ? "text-green-600" : "text-dc-muted")}>{isGroup ? `${members.length} members` : online ? "Online" : "Offline"}</p>
        </div>
        <button onClick={() => setShowMembers((v) => !v)} aria-pressed={showMembers} className="ml-auto hidden rounded-full px-3 py-1.5 text-sm text-accent hover:bg-dc-hover lg:block">Details</button>
        {canAdd && <button onClick={() => setAdding(true)} className="ml-auto rounded-full px-3 py-1.5 text-sm text-accent hover:bg-dc-hover lg:ml-0">Add member</button>}
      </header>

      <div className="flex min-h-0 flex-1">
        <div className="flex min-w-0 flex-1 flex-col">
          <MessageList key={activeChatId} chatId={activeChatId} title={title} isGroup={isGroup} members={members} />
          {typers.length > 0 && (
            <div role="status" className="rise flex items-center gap-1 px-5 pb-2 text-xs text-dc-muted">
              {[0, 1, 2].map((i) => <span key={i} className="dot h-1.5 w-1.5 rounded-full bg-accent" style={{ animationDelay: `${i * 0.15}s` }} />)}
              <span className="ml-2">{typers.join(", ")} typing</span>
            </div>
          )}
          <div className="pb-4"><Composer key={"c" + activeChatId} chatId={activeChatId} placeholder="Type something…" /></div>
        </div>

        {showMembers && (
          <aside key={activeChatId} className="slide hidden w-72 shrink-0 overflow-y-auto border-l border-dc-active p-5 lg:block">
            <div className="flex flex-col items-center gap-2 text-center">
              <Avatar name={title} size={112} src={peer?.avatar_url} />
              <h3 className="text-xl font-semibold">{title}</h3>
              <p className="text-sm text-dc-muted">{isGroup ? chat.description : peer?.username}</p>
            </div>
            {isGroup && <h4 className="mb-2 mt-6 font-medium">Members</h4>}
            {isGroup && members.map((m) => (
              <button key={m.user_id} onClick={() => setSelected(m)} className="flex w-full items-center gap-3 rounded-lg p-2 text-left hover:bg-dc-hover">
                <Avatar name={nameOf(m)} src={m.avatar_url} status={m.user_id === user?.id ? "online" : presence[m.user_id]?.status} />
                <span className="min-w-0 flex-1 truncate">{nameOf(m)}</span>
                <span className="text-xs capitalize text-dc-muted">{m.role}</span>
              </button>
            ))}
          </aside>
        )}
      </div>
      {adding && canAdd && (
        <AddMembersModal key={activeChatId} chatId={activeChatId} memberIds={members.map((m) => m.user_id)} onClose={() => setAdding(false)} />
      )}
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
