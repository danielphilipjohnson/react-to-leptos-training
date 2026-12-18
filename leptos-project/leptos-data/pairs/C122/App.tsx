import { useState } from "react";

type Item = { id: number; name: string; tags: string[] };

const items: Item[] = [
  { id: 0, name: "Fix crash on login", tags: ["bug"] },
  { id: 1, name: "Add dark mode", tags: ["feature"] },
  { id: 2, name: "Update API docs", tags: ["docs"] },
  { id: 3, name: "Fix typo in header", tags: ["bug", "docs"] },
  { id: 4, name: "Add search", tags: ["feature", "docs"] },
];

const allTags = ["bug", "feature", "docs"];

export default function TagFilterBar() {
  const [active, setActive] = useState<string[]>([]);

  const toggle = (tag: string) => {
    setActive((prev) =>
      prev.includes(tag) ? prev.filter((t) => t !== tag) : [...prev, tag]
    );
  };

  const filtered = items.filter((item) =>
    active.every((t) => item.tags.includes(t))
  );

  return (
    <div>
      <div className="flex gap-2">
        {allTags.map((tag) => (
          <button
            key={tag}
            className={
              active.includes(tag)
                ? "rounded bg-slate-900 px-3 py-1 text-white"
                : "rounded border border-slate-300 px-3 py-1 text-slate-700"
            }
            onClick={() => toggle(tag)}
          >
            {tag}
          </button>
        ))}
        {active.length > 0 && (
          <button
            className="text-sm text-slate-500 underline"
            onClick={() => setActive([])}
          >
            Clear filters
          </button>
        )}
      </div>
      <p className="mt-2 text-sm text-slate-500">
        {filtered.length} of {items.length} items
      </p>
      <ul className="mt-2 list-disc pl-5 text-slate-700">
        {filtered.map((item) => (
          <li key={item.id}>{item.name}</li>
        ))}
      </ul>
    </div>
  );
}
