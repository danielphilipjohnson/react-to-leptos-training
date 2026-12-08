import { useEffect, useState } from "react";

export default function ResourceFetch() {
  const [query, setQuery] = useState("leptos");
  const [results, setResults] = useState<string[] | null>(null);

  useEffect(() => {
    let cancelled = false;
    setResults(null);
    fetch(`/api/search?q=${query}`)
      .then((r) => r.json())
      .then((data) => {
        if (!cancelled) setResults(data);
      });
    return () => {
      cancelled = true;
    };
  }, [query]);

  return (
    <div>
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Search"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      {results === null ? (
        <p className="mt-2 text-slate-500">Loading...</p>
      ) : (
        <ul className="mt-2 list-disc pl-5 text-slate-700">
          {results.map((r) => (
            <li key={r}>{r}</li>
          ))}
        </ul>
      )}
    </div>
  );
}
