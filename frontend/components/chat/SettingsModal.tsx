"use client";

import { FormEvent, useState } from "react";
import { api } from "@/lib/api";
import { useStore } from "@/lib/store";
import { Avatar } from "./Avatar";

export function SettingsModal({ onClose }: { onClose: () => void }) {
  const { token, user } = useStore();
  const [name, setName] = useState(user?.display_name ?? "");
  const [avatar, setAvatar] = useState(user?.avatar_url ?? null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  async function run(task: () => Promise<void>) {
    setBusy(true);
    setError("");
    try { await task(); }
    catch (e) { setError(e instanceof Error ? e.message : "Couldn't save. Try again."); }
    finally { setBusy(false); }
  }

  const pick = (file?: File) => file && run(async () => {
    if (!/^image\/(png|jpeg|webp|gif)$/.test(file.type)) throw new Error("Choose a PNG, JPG, WebP or GIF image.");
    setAvatar((await api.upload(token!, file)).url);
  });

  const save = (e: FormEvent) => {
    e.preventDefault();
    run(async () => {
      const updated = await api.updateMe(token!, { display_name: name.trim() || undefined, avatar_url: avatar ?? undefined });
      useStore.setState({ user: updated });
      onClose();
    });
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 px-4">
      <form onSubmit={save} className="rise w-full max-w-sm space-y-4 rounded-2xl bg-white p-6 text-dc-text">
        <h2 className="text-lg font-semibold">Edit profile</h2>
        <label className="flex cursor-pointer flex-col items-center gap-2 text-sm text-accent">
          <Avatar name={name || user?.username || "?"} size={96} src={avatar} />
          Change photo
          <input type="file" accept="image/png,image/jpeg,image/webp,image/gif" className="sr-only" onChange={(e) => pick(e.target.files?.[0])} />
        </label>
        <label className="block text-sm">Display name
          <input value={name} onChange={(e) => setName(e.target.value)} maxLength={64} className="mt-1 w-full rounded-lg border border-dc-active px-3 py-2" />
        </label>
        <p className="select-all break-all text-xs text-dc-muted">Your user ID: {user?.id}</p>
        {error && <p role="alert" className="text-sm text-red-600">{error}</p>}
        <div className="flex justify-end gap-2">
          <button type="button" onClick={onClose} className="rounded-lg px-4 py-2 text-sm hover:bg-dc-hover">Cancel</button>
          <button disabled={busy} className="rounded-lg bg-accent px-4 py-2 text-sm text-white disabled:opacity-50">{busy ? "Saving…" : "Save changes"}</button>
        </div>
      </form>
    </div>
  );
}
