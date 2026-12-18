import { useEffect, useState } from "react";

export default function AsyncSearch() {
  const [query, setQuery] = useState("");
  const [loading, setLoading] = useState(false);
  const [results, setResults] = useState<string[]>([]);

  useEffect(() => {
    if (!query) {
      setResults([]);
      setLoading(false);
      return;
    }
    let cancelled = false;
    setLoading(true);
    const timer = setTimeout(() => {
      fetch(`/api/search?q=${query}`)
        .then((r) => r.json())
        .then((data: string[]) => {
          if (!cancelled) {
            setResults(data);
            setLoading(false);
          }
        });
    }, 300);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [query]);

  return (
    <div>
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Search..."
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      {loading && <p className="mt-2 text-slate-500">Loading...</p>}
      {!loading && query && results.length === 0 && (
        <p className="mt-2 text-slate-500">No results</p>
      )}
      <ul className="mt-2 list-disc pl-5 text-slate-700">
        {results.map((r) => (
          <li key={r}>{r}</li>
        ))}
      </ul>
    </div>
  );
}
