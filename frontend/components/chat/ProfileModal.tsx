"use client";

import { useEffect, useState } from "react";
import { Avatar } from "./Avatar";

export type Profile = { id: string; name: string; username?: string | null };

export function ProfileModal({ profile, onClose, onMessage }: { profile: Profile; onClose: () => void; onMessage?: () => Promise<void> }) {
  const [copied, setCopied] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  async function copy() {
    try {
      await navigator.clipboard.writeText(profile.id);
      setCopied(true);
    } catch {
      setError("Couldn't copy. Select the ID and copy it yourself.");
    }
  }

  return (
    <div onClick={onClose} className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 px-4">
      <div role="dialog" aria-modal="true" aria-label={`${profile.name}'s profile`} onClick={(e) => e.stopPropagation()}
        className="rise w-full max-w-xs overflow-hidden rounded-lg bg-dc-panel shadow-2xl">
        <div className="h-16 bg-accent" />
        <div className="px-4 pb-4">
          <div className="-mt-9 w-fit rounded-full border-[6px] border-dc-panel"><Avatar name={profile.name} size={72} /></div>
          <h3 className="mt-1 break-words text-xl font-bold text-dc-text">{profile.name}</h3>
          {profile.username && <p className="text-sm text-dc-text">{profile.username}</p>}
          <div className="mt-3 rounded-lg bg-dc-side p-3">
            <p className="text-xs font-semibold text-dc-muted">User ID</p>
            <p className="select-all break-all text-sm text-dc-text">{profile.id}</p>
            <button onClick={copy} className="mt-2 w-full rounded bg-accent py-2 text-sm font-medium text-white hover:bg-accent-hover">
              {copied ? "Copied" : "Copy User ID"}
            </button>
          </div>
          {onMessage && (
            <button onClick={() => onMessage().catch((e) => setError(e instanceof Error ? e.message : "Couldn't open the DM"))}
              className="mt-2 w-full rounded bg-dc-input py-2 text-sm font-medium text-dc-text hover:bg-dc-active">
              Send message
            </button>
          )}
          {error && <p className="mt-2 text-sm text-red-400">{error}</p>}
        </div>
      </div>
    </div>
  );
}
