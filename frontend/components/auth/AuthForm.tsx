"use client";

import { FormEvent, InputHTMLAttributes, useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useStore } from "@/lib/store";
import type { AuthResponse } from "@/lib/types";

export type Field = InputHTMLAttributes<HTMLInputElement> & { name: string; label: string };

type Props = {
  title: string;
  subtitle: string;
  fields: Field[];
  action: string;
  busy: string;
  submit: (values: Record<string, string>) => Promise<AuthResponse>;
  footer: { text: string; link: string; href: string };
};

const bubbles = [
  { text: "Hey, are you on rMessage yet?", mine: false },
  { text: "Just joining now 👋", mine: true },
  { text: "Great, see you inside.", mine: false },
];

export function AuthForm({ title, subtitle, fields, action, busy, submit, footer }: Props) {
  const router = useRouter();
  const setAuth = useStore((s) => s.setAuth);
  const [values, setValues] = useState<Record<string, string>>({});
  const [show, setShow] = useState(false);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);

  async function onSubmit(e: FormEvent) {
    e.preventDefault();
    setError("");
    setLoading(true);
    try {
      const res = await submit(values);
      setAuth(res.access_token, res.refresh_token, res.user);
      router.replace("/chat");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Something went wrong. Try again.");
      setLoading(false);
    }
  }

  return (
    <main className="grid min-h-screen lg:grid-cols-[5fr_6fr]">
      <section aria-hidden="true" className="hidden flex-col justify-between bg-dc-rail p-12 text-white lg:flex">
        <span className="text-3xl font-bold">rM</span>
        <div className="mx-auto flex w-full max-w-sm flex-col gap-3">
          {bubbles.map((b, i) => (
            <p key={b.text} style={{ animationDelay: `${0.3 + i * 0.7}s` }}
              className={`rise w-fit rounded-2xl px-4 py-3 ${b.mine ? "self-end rounded-br-none bg-white text-accent" : "rounded-bl-none bg-white/15"}`}>
              {b.text}
            </p>
          ))}
        </div>
        <p className="text-2xl font-semibold">Your conversations, in real time.</p>
      </section>

      <section className="flex items-center justify-center px-6 py-10">
        <div className="slide w-full max-w-sm">
          <span className="mb-8 flex h-12 w-12 items-center justify-center rounded-xl bg-accent text-lg font-bold text-white lg:hidden">rM</span>
          <h1 className="text-3xl font-semibold">{title}</h1>
          <p className="mb-8 mt-1 text-dc-muted">{subtitle}</p>
          <form onSubmit={onSubmit} className="space-y-4">
            {fields.map(({ label, ...f }) => (
              <label key={f.name} className="block text-sm font-medium">
                {label}
                <span className="relative mt-1.5 block">
                  <input {...f} type={f.type === "password" && show ? "text" : f.type}
                    value={values[f.name] ?? ""} onChange={(e) => setValues({ ...values, [f.name]: e.target.value })}
                    className="w-full rounded-xl border border-dc-active bg-dc-input px-4 py-3 font-normal transition focus:border-accent focus:bg-white focus:ring-4 focus:ring-accent/10" />
                  {f.type === "password" && (
                    <button type="button" onClick={() => setShow(!show)} className="absolute right-3 top-3 text-sm text-accent">{show ? "Hide" : "Show"}</button>
                  )}
                </span>
              </label>
            ))}
            {error && <p role="alert" className="shake rounded-xl bg-red-50 px-4 py-3 text-sm text-red-700">{error}</p>}
            <button disabled={loading} className="w-full rounded-xl bg-accent py-3 font-medium text-white transition hover:bg-accent-hover active:scale-[.98] disabled:opacity-60">
              {loading ? busy : action}
            </button>
          </form>
          <p className="mt-6 text-center text-sm text-dc-muted">
            {footer.text} <Link href={footer.href} className="font-medium text-accent hover:underline">{footer.link}</Link>
          </p>
        </div>
      </section>
    </main>
  );
}
