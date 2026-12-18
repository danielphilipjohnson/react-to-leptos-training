import { useEffect, useState } from "react";

export default function SearchWithDebounce() {
  const [input, setInput] = useState("");
  const [query, setQuery] = useState("");
  const [loading, setLoading] = useState(false);
  const [results, setResults] = useState<string[]>([]);

  useEffect(() => {
    const timer = setTimeout(() => setQuery(input), 500);
    return () => clearTimeout(timer);
  }, [input]);

  useEffect(() => {
    if (!query) {
      setResults([]);
      return;
    }
    let cancelled = false;
    setLoading(true);
    fetch(`/api/search?q=${query}`)
      .then((r) => r.json())
      .then((data: string[]) => {
        if (!cancelled) {
          setResults(data);
          setLoading(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [query]);

  return (
    <div>
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Type to search..."
        value={input}
        onChange={(e) => setInput(e.target.value)}
      />
      {loading && <p className="mt-2 text-slate-500">Searching...</p>}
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
