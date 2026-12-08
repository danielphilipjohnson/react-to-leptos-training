import { useState } from "react";

export default function InlineRename() {
  const [name, setName] = useState("Untitled");
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState("");

  return (
    <div>
      {editing ? (
        <span>
          <input
            className="rounded border border-slate-300 px-2 py-1"
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
          />
          <button
            className="ml-2 rounded bg-slate-900 px-2 py-1 text-white"
            onClick={() => {
              if (draft.trim()) setName(draft.trim());
              setEditing(false);
            }}
          >
            Save
          </button>
        </span>
      ) : (
        <span>
          <span className="font-medium text-slate-900">{name}</span>
          <button
            className="ml-2 text-slate-500 underline"
            onClick={() => {
              setDraft(name);
              setEditing(true);
            }}
          >
            Rename
          </button>
        </span>
      )}
    </div>
  );
}
