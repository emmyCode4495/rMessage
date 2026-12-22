"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";
import { useStore } from "@/lib/store";

export default function Home() {
  const router = useRouter();
  const token = useStore((s) => s.token);

  useEffect(() => {
    if (token) router.replace("/chat");
    else router.replace("/login");
  }, [token, router]);

  return (
    <div className="flex h-screen items-center justify-center text-gray-400">
      Loading…
    </div>
  );
}
