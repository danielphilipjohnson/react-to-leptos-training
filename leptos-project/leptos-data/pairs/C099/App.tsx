import { useState } from "react";

type Todo = { id: number; text: string; done: boolean };
let nextId = 0;

export default function TodoStats() {
  const [todos, setTodos] = useState<Todo[]>([]);
  const [text, setText] = useState("");

  const add = () => {
    const t = text.trim();
    if (!t) return;
    setTodos((ts) => [...ts, { id: nextId++, text: t, done: false }]);
    setText("");
  };

  const done = todos.filter((t) => t.done).length;

  return (
    <div>
      <div className="flex gap-2">
        <input className="rounded border border-slate-300 px-3 py-1.5" placeholder="Todo" value={text} onChange={(e) => setText(e.target.value)} />
        <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={add}>
          Add
        </button>
      </div>
      <p className="mt-2 text-sm text-slate-500">
        {todos.length} total, {done} done
      </p>
      <ul className="mt-1 list-disc pl-5">
        {todos.map((t) => (
          <li key={t.id}>
            <label className="flex items-center gap-2 text-slate-700">
              <input
                type="checkbox"
                checked={t.done}
                onChange={() => setTodos((ts) => ts.map((x) => (x.id === t.id ? { ...x, done: !x.done } : x)))}
              />
              {t.text}
            </label>
          </li>
        ))}
      </ul>
    </div>
  );
}
