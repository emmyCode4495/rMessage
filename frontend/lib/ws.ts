"use client";

import type { ServerMessage } from "./types";
import { useStore } from "./store";
import { api } from "./api";

const WS_URL = process.env.NEXT_PUBLIC_WS_URL || "ws://localhost:8080/ws";

let socket: WebSocket | null = null;
let pingTimer: ReturnType<typeof setInterval> | null = null;
let reconnectTimer: ReturnType<typeof setTimeout> | null = null;
let intentionalClose = false;

function handleMessage(raw: string) {
  let msg: ServerMessage;
  try {
    msg = JSON.parse(raw);
  } catch {
    return;
  }

  const store = useStore.getState();

  switch (msg.type) {
    case "ready":
      console.debug("[ws] ready", msg.user_id);
      break;
    case "message":
      store.appendMessage({
        id: msg.id,
        chat_id: msg.chat_id,
        sender_id: msg.sender_id,
        content: msg.content,
        reply_to_id: msg.reply_to_id,
        created_at: msg.created_at,
        sender_username: msg.sender_username,
      });
      break;
    case "typing":
      store.setTyping(msg.chat_id, msg.user_id, msg.is_typing);
      break;
    case "presence":
      store.setPresence(msg.user_id, msg.status, msg.last_seen_at);
      break;
    case "receipt":
      // could update local read state
      break;
    case "member_update":
      store.bumpMembers();
      if (store.token) api.listChats(store.token).then(store.setChats).catch(console.error);
      break;
    case "error":
      console.warn("[ws] error", msg.code, msg.message);
      break;
    case "pong":
      break;
  }
}

export function connectWs(token: string) {
  if (socket && (socket.readyState === WebSocket.OPEN || socket.readyState === WebSocket.CONNECTING)) {
    return;
  }

  intentionalClose = false;
  const url = `${WS_URL}?token=${encodeURIComponent(token)}`;
  socket = new WebSocket(url);

  socket.onopen = () => {
    console.debug("[ws] connected");
    if (pingTimer) clearInterval(pingTimer);
    pingTimer = setInterval(() => {
      send({ type: "ping" });
    }, 25000);
  };

  socket.onmessage = (ev) => {
    if (typeof ev.data === "string") handleMessage(ev.data);
  };

  socket.onclose = () => {
    console.debug("[ws] closed");
    if (pingTimer) {
      clearInterval(pingTimer);
      pingTimer = null;
    }
    socket = null;
    if (!intentionalClose) {
      reconnectTimer = setTimeout(() => {
        const t = useStore.getState().token;
        if (t) connectWs(t);
      }, 2000);
    }
  };

  socket.onerror = () => {
    socket?.close();
  };
}

export function disconnectWs() {
  intentionalClose = true;
  if (reconnectTimer) clearTimeout(reconnectTimer);
  if (pingTimer) clearInterval(pingTimer);
  socket?.close();
  socket = null;
}

export function send(data: Record<string, unknown>) {
  if (socket?.readyState === WebSocket.OPEN) {
    socket.send(JSON.stringify(data));
  }
}

export function joinChat(chatId: string) {
  send({ type: "join", chat_id: chatId });
}

export function leaveChat(chatId: string) {
  send({ type: "leave", chat_id: chatId });
}

export function sendWsMessage(chatId: string, content: string, replyToId?: string) {
  send({
    type: "message",
    chat_id: chatId,
    content,
    reply_to_id: replyToId ?? null,
  });
}

export function sendTyping(chatId: string, isTyping: boolean) {
  send({ type: "typing", chat_id: chatId, is_typing: isTyping });
}

export function markRead(chatId: string, messageId: string) {
  send({ type: "read", chat_id: chatId, message_id: messageId });
}
