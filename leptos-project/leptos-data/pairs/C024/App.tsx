import { useState } from "react";

const items = [
  { title: "What is Leptos?", body: "A fine-grained reactive Rust web framework." },
  { title: "Why signals?", body: "State updates propagate without re-rendering the tree." },
];

export default function Accordion() {
  const [open, setOpen] = useState<number | null>(0);

  return (
    <div className="divide-y divide-slate-200 rounded border border-slate-200">
      {items.map((item, i) => (
        <div key={item.title}>
          <button
            className="w-full px-4 py-2 text-left font-medium text-slate-900"
            onClick={() => setOpen(open === i ? null : i)}
          >
            {item.title}
          </button>
          {open === i && <p className="px-4 pb-3 text-slate-600">{item.body}</p>}
        </div>
      ))}
    </div>
  );
}
