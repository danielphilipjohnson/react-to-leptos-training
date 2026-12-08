import { useState } from "react";

export default function Counter() {
  const [count, setCount] = useState(0);

  return (
    <button
      className="rounded bg-slate-900 px-3 py-1.5 text-white"
      onClick={() => setCount((c) => c + 1)}
    >
      {count}
    </button>
  );
}
