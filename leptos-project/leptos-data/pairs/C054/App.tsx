import { useEffect, useState } from "react";

export default function EffectDeps() {
  const [count, setCount] = useState(1);
  const [lastDoubled, setLastDoubled] = useState(2);

  useEffect(() => {
    setLastDoubled(count * 2);
  }, [count]);

  return (
    <div>
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setCount((c) => c + 1)}
      >
        Count: {count}
      </button>
      <p className="mt-2 text-slate-700">Last doubled: {lastDoubled}</p>
    </div>
  );
}
