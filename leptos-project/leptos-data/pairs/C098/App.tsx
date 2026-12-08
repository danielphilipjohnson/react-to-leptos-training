import { useEffect, useState } from "react";

export default function CounterPersist() {
  const [count, setCount] = useState(() => Number(localStorage.getItem("count") || "0"));

  useEffect(() => {
    localStorage.setItem("count", String(count));
  }, [count]);

  return (
    <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setCount((c) => c + 1)}>
      {count}
    </button>
  );
}
