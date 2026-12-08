import { useState } from "react";

export default function ClampedNumber() {
  const [text, setText] = useState("5");
  const n = Math.min(10, Math.max(0, parseInt(text || "0", 10) || 0));

  return (
    <div className="flex items-center gap-2">
      <input
        type="number"
        className="w-24 rounded border border-slate-300 px-3 py-1.5"
        value={text}
        onChange={(e) => setText(e.target.value)}
      />
      <span className="text-slate-700">clamped: {n}</span>
    </div>
  );
}
