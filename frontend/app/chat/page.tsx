"use client";

import { FormEvent, useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { api } from "@/lib/api";
import { useStore } from "@/lib/store";
import { connectWs, disconnectWs } from "@/lib/ws";
import { Sidebar } from "@/components/chat/Sidebar";
import { ChatView } from "@/components/chat/ChatView";
import { DiscoverModal } from "@/components/chat/DiscoverModal";

export default function ChatPage() {
  const router = useRouter();
  const token = useStore((s) => s.token);
  const setChats = useStore((s) => s.setChats);
  const setActiveChat = useStore((s) => s.setActiveChat);

  const [modal, setModal] = useState<"group" | "dm" | null>(null);
  const [discover, setDiscover] = useState(false);
  const [groupName, setGroupName] = useState("");
  const [dmUserId, setDmUserId] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!token) {
      router.replace("/login");
      return;
    }
    connectWs(token);
    api
      .listChats(token)
      .then(setChats)
      .catch(console.error);

    return () => {
      disconnectWs();
    };
  }, [token, router, setChats]);

  async function createGroup(e: FormEvent) {
    e.preventDefault();
    if (!token || !groupName.trim()) return;
    setError(null);
    try {
      const chat = await api.createGroup(token, {
        name: groupName.trim(),
        member_ids: [],
      });
      const chats = await api.listChats(token);
      setChats(chats);
      setActiveChat(chat.id);
      setModal(null);
      setGroupName("");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed");
    }
  }

  async function createDm(e: FormEvent) {
    e.preventDefault();
    if (!token || !dmUserId.trim()) return;
    setError(null);
    try {
      const chat = await api.createDm(token, dmUserId.trim());
      const chats = await api.listChats(token);
      setChats(chats);
      setActiveChat(chat.id);
      setModal(null);
      setDmUserId("");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed");
    }
  }

  if (!token) {
    return (
      <div className="flex h-screen items-center justify-center text-gray-400">
        Redirecting…
      </div>
    );
  }

  return (
    <div className="flex h-screen bg-white text-dc-text [color-scheme:light]">
      <Sidebar
        onDiscover={() => setDiscover(true)}
        onNewGroup={() => {
          setError(null);
          setModal("group");
        }}
        onNewDm={() => {
          setError(null);
          setModal("dm");
        }}
      />
      <ChatView />
      {discover && <DiscoverModal onClose={() => setDiscover(false)} />}

      {modal && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 px-4">
          <div className="w-full max-w-sm rounded-2xl border border-dc-active bg-white p-6 text-dc-text rise">
            <h3 className="mb-4 text-lg font-semibold">
              {modal === "group" ? "Create group" : "Start DM"}
            </h3>
            {modal === "group" ? (
              <form onSubmit={createGroup} className="space-y-3">
                <input
                  className="w-full rounded-lg border border-dc-active bg-dc-input px-3 py-2 text-sm"
                  placeholder="Group name"
                  value={groupName}
                  onChange={(e) => setGroupName(e.target.value)}
                  required
                />
                {error && <p className="text-sm text-red-400">{error}</p>}
                <div className="flex justify-end gap-2">
                  <button
                    type="button"
                    onClick={() => setModal(null)}
                    className="rounded-lg px-3 py-2 text-sm text-gray-400 hover:bg-dc-hover"
                  >
                    Cancel
                  </button>
                  <button
                    type="submit"
                    className="rounded-lg bg-accent px-3 py-2 text-sm text-white hover:bg-accent-hover"
                  >
                    Create
                  </button>
                </div>
              </form>
            ) : (
              <form onSubmit={createDm} className="space-y-3">
                <input
                  className="w-full rounded-lg border border-dc-active bg-dc-input px-3 py-2 text-sm"
                  placeholder="User ID (UUID)"
                  value={dmUserId}
                  onChange={(e) => setDmUserId(e.target.value)}
                  required
                />
                <p className="text-xs text-gray-500">
                  Ask them for their User ID. They can copy it by clicking their name at the bottom left.
                </p>
                {error && <p className="text-sm text-red-400">{error}</p>}
                <div className="flex justify-end gap-2">
                  <button
                    type="button"
                    onClick={() => setModal(null)}
                    className="rounded-lg px-3 py-2 text-sm text-gray-400 hover:bg-dc-hover"
                  >
                    Cancel
                  </button>
                  <button
                    type="submit"
                    className="rounded-lg bg-accent px-3 py-2 text-sm text-white hover:bg-accent-hover"
                  >
                    Start
                  </button>
                </div>
              </form>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
