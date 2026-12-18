import { useState } from "react";

let nextId = 0;

export default function TodoCheckboxList() {
  const [todos, setTodos] = useState<Array<{ id: number; text: string; done: boolean }>>([]);
  const [text, setText] = useState("");

  const add = () => {
    const trimmed = text.trim();
    if (!trimmed) return;
    setTodos((t) => [...t, { id: nextId++, text: trimmed, done: false }]);
    setText("");
  };

  const toggle = (id: number) => {
    setTodos((t) => t.map((todo) => (todo.id === id ? { ...todo, done: !todo.done } : todo)));
  };

  const remove = (id: number) => {
    setTodos((t) => t.filter((todo) => todo.id !== id));
  };

  const remaining = todos.filter((t) => !t.done).length;

  return (
    <div>
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="New todo"
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => e.key === "Enter" && add()}
      />
      <ul className="mt-2 list-none pl-0">
        {todos.map((t) => (
          <li key={t.id} className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={t.done}
              onChange={() => toggle(t.id)}
            />
            <span className={t.done ? "line-through text-slate-400" : "text-slate-700"}>
              {t.text}
            </span>
            <button
              className="ml-auto rounded bg-slate-200 px-2 py-0.5 text-sm"
              onClick={() => remove(t.id)}
            >
              ×
            </button>
          </li>
        ))}
      </ul>
      <p className="mt-2 text-slate-500">{remaining} items left</p>
    </div>
  );
}
