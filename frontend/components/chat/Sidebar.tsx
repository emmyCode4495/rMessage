"use client";

import { useEffect, useState } from "react";
import clsx from "clsx";
import { api } from "@/lib/api";
import { useStore } from "@/lib/store";
import { Avatar, } from "./Avatar";
import { SettingsModal } from "./SettingsModal";

type Info = { peerId?: string; name: string; avatar?: string | null; last?: string | null };

export function Sidebar({ onNewGroup, onNewDm, onDiscover }: { onNewGroup: () => void; onNewDm: () => void; onDiscover: () => void }) {
  const { token, chats, activeChatId, setActiveChat, user, logout, presence, messages } = useStore();
  const [info, setInfo] = useState<Record<string, Info>>({});
  const [query, setQuery] = useState("");
  const [settings, setSettings] = useState(false);

  useEffect(() => {
    if (!token) return;
    chats.forEach(async (c) => {
      try {
        const [members, msgs] = await Promise.all([api.listMembers(token, c.id), api.getMessages(token, c.id, { limit: 1 })]);
        const peer = c.type === "dm" ? members.find((m) => m.user_id !== user?.id) : undefined;
        setInfo((all) => ({ ...all, [c.id]: { peerId: peer?.user_id, name: peer?.display_name || peer?.username || c.name || "Group", avatar: peer ? peer.avatar_url : c.avatar_url, last: msgs.at(-1)?.content } }));
      } catch {}
    });
  }, [token, chats, user?.id]);

  const me = user?.display_name || user?.username || "?";
  const rail = "flex h-11 w-11 items-center justify-center rounded-xl text-xl text-white/80 transition hover:scale-110 hover:bg-white/15";

  return (
    <aside className={clsx("h-full w-full shrink-0 border-r border-dc-active md:flex md:w-[400px]", activeChatId ? "hidden" : "flex")}>
      <nav className="flex w-20 shrink-0 flex-col items-center gap-3 bg-dc-rail py-5">
        <span className="mb-6 text-2xl font-bold text-white">rM</span>
        <button onClick={() => setActiveChat(null)} aria-label="Chats" title="Chats" className={clsx(rail, "bg-white/15")}>💬</button>
        <button onClick={onNewGroup} aria-label="New group" title="New group" className={rail}>👥</button>
        <button onClick={onDiscover} aria-label="Discover groups" title="Discover groups" className={rail}>🔍</button>
        <button onClick={() => setSettings(true)} aria-label="Edit profile" title="Edit profile" className={clsx(rail, "mt-auto")}>
          <Avatar name={me} size={40} src={user?.avatar_url} />
        </button>
        <button onClick={logout} aria-label="Log out" title="Log out" className={rail}>⏻</button>
      </nav>

      <div className="flex min-w-0 flex-1 flex-col p-4">
        <header className="mb-3 flex items-center justify-between">
          <h1 className="text-2xl font-semibold">Chat</h1>
          <button onClick={onNewDm} aria-label="New direct message" className="h-8 w-8 rounded-lg border border-dc-active text-lg transition hover:rotate-90">+</button>
        </header>
        <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Search here…" aria-label="Search chats" className="mb-3 rounded-lg border border-dc-active px-3 py-2.5 text-sm" />
        <div className="flex-1 overflow-y-auto">
          {chats.length === 0 && <p className="text-sm text-dc-muted">No chats yet. Press + to start one.</p>}
          {chats.map((c, i) => {
            const x = info[c.id];
            const name = x?.name || c.name || "Direct message";
            if (!name.toLowerCase().includes(query.toLowerCase())) return null;
            return (
              <button key={c.id} onClick={() => setActiveChat(c.id)} style={{ animationDelay: `${i * 40}ms` }}
                className={clsx("slide flex w-full items-center gap-3 rounded-xl p-3 text-left transition-colors", c.id === activeChatId ? "bg-dc-input" : "hover:bg-dc-hover")}>
                <Avatar name={name} size={48} src={x?.avatar} status={x?.peerId ? presence[x.peerId]?.status : undefined} />
                <span className="min-w-0">
                  <span className="block truncate font-medium">{name}</span>
                  <span className="block truncate text-sm text-dc-muted">{messages[c.id]?.at(-1)?.content ?? x?.last ?? "No messages yet"}</span>
                </span>
              </button>
            );
          })}
        </div>
      </div>
      {settings && <SettingsModal onClose={() => setSettings(false)} />}
    </aside>
  );
}
