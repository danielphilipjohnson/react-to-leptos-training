import { useState } from "react";

export default function NoteSaver() {
  const [draft, setDraft] = useState("");
  const [saved, setSaved] = useState("");

  return (
    <div>
      <textarea
        className="w-full rounded border border-slate-300 p-2"
        placeholder="Draft note"
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
      />
      <button
        className="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setSaved(draft)}
      >
        Save
      </button>
      {saved && <p className="mt-2 text-slate-700">Saved: {saved}</p>}
    </div>
  );
}
