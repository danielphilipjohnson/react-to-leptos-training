import { useState } from "react";

const items = ["Banana", "apple", "Cherry", "date"];

export default function FilterSortCount() {
  const [query, setQuery] = useState("");
  const [asc, setAsc] = useState(true);

  const visible = items
    .filter((i) => i.toLowerCase().includes(query.toLowerCase()))
    .sort((a, b) => (asc ? a.localeCompare(b) : b.localeCompare(a)));

  return (
    <div>
      <div className="flex gap-2">
        <input
          className="rounded border border-slate-300 px-3 py-1.5"
          placeholder="Filter"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setAsc((a) => !a)}>
          {asc ? "A-Z" : "Z-A"}
        </button>
      </div>
      <p className="mt-2 text-sm text-slate-500">{visible.length} of {items.length}</p>
      <ul className="list-disc pl-5 text-slate-700">
        {visible.map((i) => (
          <li key={i}>{i}</li>
        ))}
      </ul>
    </div>
  );
}
