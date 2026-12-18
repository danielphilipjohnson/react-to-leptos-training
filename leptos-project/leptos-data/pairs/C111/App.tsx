import { useEffect, useState } from "react";

type Item = { name: string; category: string };

export default function FilterableSearch() {
  const [items, setItems] = useState<Item[]>([]);
  const [filter, setFilter] = useState("");
  const [category, setCategory] = useState("all");

  useEffect(() => {
    fetch("/api/items")
      .then((r) => r.json())
      .then((data: Item[]) => setItems(data));
  }, []);

  const filtered = items.filter((i) => {
    const matchText = i.name.toLowerCase().includes(filter.toLowerCase());
    const matchCat = category === "all" || i.category === category;
    return matchText && matchCat;
  });

  const categories = ["all", ...Array.from(new Set(items.map((i) => i.category)))];

  return (
    <div>
      <div className="flex gap-2">
        <input
          className="rounded border border-slate-300 px-3 py-1.5"
          placeholder="Filter by name..."
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
        />
        <select
          className="rounded border border-slate-300 px-3 py-1.5"
          value={category}
          onChange={(e) => setCategory(e.target.value)}
        >
          {categories.map((c) => (
            <option key={c} value={c}>
              {c}
            </option>
          ))}
        </select>
      </div>
      <p className="mt-2 text-slate-500">
        {filtered.length} of {items.length}
      </p>
      {filtered.length === 0 && (
        <p className="mt-2 text-slate-500">No matching items</p>
      )}
      <ul className="mt-2 list-disc pl-5 text-slate-700">
        {filtered.map((i) => (
          <li key={i.name}>
            {i.name} <span className="text-slate-400">({i.category})</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
