import { useState } from "react";

export default function TagInput() {
  const [tags, setTags] = useState<string[]>([]);
  const [text, setText] = useState("");

  const add = () => {
    const t = text.trim();
    if (t && !tags.includes(t)) setTags((ts) => [...ts, t]);
    setText("");
  };

  return (
    <div>
      <div className="flex gap-2">
        <input
          className="rounded border border-slate-300 px-3 py-1.5"
          placeholder="Add tag"
          value={text}
          onChange={(e) => setText(e.target.value)}
        />
        <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={add}>
          Add
        </button>
      </div>
      <div className="mt-2 flex flex-wrap gap-2">
        {tags.map((t) => (
          <span key={t} className="rounded-full bg-slate-200 px-3 py-1 text-sm text-slate-700">
            {t}
          </span>
        ))}
      </div>
    </div>
  );
}
