import { useState } from "react";

function IncrementButton({ onClick }: { onClick: () => void }) {
  return (
    <button
      className="rounded bg-slate-900 px-3 py-1.5 text-white"
      onClick={onClick}
    >
      Increment
    </button>
  );
}

export default function Parent() {
  const [count, setCount] = useState(0);

  return (
    <div>
      <p className="text-slate-700">Count: {count}</p>
      <IncrementButton onClick={() => setCount((c) => c + 1)} />
    </div>
  );
}
