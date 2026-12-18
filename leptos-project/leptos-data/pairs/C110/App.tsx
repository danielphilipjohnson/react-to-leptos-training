import { useEffect, useState } from "react";

type Todo = { id: number; text: string; done: boolean };

export default function AsyncTodoFetch() {
  const [todos, setTodos] = useState<Todo[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(false);
  const [text, setText] = useState("");

  const load = () => {
    setLoading(true);
    setError(false);
    fetch("/api/todos")
      .then((r) => {
        if (!r.ok) throw new Error("failed");
        return r.json();
      })
      .then((data: Todo[]) => {
        setTodos(data);
        setLoading(false);
      })
      .catch(() => {
        setError(true);
        setLoading(false);
      });
  };

  useEffect(load, []);

  const toggle = (id: number) => {
    setTodos((ts) => ts.map((t) => (t.id === id ? { ...t, done: !t.done } : t)));
  };

  const add = () => {
    const trimmed = text.trim();
    if (!trimmed) return;
    setTodos((ts) => [...ts, { id: Date.now(), text: trimmed, done: false }]);
    setText("");
  };

  if (loading) return <p className="text-slate-500">Loading todos...</p>;
  if (error) {
    return (
      <div>
        <p className="text-red-600">Failed to load todos</p>
        <button
          className="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
          onClick={load}
        >
          Retry
        </button>
      </div>
    );
  }

  return (
    <div>
      <div>
        <input
          className="rounded border border-slate-300 px-3 py-1.5"
          placeholder="New todo"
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
          </li>
        ))}
      </ul>
    </div>
  );
}
