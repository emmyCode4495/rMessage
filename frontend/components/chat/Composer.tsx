"use client";

import { FormEvent, useRef, useState } from "react";
import { sendTyping, sendWsMessage } from "@/lib/ws";

export function Composer({ chatId, placeholder }: { chatId: string; placeholder: string }) {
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
    <form onSubmit={onSubmit} className="mx-4 flex items-end rounded-lg bg-dc-input">
      {["😊", "👍", "❤️"].map((x) => (
        <button key={x} type="button" aria-label={`Add ${x}`} onClick={() => onChange(text + x)} className="py-2.5 pl-2 transition-transform hover:scale-125">{x}</button>
      ))}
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
        placeholder={placeholder}
        aria-label={placeholder}
        className="max-h-48 min-h-[44px] flex-1 resize-none bg-transparent px-4 py-2.5 text-dc-text placeholder:text-dc-muted"
      />
      <button
        type="submit"
        disabled={!text.trim()}
        className="px-4 py-3 text-sm font-semibold text-accent hover:text-accent-hover disabled:opacity-0"
      >
        Send
      </button>
    </form>
  );
}
