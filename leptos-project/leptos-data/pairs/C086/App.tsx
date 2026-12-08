import { useState } from "react";

let nextId = 0;

export default function DynamicFormRows() {
  const [rows, setRows] = useState([{ id: nextId++, val: "" }]);

  const setVal = (id: number, val: string) =>
    setRows((rs) => rs.map((r) => (r.id === id ? { ...r, val } : r)));

  return (
    <div className="flex flex-col gap-2">
      {rows.map((r) => (
        <div key={r.id} className="flex gap-2">
          <input
            className="rounded border border-slate-300 px-3 py-1.5"
            value={r.val}
            onChange={(e) => setVal(r.id, e.target.value)}
          />
          <button
            className="rounded bg-red-100 px-2 py-1 text-red-700"
            onClick={() => setRows((rs) => rs.filter((x) => x.id !== r.id))}
          >
            x
          </button>
        </div>
      ))}
      <button className="w-fit rounded bg-slate-900 px-3 py-1.5 text-white" onClick={() => setRows((rs) => [...rs, { id: nextId++, val: "" }])}>
        Add row
      </button>
    </div>
  );
}
