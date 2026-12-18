import { useState } from "react";

const initialItems = [
  { id: 0, text: "Apple" },
  { id: 1, text: "Banana" },
  { id: 2, text: "Cherry" },
];

export default function ShowFallbackEdit() {
  const [items, setItems] = useState(initialItems);
  const [editingId, setEditingId] = useState<number | null>(null);
  const [draft, setDraft] = useState("");

  const startEdit = (id: number, text: string) => {
    setEditingId(id);
    setDraft(text);
  };

  const save = () => {
    if (editingId === null) return;
    setItems((list) => list.map((i) => (i.id === editingId ? { ...i, text: draft } : i)));
    setEditingId(null);
  };

  return (
    <ul className="list-none pl-0">
      {items.map((item) => (
        <li key={item.id} className="flex items-center gap-2 py-1">
          {editingId === item.id ? (
            <>
              <input
                className="rounded border border-slate-300 px-2 py-1"
                value={draft}
                onChange={(e) => setDraft(e.target.value)}
              />
              <button className="rounded bg-slate-900 px-2 py-1 text-sm text-white" onClick={save}>
                Save
              </button>
              <button className="rounded bg-slate-200 px-2 py-1 text-sm" onClick={() => setEditingId(null)}>
                Cancel
              </button>
            </>
          ) : (
            <>
              <span className="text-slate-700">{item.text}</span>
              <button
                className="ml-auto rounded bg-slate-200 px-2 py-1 text-sm"
                onClick={() => startEdit(item.id, item.text)}
              >
                Rename
              </button>
            </>
          )}
        </li>
      ))}
    </ul>
  );
}
