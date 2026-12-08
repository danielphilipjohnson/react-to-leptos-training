import { useState } from "react";

const options = ["Apple", "Banana", "Cherry", "Date"];

export default function SearchableSelect() {
  const [query, setQuery] = useState("");
  const [chosen, setChosen] = useState("");

  const visible = options.filter((o) => o.toLowerCase().includes(query.toLowerCase()));

  return (
    <div>
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Search..."
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      <ul className="mt-1">
        {visible.map((o) => (
          <li key={o}>
            <button className="block w-full px-2 py-1 text-left text-slate-700 hover:bg-slate-100" onClick={() => setChosen(o)}>
              {o}
            </button>
          </li>
        ))}
      </ul>
      {chosen && <p className="mt-1 text-slate-900">Chosen: {chosen}</p>}
    </div>
  );
}
