import { useEffect, useState } from "react";

export default function PaginatedResults() {
  const [items, setItems] = useState<string[]>([]);
  const [page, setPage] = useState(0);
  const per = 5;

  useEffect(() => {
    fetch("/api/items")
      .then((r) => r.json())
      .then((data: string[]) => setItems(data));
  }, []);

  const pages = Math.ceil(items.length / per);
  const visible = items.slice(page * per, page * per + per);

  return (
    <div>
      <ul className="list-disc pl-5 text-slate-700">
        {visible.map((i) => (
          <li key={i}>{i}</li>
        ))}
      </ul>
      <div className="mt-2 flex items-center gap-2">
        <button
          className="rounded bg-slate-200 px-3 py-1.5"
          disabled={page === 0}
          onClick={() => setPage((p) => p - 1)}
        >
          Prev
        </button>
        <span className="px-2 py-1.5 text-slate-500">
          Page {page + 1} of {pages}
        </span>
        <button
          className="rounded bg-slate-900 px-3 py-1.5 text-white"
          disabled={page >= pages - 1}
          onClick={() => setPage((p) => p + 1)}
        >
          Next
        </button>
      </div>
    </div>
  );
}
