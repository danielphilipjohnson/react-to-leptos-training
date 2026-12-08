import { useState } from "react";

export default function SortToggle() {
  const [nums] = useState([4, 1, 7, 3]);
  const [asc, setAsc] = useState(true);

  const sorted = [...nums].sort((a, b) => (asc ? a - b : b - a));

  return (
    <div>
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setAsc((a) => !a)}
      >
        Sort {asc ? "descending" : "ascending"}
      </button>
      <p className="mt-2 text-slate-700">{sorted.join(", ")}</p>
    </div>
  );
}
