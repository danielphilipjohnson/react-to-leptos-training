import { useState } from "react";

type Row = { name: string; age: number };
const rows: Row[] = [
  { name: "Zoe", age: 31 },
  { name: "Amy", age: 25 },
];

export default function SortableTable() {
  const [asc, setAsc] = useState(true);
  const sorted = [...rows].sort((a, b) => (asc ? a.age - b.age : b.age - a.age));

  return (
    <table className="text-left text-slate-700">
      <thead>
        <tr>
          <th className="px-3 py-1">Name</th>
          <th className="px-3 py-1">
            <button className="font-semibold underline" onClick={() => setAsc((a) => !a)}>
              Age {asc ? "↑" : "↓"}
            </button>
          </th>
        </tr>
      </thead>
      <tbody>
        {sorted.map((r) => (
          <tr key={r.name}>
            <td className="px-3 py-1">{r.name}</td>
            <td className="px-3 py-1">{r.age}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
