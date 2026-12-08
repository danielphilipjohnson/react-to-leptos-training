import { useState } from "react";

const items = ["Apple", "Banana", "Cherry", "Date", "Elderberry"];

export default function SearchFilter() {
  const [query, setQuery] = useState("");

  const filtered = items.filter((i) => i.toLowerCase().includes(query.toLowerCase()));

  return (
    <div>
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Search..."
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      <ul className="mt-2 list-disc pl-5 text-slate-700">
        {filtered.map((i) => (
          <li key={i}>{i}</li>
        ))}
      </ul>
    </div>
  );
}
