import { useState } from "react";

const people = [
  { name: "Zoe", age: 31 },
  { name: "Amy", age: 25 },
  { name: "Max", age: 40 },
];

export default function SortPeople() {
  const [byAge, setByAge] = useState(false);

  const sorted = [...people].sort((a, b) => (byAge ? a.age - b.age : a.name.localeCompare(b.name)));

  return (
    <div>
      <button className="rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setByAge((b) => !b)}>
        Sort by {byAge ? "name" : "age"}
      </button>
      <ul className="mt-2 list-disc pl-5 text-slate-700">
        {sorted.map((p) => (
          <li key={p.name}>
            {p.name} ({p.age})
          </li>
        ))}
      </ul>
    </div>
  );
}
