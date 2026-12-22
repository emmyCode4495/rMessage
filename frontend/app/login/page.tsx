"use client";

import { AuthForm } from "@/components/auth/AuthForm";
import { api } from "@/lib/api";

export default function LoginPage() {
  return (
    <AuthForm title="Welcome back" subtitle="Sign in to continue chatting." action="Sign in" busy="Signing in…"
      fields={[
        { name: "login", label: "Username or email", autoComplete: "username", required: true },
        { name: "password", label: "Password", type: "password", autoComplete: "current-password", required: true },
      ]}
      submit={(v) => api.login(v.login, v.password)}
      footer={{ text: "No account?", link: "Create one", href: "/register" }} />
  );
}
