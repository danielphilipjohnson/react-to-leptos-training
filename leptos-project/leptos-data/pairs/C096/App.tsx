import { useState } from "react";

type Todo = { id: number; text: string; done: boolean };
type Filter = "all" | "active" | "done";

let nextId = 0;

export default function MiniTodo() {
  const [todos, setTodos] = useState<Todo[]>([]);
  const [text, setText] = useState("");
  const [filter, setFilter] = useState<Filter>("all");

  const add = () => {
    const t = text.trim();
    if (!t) return;
    setTodos((ts) => [...ts, { id: nextId++, text: t, done: false }]);
    setText("");
  };

  const visible = todos.filter((t) =>
    filter === "all" ? true : filter === "done" ? t.done : !t.done
  );

  return (
    <div>
      <div className="flex gap-2">
        <input
          className="rounded border border-slate-300 px-3 py-1.5"
          placeholder="New todo"
          value={text}
          onChange={(e) => setText(e.target.value)}
        />
        <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={add}>
          Add
        </button>
      </div>
      <div className="mt-2 flex gap-2">
        {(["all", "active", "done"] as Filter[]).map((f) => (
          <button
            key={f}
            className={f === filter ? "font-semibold text-slate-900 underline" : "text-slate-500"}
            onClick={() => setFilter(f)}
          >
            {f}
          </button>
        ))}
      </div>
      <ul className="mt-2 list-disc pl-5">
        {visible.map((t) => (
          <li key={t.id}>
            <label className="flex items-center gap-2">
              <input
                type="checkbox"
                checked={t.done}
                onChange={() =>
                  setTodos((ts) => ts.map((x) => (x.id === t.id ? { ...x, done: !x.done } : x)))
                }
              />
              <span className={t.done ? "line-through text-slate-400" : "text-slate-700"}>{t.text}</span>
              <button
                className="ml-2 text-red-600"
                onClick={() => setTodos((ts) => ts.filter((x) => x.id !== t.id))}
              >
                x
              </button>
            </label>
          </li>
        ))}
      </ul>
    </div>
  );
}
