import { useEffect, useState } from "react";

type Note = { id: number; title: string; body: string };

const STORAGE_KEY = "draft-notes";

export default function DraftNotes() {
  const [notes, setNotes] = useState<Note[]>(() => {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw ? JSON.parse(raw) : [];
  });
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [draft, setDraft] = useState("");

  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(notes));
  }, [notes]);

  const selected = notes.find((n) => n.id === selectedId) ?? null;

  const selectNote = (note: Note) => {
    setSelectedId(note.id);
    setDraft(note.body);
  };

  const save = () => {
    if (selectedId === null) return;
    setNotes((ns) => ns.map((n) => (n.id === selectedId ? { ...n, body: draft } : n)));
  };

  const remove = (id: number) => {
    setNotes((ns) => ns.filter((n) => n.id !== id));
    if (selectedId === id) {
      setSelectedId(null);
      setDraft("");
    }
  };

  const createNote = () => {
    const id = Date.now();
    const note: Note = { id, title: `Note ${notes.length + 1}`, body: "" };
    setNotes((ns) => [...ns, note]);
    setSelectedId(id);
    setDraft("");
  };

  return (
    <div className="flex gap-4">
      <div className="w-48">
        <button
          className="mb-2 rounded bg-slate-900 px-3 py-1.5 text-white"
          onClick={createNote}
        >
          New Note
        </button>
        <ul className="list-none pl-0">
          {notes.map((n) => (
            <li key={n.id}>
              <button
                className={
                  n.id === selectedId
                    ? "block w-full rounded bg-slate-200 px-2 py-1 text-left"
                    : "block w-full px-2 py-1 text-left text-slate-700"
                }
                onClick={() => selectNote(n)}
              >
                {n.title}
              </button>
            </li>
          ))}
        </ul>
      </div>
      <div className="flex-1">
        {selected === null ? (
          <p className="text-slate-500">No note selected</p>
        ) : (
          <div>
            <textarea
              className="w-full rounded border border-slate-300 p-2"
              rows={6}
              value={draft}
              onChange={(e) => setDraft(e.target.value)}
            />
            <div className="mt-2">
              <button
                className="rounded bg-slate-900 px-3 py-1.5 text-white"
                onClick={save}
              >
                Save
              </button>
              <button
                className="ml-2 rounded bg-slate-200 px-3 py-1.5"
                onClick={() => remove(selected.id)}
              >
                Delete
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
