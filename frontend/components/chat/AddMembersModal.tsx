"use client";

import { useEffect, useState } from "react";
import { api } from "@/lib/api";
import { useStore } from "@/lib/store";
import { Avatar } from "./Avatar";
import type { User } from "@/lib/types";

export function AddMembersModal({ chatId, memberIds, onClose }: { chatId: string; memberIds: string[]; onClose: () => void }) {
  const { token, bumpMembers } = useStore();
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<User[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setResults([]);
    setError(null);
    if (!token || query.trim().length < 2) return;
    let stale = false;
    const timer = setTimeout(() => {
      api.searchUsers(token, query.trim())
        .then((users) => !stale && setResults(users))
        .catch((e: Error) => !stale && setError(e.message));
    }, 250);
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  }, [token, query]);

  async function add(userId: string) {
    if (!token) return;
    setError(null);
    try {
      await api.addMembers(token, chatId, [userId]);
      bumpMembers();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to add member");
    }
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 px-4">
      <div role="dialog" aria-label="Add members" className="w-full max-w-sm rounded-2xl border border-dc-active bg-white p-6 text-dc-text rise">
        <h3 className="mb-4 text-lg font-semibold">Add members</h3>
        <input autoFocus value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Search by name or username…" aria-label="Search users" className="mb-3 w-full rounded-lg border border-dc-active bg-dc-input px-3 py-2 text-sm" />
        {error && <p className="mb-2 text-sm text-red-400">{error}</p>}
        <div className="max-h-72 overflow-y-auto">
          {results.map((u) => {
            const added = memberIds.includes(u.id);
            return (
              <div key={u.id} className="flex items-center gap-3 py-2">
                <Avatar name={u.display_name || u.username} src={u.avatar_url} />
                <div className="min-w-0 flex-1">
                  <p className="truncate font-medium">{u.display_name || u.username}</p>
                  <p className="truncate text-xs text-dc-muted">@{u.username}</p>
                </div>
                <button onClick={() => add(u.id)} disabled={added} className="rounded-lg bg-accent px-3 py-1.5 text-sm text-white hover:bg-accent-hover disabled:opacity-50">{added ? "Added" : "Add"}</button>
              </div>
            );
          })}
        </div>
        <div className="mt-4 flex justify-end">
          <button onClick={onClose} className="rounded-lg px-3 py-2 text-sm text-gray-400 hover:bg-dc-hover">Done</button>
        </div>
      </div>
    </div>
  );
}
