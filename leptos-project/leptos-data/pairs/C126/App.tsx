import { useEffect, useState } from "react";

export default function SearchWithAbort() {
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<string[]>([]);
  const [searching, setSearching] = useState(false);

  useEffect(() => {
    if (!query) {
      setResults([]);
      setSearching(false);
      return;
    }
    const controller = new AbortController();
    setSearching(true);
    fetch(`/api/search?q=${query}`, { signal: controller.signal })
      .then((r) => r.json())
      .then((data: string[]) => {
        setResults(data);
        setSearching(false);
      })
      .catch((err) => {
        if (err.name !== "AbortError") setSearching(false);
      });
    return () => controller.abort();
  }, [query]);

  return (
    <div>
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Search..."
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      {searching && <p className="mt-2 text-slate-500">Searching...</p>}
      {!searching && query && results.length === 0 && (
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
