import { useState } from "react";

export default function TextLimit() {
  const [text, setText] = useState("");
  const over = text.length > 10;

  return (
    <div>
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Max 10 chars"
        value={text}
        onChange={(e) => setText(e.target.value)}
      />
      <p className={over ? "mt-1 text-red-600" : "mt-1 text-slate-500"}>
        {text.length}/10
      </p>
    </div>
  );
}
