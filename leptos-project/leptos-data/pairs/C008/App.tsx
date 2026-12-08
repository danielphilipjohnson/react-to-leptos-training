import { useState } from "react";

export default function Stepper() {
  const [count, setCount] = useState(0);

  return (
    <div className="flex items-center gap-2">
      <button
        className="rounded bg-slate-200 px-3 py-1.5"
        disabled={count <= 0}
        onClick={() => setCount((c) => c - 1)}
      >
        -
      </button>
      <span className="w-8 text-center">{count}</span>
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        disabled={count >= 10}
        onClick={() => setCount((c) => c + 1)}
      >
        +
      </button>
    </div>
  );
}
