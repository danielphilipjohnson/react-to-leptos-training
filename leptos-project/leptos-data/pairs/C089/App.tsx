import { useEffect, useState } from "react";

export default function SearchResults() {
  const [query, setQuery] = useState("");
  const [state, setState] = useState<{ loading: boolean; results: string[] }>({
    loading: false,
    results: [],
  });

  useEffect(() => {
    if (!query) {
      setState({ loading: false, results: [] });
      return;
    }
    let cancelled = false;
    setState({ loading: true, results: [] });
    fetch(`/api/search?q=${query}`)
      .then((r) => r.json())
      .then((data) => {
        if (!cancelled) setState({ loading: false, results: data });
      });
    return () => {
      cancelled = true;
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
      {state.loading && <p className="mt-2 text-slate-500">Searching...</p>}
      {!state.loading && state.results.length === 0 && query && (
        <p className="mt-2 text-slate-500">No results</p>
      )}
      <ul className="mt-2 list-disc pl-5 text-slate-700">
        {state.results.map((r) => (
          <li key={r}>{r}</li>
        ))}
      </ul>
    </div>
  );
}
