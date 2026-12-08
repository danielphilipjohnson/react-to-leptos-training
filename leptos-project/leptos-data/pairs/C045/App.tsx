import { useState } from "react";

const opts = ["Email", "SMS", "Push"];

export default function NotifyPrefs() {
  const [sel, setSel] = useState<string[]>(["Email"]);

  const toggle = (o: string) =>
    setSel((s) => (s.includes(o) ? s.filter((x) => x !== o) : [...s, o]));

  return (
    <div>
      {opts.map((o) => (
        <label key={o} className="mr-4 flex items-center gap-1 text-slate-700">
          <input type="checkbox" checked={sel.includes(o)} onChange={() => toggle(o)} />
          {o}
        </label>
      ))}
      <p className="mt-2 text-sm text-slate-500">{sel.length} selected</p>
    </div>
  );
}
