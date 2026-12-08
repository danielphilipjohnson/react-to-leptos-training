import { useState } from "react";

const items = ["alpha", "beta", "gamma", "delta"];

export default function Dashboard() {
  const [query, setQuery] = useState("");
  const [asc, setAsc] = useState(true);

  const visible = items
    .filter((i) => i.includes(query.toLowerCase()))
    .sort((a, b) => (asc ? a.localeCompare(b) : b.localeCompare(a)));

  return (
    <div className="w-64 rounded border border-slate-200 p-3">
      <div className="flex gap-2">
        <input
          className="w-full rounded border border-slate-300 px-2 py-1"
          placeholder="Filter"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <button className="rounded bg-slate-900 px-2 py-1 text-white" onClick={() => setAsc((a) => !a)}>
          {asc ? "A-Z" : "Z-A"}
        </button>
      </div>
      <p className="mt-2 text-sm text-slate-500">{visible.length} items</p>
      <ul className="mt-1 list-disc pl-5 text-slate-700">
        {visible.map((i) => (
          <li key={i}>{i}</li>
        ))}
      </ul>
    </div>
  );
}
