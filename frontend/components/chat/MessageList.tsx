"use client";

import { useEffect, useRef } from "react";
import { useStore } from "@/lib/store";

export function MessageList({ chatId }: { chatId: string }) {
  const messages = useStore((s) => s.messages[chatId] || []);
  const user = useStore((s) => s.user);
  const bottomRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages.length]);

  if (messages.length === 0) {
    return (
      <div className="flex flex-1 items-center justify-center text-sm text-gray-500">
        No messages yet. Say hello!
      </div>
    );
  }

  return (
    <div className="flex flex-1 flex-col gap-1 overflow-y-auto px-4 py-3">
      {messages.map((m) => {
        const mine = m.sender_id === user?.id;
        return (
          <div
            key={m.id}
            className={`flex ${mine ? "justify-end" : "justify-start"}`}
          >
            <div
              className={`max-w-[70%] rounded-2xl px-3.5 py-2 text-sm ${
                mine
                  ? "bg-accent text-white"
                  : "bg-surface-100 text-gray-100"
              }`}
            >
              {!mine && m.sender_username && (
                <div className="mb-0.5 text-[11px] font-medium text-accent">
                  {m.sender_username}
                </div>
              )}
              <div className="whitespace-pre-wrap break-words">
                {m.content}
              </div>
              <div
                className={`mt-1 text-[10px] ${
                  mine ? "text-white/60" : "text-gray-500"
                }`}
              >
                {new Date(m.created_at).toLocaleTimeString([], {
                  hour: "2-digit",
                  minute: "2-digit",
                })}
              </div>
            </div>
          </div>
        );
      })}
      <div ref={bottomRef} />
    </div>
  );
}
