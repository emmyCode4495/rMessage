"use client";

import { useEffect, useState } from "react";
import { api } from "@/lib/api";
import { useStore } from "@/lib/store";
import { Avatar } from "./Avatar";
import type { DiscoverableGroup } from "@/lib/types";

export function DiscoverModal({ onClose }: { onClose: () => void }) {
  const { token, setChats, setActiveChat } = useStore();
  const [groups, setGroups] = useState<DiscoverableGroup[] | null>(null);
  const [query, setQuery] = useState("");
  const [joining, setJoining] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!token) return;
    api.discoverGroups(token)
      .then(setGroups)
      .catch((e: Error) => setError(e.message));
  }, [token]);

  async function join(id: string) {
    if (!token) return;
    setJoining(id);
    setError(null);
    try {
      await api.joinGroup(token, id);
      setChats(await api.listChats(token));
      setActiveChat(id);
      onClose();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to join");
      setJoining(null);
    }
  }

  const shown = groups?.filter((g) => (g.name || "").toLowerCase().includes(query.toLowerCase()));

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 px-4">
      <div role="dialog" aria-label="Discover groups" className="w-full max-w-sm rounded-2xl border border-dc-active bg-white p-6 text-dc-text rise">
        <h3 className="mb-4 text-lg font-semibold">Discover groups</h3>
        <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Search groups…" aria-label="Search groups" className="mb-3 w-full rounded-lg border border-dc-active bg-dc-input px-3 py-2 text-sm" />
        {error && <p className="mb-2 text-sm text-red-400">{error}</p>}
        <div className="max-h-72 overflow-y-auto">
          {!groups && !error && <p className="text-sm text-dc-muted">Loading…</p>}
          {shown?.length === 0 && <p className="text-sm text-dc-muted">No groups to join.</p>}
          {shown?.map((g) => (
            <div key={g.id} className="flex items-center gap-3 py-2">
              <Avatar name={g.name || "Group"} src={g.avatar_url} />
              <div className="min-w-0 flex-1">
                <p className="truncate font-medium">{g.name}</p>
                <p className="truncate text-xs text-dc-muted">
                  {g.member_count} {g.member_count === 1 ? "member" : "members"}
                  {g.description ? ` · ${g.description}` : ""}
                </p>
              </div>
              <button onClick={() => join(g.id)} disabled={joining !== null} className="rounded-lg bg-accent px-3 py-1.5 text-sm text-white hover:bg-accent-hover disabled:opacity-50">Join</button>
            </div>
          ))}
        </div>
        <div className="mt-4 flex justify-end">
          <button onClick={onClose} className="rounded-lg px-3 py-2 text-sm text-gray-400 hover:bg-dc-hover">Close</button>
        </div>
      </div>
    </div>
  );
}
