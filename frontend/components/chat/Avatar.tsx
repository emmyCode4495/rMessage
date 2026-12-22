const COLORS = ["#5865f2", "#3ba55d", "#c77d0a", "#ed4245", "#b9488f"];

export const initials = (name: string) => name.slice(0, 2).toUpperCase();

export function Avatar({ name, size = 32, status }: { name: string; size?: number; status?: string }) {
  const color = COLORS[[...name].reduce((n, c) => n + c.charCodeAt(0), 0) % COLORS.length];
  return (
    <span className="relative shrink-0" style={{ width: size, height: size }}>
      <span className="flex h-full w-full items-center justify-center rounded-full text-xs font-medium text-white" style={{ background: color }}>
        {initials(name)}
      </span>
      {status && (
        <span className={`absolute -bottom-0.5 -right-0.5 h-3.5 w-3.5 rounded-full border-[3px] border-dc-side ${status === "online" ? "bg-green-500" : "bg-gray-500"}`} />
      )}
    </span>
  );
}
