import { useState } from "react";

export default function CounterReset() {
  const [count, setCount] = useState(0);

  return (
    <div className="flex items-center gap-2">
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setCount((c) => c + 1)}
      >
        Count: {count}
      </button>
      <button
        className="rounded bg-slate-200 px-3 py-1.5"
        onClick={() => setCount(0)}
      >
        Reset
      </button>
    </div>
  );
}
