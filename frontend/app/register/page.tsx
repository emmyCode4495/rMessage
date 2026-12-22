"use client";

import { AuthForm } from "@/components/auth/AuthForm";
import { api } from "@/lib/api";

export default function RegisterPage() {
  return (
    <AuthForm title="Create account" subtitle="It takes less than a minute." action="Create account" busy="Creating account…"
      fields={[
        { name: "username", label: "Username", autoComplete: "username", minLength: 3, maxLength: 32, required: true },
        { name: "email", label: "Email", type: "email", autoComplete: "email", required: true },
        { name: "display_name", label: "Display name (optional)", autoComplete: "name" },
        { name: "password", label: "Password (8 characters or more)", type: "password", autoComplete: "new-password", minLength: 8, maxLength: 128, required: true },
      ]}
      submit={(v) => api.register({ username: v.username, email: v.email, password: v.password, display_name: v.display_name || undefined })}
      footer={{ text: "Already have an account?", link: "Sign in", href: "/login" }} />
  );
}
