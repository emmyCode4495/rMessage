export type User = {
  id: string;
  username: string;
  display_name: string | null;
  avatar_url: string | null;
  status: string;
  last_seen_at: string | null;
};

export type AuthResponse = {
  access_token: string;
  refresh_token: string;
  user: User;
};

export type Chat = {
  id: string;
  type: "dm" | "group";
  name: string | null;
  description: string | null;
  avatar_url: string | null;
  created_by: string | null;
  created_at: string;
  updated_at: string;
};

export type DiscoverableGroup = {
  id: string;
  name: string | null;
  description: string | null;
  avatar_url: string | null;
  member_count: number;
};

export type ChatMember = {
  user_id: string;
  role: "owner" | "admin" | "member";
  nickname: string | null;
  username: string | null;
  display_name: string | null;
  avatar_url: string | null;
};

export type ChatWithMembers = Chat & {
  members: ChatMember[];
};

export type Message = {
  id: string;
  chat_id: string;
  sender_id: string;
  content: string | null;
  reply_to_id: string | null;
  created_at: string;
  sender_username?: string | null;
};

export type ServerMessage =
  | { type: "ready"; user_id: string }
  | {
      type: "message";
      id: string;
      chat_id: string;
      sender_id: string;
      content: string | null;
      reply_to_id: string | null;
      created_at: string;
      sender_username?: string | null;
    }
  | { type: "typing"; chat_id: string; user_id: string; is_typing: boolean }
  | {
      type: "presence";
      user_id: string;
      status: string;
      last_seen_at?: string | null;
    }
  | {
      type: "receipt";
      chat_id: string;
      message_id: string;
      user_id: string;
      status: string;
    }
  | {
      type: "member_update";
      chat_id: string;
      user_id: string;
      action: string;
      role?: string | null;
    }
  | { type: "error"; code: string; message: string }
  | { type: "pong" };
