"use client";

import { Fragment, useEffect, useRef } from "react";
import { useStore } from "@/lib/store";
import type { ChatMember, Message } from "@/lib/types";
import { Avatar } from "./Avatar";

const NONE: Message[] = [];
const time = (d: Date) => d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });

export function MessageList({ chatId, title, isGroup, members }: { chatId: string; title: string; isGroup: boolean; members: ChatMember[] }) {
  const messages = useStore((s) => s.messages[chatId] ?? NONE);
  const user = useStore((s) => s.user);
  const bottomRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    bottomRef.current?.scrollIntoView();
  }, [messages.length]);

  const author = (m: Message) => {
    const member = members.find((x) => x.user_id === m.sender_id);
    if (m.sender_id === user?.id) return user.display_name || user.username;
    return member?.nickname || member?.display_name || member?.username || m.sender_username || "Unknown";
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col overflow-y-auto pb-4">
      <div className="mt-auto px-4 pb-2 pt-8">
        <h3 className="text-3xl font-bold text-dc-text">{isGroup ? `Welcome to #${title}` : title}</h3>
        <p className="text-dc-muted">{isGroup ? "This is the start of the channel." : "This is the start of your conversation."}</p>
      </div>
      {messages.map((m, i) => {
        const at = new Date(m.created_at);
        const prev = messages[i - 1];
        const prevAt = prev && new Date(prev.created_at);
        const newDay = !prevAt || prevAt.toDateString() !== at.toDateString();
        const head = newDay || prev.sender_id !== m.sender_id || !!m.reply_to_id || at.getTime() - prevAt.getTime() > 7 * 60_000;
        const name = author(m);
        const mine = m.sender_id === user?.id;
        return (
          <Fragment key={m.id}>
            {newDay && (
              <div className="mx-4 mt-4 flex items-center gap-2 text-xs font-semibold text-dc-muted">
                <span className="h-px flex-1 bg-dc-active" />
                {at.toLocaleDateString([], { day: "numeric", month: "long", year: "numeric" })}
                <span className="h-px flex-1 bg-dc-active" />
              </div>
            )}
            <div className={`rise flex shrink-0 gap-2 px-4 ${head ? "mt-3" : "mt-0.5"} ${mine ? "justify-end" : "justify-start"}`}>
              {isGroup && !mine && <div className="w-8 shrink-0">{head && <Avatar name={name} src={members.find((x) => x.user_id === m.sender_id)?.avatar_url} />}</div>}
              <div className={`min-w-0 max-w-[80%] rounded-lg px-3 py-1.5 md:max-w-[65%] ${mine ? "bg-accent text-white" : "bg-dc-input text-dc-text"} ${head ? (mine ? "rounded-tr-none" : "rounded-tl-none") : ""}`}>
                {isGroup && !mine && head && <div className="text-sm font-semibold text-accent">{name}</div>}
                <p className="whitespace-pre-wrap break-words leading-6">
                  {m.content}
                  <time className={`float-right ml-3 mt-2 text-[10px] leading-4 ${mine ? "text-white/80" : "text-dc-muted"}`}>{time(at)}</time>
                </p>
              </div>
            </div>
          </Fragment>
        );
      })}
      <div ref={bottomRef} />
    </div>
  );
}
