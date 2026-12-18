import { useState } from "react";

const initialItems = [
  { id: 0, text: "Fix login bug" },
  { id: 1, text: "Write docs" },
  { id: 2, text: "Review PRs" },
  { id: 3, text: "Deploy staging" },
];

export default function ReorderList() {
  const [items, setItems] = useState(initialItems);

  const move = (index: number, dir: -1 | 1) => {
    setItems((list) => {
      const next = [...list];
      const target = index + dir;
      if (target < 0 || target >= next.length) return next;
      [next[index], next[target]] = [next[target], next[index]];
      return next;
    });
  };

  return (
    <ul className="list-none pl-0">
      {items.map((item, i) => (
        <li key={item.id} className="flex items-center gap-2 py-1">
          <span className="text-slate-700">{item.text}</span>
          <button
            className="ml-auto rounded bg-slate-200 px-2 py-0.5 text-sm"
            disabled={i === 0}
            onClick={() => move(i, -1)}
          >
            ↑
          </button>
          <button
            className="rounded bg-slate-200 px-2 py-0.5 text-sm"
            disabled={i === items.length - 1}
            onClick={() => move(i, 1)}
          >
            ↓
          </button>
        </li>
      ))}
    </ul>
  );
}
