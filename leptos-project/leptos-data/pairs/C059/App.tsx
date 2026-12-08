import { useState } from "react";

export default function StatsBar() {
  const [nums, setNums] = useState<number[]>([2, 4]);
  const [text, setText] = useState("");

  const add = () => {
    const n = parseInt(text, 10);
    if (!isNaN(n)) setNums((v) => [...v, n]);
    setText("");
  };

  const sum = nums.reduce((a, b) => a + b, 0);

  return (
    <div>
      <input
        className="w-24 rounded border border-slate-300 px-3 py-1.5"
        placeholder="number"
        value={text}
        onChange={(e) => setText(e.target.value)}
      />
      <button className="ml-2 rounded bg-slate-900 px-3 py-1.5 text-white" onClick={add}>
        Add
      </button>
      <p className="mt-2 text-slate-700">
        n={nums.length} sum={sum} avg={nums.length ? (sum / nums.length).toFixed(1) : "0"}
      </p>
    </div>
  );
}
