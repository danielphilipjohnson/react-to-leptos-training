import { useState } from "react";

type Row = { id: number; name: string };

export default function EditableTable() {
  const [rows, setRows] = useState<Row[]>([
    { id: 0, name: "Alpha" },
    { id: 1, name: "Beta" },
  ]);
  const [editing, setEditing] = useState<number | null>(null);

  return (
    <table className="text-left text-slate-700">
      <tbody>
        {rows.map((r) => (
          <tr key={r.id}>
            <td className="px-3 py-1">
              {editing === r.id ? (
                <input
                  className="rounded border border-slate-300 px-2 py-1"
                  value={r.name}
                  onChange={(e) =>
                    setRows((rs) => rs.map((x) => (x.id === r.id ? { ...x, name: e.target.value } : x)))
                  }
                />
              ) : (
                r.name
              )}
            </td>
            <td className="px-3 py-1">
              <button className="text-slate-500 underline" onClick={() => setEditing(editing === r.id ? null : r.id)}>
                {editing === r.id ? "Done" : "Edit"}
              </button>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
