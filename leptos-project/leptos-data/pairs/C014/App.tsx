import { useState } from "react";

let nextId = 0;

export default function RemoveTodo() {
  const [todos, setTodos] = useState<Array<{ id: number; text: string }>>([
    { id: nextId++, text: "Write React" },
    { id: nextId++, text: "Learn Leptos" },
  ]);

  return (
    <ul className="list-disc pl-5">
      {todos.map((t) => (
        <li key={t.id}>
          {t.text}
          <button
            className="ml-2 text-red-600"
            onClick={() => setTodos((ts) => ts.filter((x) => x.id !== t.id))}
          >
            Remove
          </button>
        </li>
      ))}
    </ul>
  );
}
