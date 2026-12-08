import { useState } from "react";

const items = ["One", "Two", "Three"];

export default function MultiOpenAccordion() {
  const [open, setOpen] = useState<number[]>([0]);

  const toggle = (i: number) =>
    setOpen((o) => (o.includes(i) ? o.filter((x) => x !== i) : [...o, i]));

  return (
    <div className="divide-y divide-slate-200 rounded border border-slate-200">
      {items.map((t, i) => (
        <div key={t}>
          <button className="w-full px-4 py-2 text-left" onClick={() => toggle(i)}>
            {t}
          </button>
          {open.includes(i) && <p className="px-4 pb-3 text-slate-600">Body {t}</p>}
        </div>
      ))}
    </div>
  );
}
