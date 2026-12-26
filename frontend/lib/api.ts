import type {
  AuthResponse,
  Chat,
  ChatMember,
  ChatWithMembers,
  DiscoverableGroup,
  Message,
  User,
} from "./types";

const API_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:8080";

function authHeaders(token: string): HeadersInit {
  return {
    Authorization: `Bearer ${token}`,
    "Content-Type": "application/json",
  };
}

async function handle<T>(res: Response): Promise<T> {
  if (!res.ok) {
    const body = await res.json().catch(() => ({}));
    const msg =
      body?.error?.message || body?.message || res.statusText || "Request failed";
    throw new Error(msg);
  }
  return res.json();
}

export const api = {
  register: (body: {
    username: string;
    email: string;
    password: string;
    display_name?: string;
  }) =>
    fetch(`${API_URL}/api/auth/register`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    }).then((r) => handle<AuthResponse>(r)),

  login: (login: string, password: string) =>
    fetch(`${API_URL}/api/auth/login`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ login, password }),
    }).then((r) => handle<AuthResponse>(r)),

  me: (token: string) =>
    fetch(`${API_URL}/api/auth/me`, {
      headers: authHeaders(token),
    }).then((r) => handle<User>(r)),

  updateMe: (token: string, body: { display_name?: string; avatar_url?: string }) =>
    fetch(`${API_URL}/api/auth/me`, { method: "PUT", headers: authHeaders(token), body: JSON.stringify(body) }).then((r) => handle<User>(r)),

  upload: (token: string, file: File) => {
    const form = new FormData();
    form.append("file", file);
    return fetch(`${API_URL}/api/files/upload`, { method: "POST", headers: { Authorization: `Bearer ${token}` }, body: form }).then((r) => handle<{ url: string }>(r));
  },

  listChats: (token: string) =>
    fetch(`${API_URL}/api/chats`, {
      headers: authHeaders(token),
    }).then((r) => handle<Chat[]>(r)),

  getChat: (token: string, id: string) =>
    fetch(`${API_URL}/api/chats/${id}`, {
      headers: authHeaders(token),
    }).then((r) => handle<ChatWithMembers>(r)),

  createGroup: (
    token: string,
    body: { name: string; description?: string; member_ids: string[] }
  ) =>
    fetch(`${API_URL}/api/chats/group`, {
      method: "POST",
      headers: authHeaders(token),
      body: JSON.stringify(body),
    }).then((r) => handle<Chat>(r)),

  discoverGroups: (token: string) =>
    fetch(`${API_URL}/api/chats/discover`, {
      headers: authHeaders(token),
    }).then((r) => handle<DiscoverableGroup[]>(r)),

  joinGroup: (token: string, chatId: string) =>
    fetch(`${API_URL}/api/chats/${chatId}/join`, {
      method: "POST",
      headers: authHeaders(token),
    }).then((r) => handle<{ ok: boolean }>(r)),

  searchUsers: (token: string, q: string) =>
    fetch(`${API_URL}/api/users/search?q=${encodeURIComponent(q)}`, {
      headers: authHeaders(token),
    }).then((r) => handle<User[]>(r)),

  createDm: (token: string, userId: string) =>
    fetch(`${API_URL}/api/chats/dm`, {
      method: "POST",
      headers: authHeaders(token),
      body: JSON.stringify({ user_id: userId }),
    }).then((r) => handle<Chat>(r)),

  listMembers: (token: string, chatId: string) =>
    fetch(`${API_URL}/api/chats/${chatId}/members`, {
      headers: authHeaders(token),
    }).then((r) => handle<ChatMember[]>(r)),

  addMembers: (token: string, chatId: string, userIds: string[]) =>
    fetch(`${API_URL}/api/chats/${chatId}/members`, {
      method: "POST",
      headers: authHeaders(token),
      body: JSON.stringify({ user_ids: userIds }),
    }).then((r) => handle<string[]>(r)),

  removeMember: (token: string, chatId: string, userId: string) =>
    fetch(`${API_URL}/api/chats/${chatId}/members/${userId}`, {
      method: "DELETE",
      headers: authHeaders(token),
    }).then((r) => handle<{ ok: boolean }>(r)),

  changeRole: (
    token: string,
    chatId: string,
    userId: string,
    role: string
  ) =>
    fetch(`${API_URL}/api/chats/${chatId}/members/${userId}/role`, {
      method: "PUT",
      headers: authHeaders(token),
      body: JSON.stringify({ role }),
    }).then((r) => handle<{ ok: boolean; role: string }>(r)),

  getMessages: (
    token: string,
    chatId: string,
    opts?: { before?: string; limit?: number }
  ) => {
    const params = new URLSearchParams();
    if (opts?.before) params.set("before", opts.before);
    if (opts?.limit) params.set("limit", String(opts.limit));
    const q = params.toString();
    return fetch(
      `${API_URL}/api/messages/${chatId}${q ? `?${q}` : ""}`,
      { headers: authHeaders(token) }
    )
      .then((r) =>
        handle<{
          messages: Array<
            Message & {
              sender_username?: string | null;
              sender_display_name?: string | null;
            }
          >;
          has_more: boolean;
          next_cursor: string | null;
        }>(r)
      )
      .then((page) =>
        page.messages.map((m) => ({
          id: m.id,
          chat_id: m.chat_id,
          sender_id: m.sender_id,
          content: m.content,
          reply_to_id: m.reply_to_id,
          created_at: m.created_at,
          sender_username: m.sender_username ?? null,
        }))
      );
  },

  sendMessage: (
    token: string,
    chatId: string,
    content: string,
    replyToId?: string
  ) =>
    fetch(`${API_URL}/api/messages/${chatId}`, {
      method: "POST",
      headers: authHeaders(token),
      body: JSON.stringify({ content, reply_to_id: replyToId }),
    }).then((r) => handle<Message>(r)),
};
