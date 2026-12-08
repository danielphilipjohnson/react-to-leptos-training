import { useEffect, useState } from "react";

export default function AutosaveIndicator() {
  const [text, setText] = useState("");
  const [saved, setSaved] = useState(true);

  useEffect(() => {
    if (text === "") return;
    setSaved(false);
    const id = setTimeout(() => setSaved(true), 500);
    return () => clearTimeout(id);
  }, [text]);

  return (
    <div>
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Type..."
        value={text}
        onChange={(e) => setText(e.target.value)}
      />
      <p className="mt-1 text-sm text-slate-500">{saved ? "Saved" : "Saving..."}</p>
    </div>
  );
}
