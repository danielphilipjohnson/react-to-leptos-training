import { useState } from "react";

type Item = { id: number; text: string };

export default function EditableList() {
  const [items, setItems] = useState<Item[]>([
    { id: 0, text: "Alpha" },
    { id: 1, text: "Beta" },
  ]);
  const [editing, setEditing] = useState<number | null>(null);
  const [draft, setDraft] = useState("");

  const save = (id: number) => {
    setItems((xs) => xs.map((x) => (x.id === id ? { ...x, text: draft } : x)));
    setEditing(null);
  };

  return (
    <ul className="list-disc pl-5">
      {items.map((it) => (
        <li key={it.id}>
          {editing === it.id ? (
            <span>
              <input
                className="rounded border border-slate-300 px-2 py-1"
                value={draft}
                onChange={(e) => setDraft(e.target.value)}
              />
              <button className="ml-2 text-green-700" onClick={() => save(it.id)}>
                Save
              </button>
            </span>
          ) : (
            <span>
              {it.text}
              <button
                className="ml-2 text-slate-500 underline"
                onClick={() => {
                  setEditing(it.id);
                  setDraft(it.text);
                }}
              >
                Edit
              </button>
            </span>
          )}
        </li>
      ))}
    </ul>
  );
}
