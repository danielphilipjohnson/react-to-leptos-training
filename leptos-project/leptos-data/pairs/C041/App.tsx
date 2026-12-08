import { useState } from "react";

const tags = ["react", "rust", "wasm", "signals"];

export default function ChipToggle() {
  const [selected, setSelected] = useState<string[]>(["rust"]);

  const toggle = (t: string) =>
    setSelected((s) => (s.includes(t) ? s.filter((x) => x !== t) : [...s, t]));

  return (
    <div className="flex flex-wrap gap-2">
      {tags.map((t) => (
        <button
          key={t}
          className={
            selected.includes(t)
              ? "rounded-full bg-slate-900 px-3 py-1 text-sm text-white"
              : "rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700"
          }
          onClick={() => toggle(t)}
        >
          {t}
        </button>
      ))}
    </div>
  );
}
