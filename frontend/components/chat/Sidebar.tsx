"use client";

import { useEffect, useState } from "react";
import clsx from "clsx";
import { api } from "@/lib/api";
import { useStore } from "@/lib/store";
import { Avatar, initials } from "./Avatar";
import { ProfileModal } from "./ProfileModal";

function RailIcon({ label, active, onClick, children }: { label: string; active?: boolean; onClick: () => void; children: React.ReactNode }) {
  return (
    <div className="group relative flex w-full justify-center">
      <span className={clsx("absolute left-0 top-1/2 w-1 -translate-y-1/2 rounded-r bg-white transition-all", active ? "h-10" : "h-0 group-hover:h-5")} />
      <button onClick={onClick} title={label} aria-label={label}
        className={clsx("flex h-12 w-12 items-center justify-center font-medium transition-all hover:rounded-2xl hover:bg-accent hover:text-white",
          active ? "rounded-2xl bg-accent text-white" : "rounded-3xl bg-dc-chat text-dc-text")}>
        {children}
      </button>
    </div>
  );
}

export function Sidebar({ onNewGroup, onNewDm }: { onNewGroup: () => void; onNewDm: () => void }) {
  const { token, chats, activeChatId, setActiveChat, user, logout, presence } = useStore();
  const [peers, setPeers] = useState<Record<string, { id: string; name: string }>>({});
  const [showProfile, setShowProfile] = useState(false);
  const { setChats, setMessages } = useStore();
  const [refreshing, setRefreshing] = useState(false);
  const [refreshFailed, setRefreshFailed] = useState(false);
  const active = chats.find((c) => c.id === activeChatId);
  const server = active?.type === "group" ? active : null;

  useEffect(() => {
    if (!token) return;
    chats.filter((c) => c.type === "dm").forEach((c) =>
      api.listMembers(token, c.id).then((list) => {
        const other = list.find((m) => m.user_id !== user?.id);
        if (other) setPeers((p) => ({ ...p, [c.id]: { id: other.user_id, name: other.display_name || other.username || "Unknown" } }));
      }).catch(() => {})
    );
  }, [token, chats, user?.id]);

  async function refresh() {
    if (!token) return;
    setRefreshing(true);
    setRefreshFailed(false);
    try {
      setChats(await api.listChats(token));
      if (activeChatId) {
        const msgs = await api.getMessages(token, activeChatId, { limit: 50 });
        setMessages(activeChatId, msgs);
      }
    } catch {
      setRefreshFailed(true);
    } finally {
      setRefreshing(false);
    }
  }

  const me = user?.display_name || user?.username || "?";
  const row = (selected: boolean) => clsx("flex w-full items-center gap-3 rounded px-2 py-1.5 text-left font-medium",
    selected ? "bg-dc-active text-white" : "text-dc-muted hover:bg-dc-hover hover:text-dc-text");

  return (
    <aside className={clsx("h-full w-full shrink-0 md:flex md:w-[312px]", activeChatId ? "hidden" : "flex")}>
      <nav className="flex w-[72px] shrink-0 flex-col items-center gap-2 overflow-y-auto bg-dc-rail py-3">
        <RailIcon label="Direct messages" active={!server} onClick={() => setActiveChat(null)}>rM</RailIcon>
        <span className="h-0.5 w-8 shrink-0 rounded bg-dc-active" />
        {chats.filter((c) => c.type === "group").map((c) => (
          <RailIcon key={c.id} label={c.name || "Group"} active={c.id === activeChatId} onClick={() => setActiveChat(c.id)}>
            {initials(c.name || "Group")}
          </RailIcon>
        ))}
        <RailIcon label="Create a group" onClick={onNewGroup}><span className="text-2xl">+</span></RailIcon>
      </nav>

      <div className="flex min-w-0 flex-1 flex-col bg-dc-side">
        <header className="flex h-12 shrink-0 items-center border-b border-dc-rail px-4 font-semibold shadow-sm">
          <span className="truncate">{server ? server.name || "Group" : "rMessage"}</span>
          <button onClick={refresh} disabled={refreshing} title="Refresh chats" aria-label="Refresh chats"
            className="ml-auto shrink-0 rounded p-1.5 text-dc-muted hover:bg-dc-hover hover:text-white">
            <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"
              className={refreshing ? "animate-spin" : ""}>
              <path d="M21 12a9 9 0 1 1-2.64-6.36M21 3v6h-6" />
            </svg>
          </button>
        </header>
        <div className="flex-1 space-y-0.5 overflow-y-auto p-2">
          {refreshFailed && <p role="alert" className="px-2 text-sm text-red-400">Couldn&apos;t refresh. Check your connection and try again.</p>}
          <div className="flex items-center justify-between px-2 pt-2 text-xs font-semibold text-dc-muted">
            <span>{server ? "Text channels" : "Direct messages"}</span>
            {!server && <button onClick={onNewDm} aria-label="New direct message" className="text-lg leading-none hover:text-white">+</button>}
          </div>
          {server ? (
            <div className={row(true)}><span className="text-xl text-dc-muted">#</span>general</div>
          ) : (
            chats.filter((c) => c.type === "dm").map((c) => {
              const peer = peers[c.id];
              const name = peer?.name || "Direct message";
              return (
                <button key={c.id} onClick={() => setActiveChat(c.id)} className={row(c.id === activeChatId)}>
                  <Avatar name={name} status={peer && presence[peer.id]?.status} />
                  <span className="truncate">{name}</span>
                </button>
              );
            })
          )}
        </div>
        <footer className="flex items-center gap-2 bg-dc-panel px-2 py-2">
          <button onClick={() => setShowProfile(true)} title="View your profile and User ID"
            className="flex min-w-0 flex-1 items-center gap-2 rounded p-1 text-left hover:bg-dc-hover">
            <Avatar name={me} status="online" />
            <span className="min-w-0 leading-tight">
              <span className="block truncate text-sm font-semibold">{me}</span>
              <span className="block truncate text-xs text-dc-muted">{user?.username}</span>
            </span>
          </button>
          <button onClick={logout} className="rounded px-2 py-1 text-xs text-dc-muted hover:bg-dc-hover hover:text-white">Log out</button>
        </footer>
      </div>
      {showProfile && user && (
        <ProfileModal profile={{ id: user.id, name: me, username: user.username }} onClose={() => setShowProfile(false)} />
      )}
    </aside>
  );
}
