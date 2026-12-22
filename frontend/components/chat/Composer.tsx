"use client";

import { FormEvent, useRef, useState } from "react";
import { sendTyping, sendWsMessage } from "@/lib/ws";

export function Composer({ chatId }: { chatId: string }) {
  const [text, setText] = useState("");
  const typingTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const isTyping = useRef(false);

  function notifyTyping(active: boolean) {
    if (isTyping.current === active) return;
    isTyping.current = active;
    sendTyping(chatId, active);
  }

  function onChange(value: string) {
    setText(value);
    notifyTyping(true);
    if (typingTimer.current) clearTimeout(typingTimer.current);
    typingTimer.current = setTimeout(() => notifyTyping(false), 1500);
  }

  function onSubmit(e: FormEvent) {
    e.preventDefault();
    const content = text.trim();
    if (!content) return;
    sendWsMessage(chatId, content);
    setText("");
    notifyTyping(false);
  }

  return (
    <form
      onSubmit={onSubmit}
      className="flex items-end gap-2 border-t border-surface-200 px-4 py-3"
    >
      <textarea
        rows={1}
        value={text}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter" && !e.shiftKey) {
            e.preventDefault();
            onSubmit(e);
          }
        }}
        placeholder="Message…"
        className="max-h-32 min-h-[40px] flex-1 resize-none rounded-xl border border-surface-200 bg-surface px-3 py-2.5 text-sm focus:border-accent"
      />
      <button
        type="submit"
        disabled={!text.trim()}
        className="rounded-xl bg-accent px-4 py-2.5 text-sm font-medium text-white hover:bg-accent-hover disabled:opacity-40"
      >
        Send
      </button>
    </form>
  );
}
