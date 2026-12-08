import { useState } from "react";

let nextId = 0;

export default function AddTodo() {
  const [todos, setTodos] = useState<Array<{ id: number; text: string }>>([]);
  const [text, setText] = useState("");

  const add = () => {
    const trimmed = text.trim();
    if (!trimmed) return;
    setTodos((t) => [...t, { id: nextId++, text: trimmed }]);
    setText("");
  };

  return (
    <div>
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="New todo"
        value={text}
        onChange={(e) => setText(e.target.value)}
      />
      <button
        className="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={add}
      >
        Add
      </button>
      <ul className="mt-2 list-disc pl-5">
        {todos.map((t) => (
          <li key={t.id}>{t.text}</li>
        ))}
      </ul>
    </div>
  );
}
