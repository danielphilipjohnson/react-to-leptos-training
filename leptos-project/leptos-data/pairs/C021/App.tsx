import { useState } from "react";

export default function CharCount() {
  const [text, setText] = useState("");

  return (
    <div>
      <textarea
        className="w-full rounded border border-slate-300 p-2"
        placeholder="Type something"
        value={text}
        onChange={(e) => setText(e.target.value)}
      />
      <p className="mt-1 text-sm text-slate-500">{text.length}/280</p>
    </div>
  );
}
