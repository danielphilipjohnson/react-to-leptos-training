import { useState } from "react";

type Task = { id: number; text: string; done: boolean };

export default function DoneList() {
  const [tasks, setTasks] = useState<Task[]>([
    { id: 0, text: "Write React", done: true },
    { id: 1, text: "Learn Leptos", done: false },
  ]);

  return (
    <ul className="list-none pl-0">
      {tasks.map((t) => (
        <li key={t.id}>
          <label className="flex items-center gap-2 text-slate-700">
            <input
              type="checkbox"
              checked={t.done}
              onChange={() => setTasks((ts) => ts.map((x) => (x.id === t.id ? { ...x, done: !x.done } : x)))}
            />
            <span className={t.done ? "line-through text-slate-400" : ""}>{t.text}</span>
          </label>
        </li>
      ))}
    </ul>
  );
}
