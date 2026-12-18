import { useState } from "react";

export default function DerivedState() {
  const [numbers, setNumbers] = useState<number[]>([]);
  const [input, setInput] = useState("");

  const add = () => {
    const n = Number(input);
    if (input.trim() === "" || isNaN(n)) return;
    setNumbers((prev) => [...prev, n]);
    setInput("");
  };

  const sum = numbers.reduce((a, b) => a + b, 0);
  const avg = numbers.length > 0 ? sum / numbers.length : 0;
  const min = numbers.length > 0 ? Math.min(...numbers) : 0;
  const max = numbers.length > 0 ? Math.max(...numbers) : 0;

  return (
    <div>
      <div className="flex gap-2">
        <input
          type="number"
          className="rounded border border-slate-300 px-3 py-1.5"
          placeholder="Add number"
          value={input}
          onChange={(e) => setInput(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && add()}
        />
        <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={add}>
          Add
        </button>
        {numbers.length > 0 && (
          <button
            className="rounded bg-slate-200 px-3 py-1.5"
            onClick={() => setNumbers((prev) => prev.slice(0, -1))}
          >
            Remove last
          </button>
        )}
      </div>
      {numbers.length === 0 ? (
        <p className="mt-2 text-slate-500">No numbers yet</p>
      ) : (
        <>
          <div className="mt-2 flex gap-1">
            {numbers.map((n, i) => (
              <span key={i} className="rounded bg-slate-200 px-2 py-1 text-sm">
                {n}
              </span>
            ))}
          </div>
          <div className="mt-2 text-slate-700">
            <p>Sum: {sum}</p>
            <p>Average: {avg.toFixed(2)}</p>
            <p>Min: {min}</p>
            <p>Max: {max}</p>
          </div>
        </>
      )}
    </div>
  );
}
