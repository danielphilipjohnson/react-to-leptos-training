import { useState } from "react";

function useCounter(initial: number) {
  const [count, setCount] = useState(initial);
  const increment = () => setCount((c) => c + 1);
  const decrement = () => setCount((c) => c - 1);
  return { count, increment, decrement };
}

function CounterWidget({ label, initial }: { label: string; initial: number }) {
  const { count, increment, decrement } = useCounter(initial);
  return (
    <div className="flex items-center gap-2">
      <span className="text-slate-700">{label}:</span>
      <button className="rounded bg-slate-200 px-2 py-1" onClick={decrement}>
        −
      </button>
      <span className="w-8 text-center">{count}</span>
      <button
        className="rounded bg-slate-900 px-2 py-1 text-white"
        onClick={increment}
      >
        +
      </button>
    </div>
  );
}

export default function CustomHook() {
  return (
    <div className="flex flex-col gap-2">
      <CounterWidget label="Apples" initial={0} />
      <CounterWidget label="Oranges" initial={10} />
    </div>
  );
}
