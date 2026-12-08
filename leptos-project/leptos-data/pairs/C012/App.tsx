import { useState } from "react";

export default function DoubleCount() {
  const [count, setCount] = useState(3);
  const double = count * 2;

  return (
    <div>
      <p className="text-slate-700">
        {count} x 2 = {double}
      </p>
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setCount((c) => c + 1)}
      >
        +1
      </button>
    </div>
  );
}
