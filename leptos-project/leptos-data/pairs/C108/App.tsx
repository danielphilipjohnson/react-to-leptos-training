import { useState } from "react";

let nextId = 0;

export default function ShoppingList() {
  const [items, setItems] = useState<Array<{ id: number; text: string; bought: boolean }>>([]);
  const [text, setText] = useState("");

  const add = () => {
    const trimmed = text.trim();
    if (!trimmed) return;
    setItems((list) => [...list, { id: nextId++, text: trimmed, bought: false }]);
    setText("");
  };

  const toggle = (id: number) => {
    setItems((list) => list.map((item) => (item.id === id ? { ...item, bought: !item.bought } : item)));
  };

  const remove = (id: number) => {
    setItems((list) => list.filter((item) => item.id !== id));
  };

  const total = items.length;
  const bought = items.filter((i) => i.bought).length;

  return (
    <div>
      <h2 className="text-lg font-semibold text-slate-700">
        Shopping List — {bought}/{total} bought
      </h2>
      <div className="mt-2">
        <input
          className="rounded border border-slate-300 px-3 py-1.5"
          placeholder="Add item"
          value={text}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && add()}
        />
        <button
          className="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
          onClick={add}
        >
          Add
        </button>
      </div>
      <ul className="mt-2 list-none pl-0">
        {items.map((item) => (
          <li key={item.id} className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={item.bought}
              onChange={() => toggle(item.id)}
            />
            <span className={item.bought ? "line-through text-slate-400" : "text-slate-700"}>
              {item.text}
            </span>
            <button
              className="ml-auto rounded bg-slate-200 px-2 py-0.5 text-sm"
              onClick={() => remove(item.id)}
            >
              ×
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
