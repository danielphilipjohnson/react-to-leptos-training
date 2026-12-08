import { useEffect, useState } from "react";

export default function ResourceError() {
  const [q, setQ] = useState("ok");
  const [state, setState] = useState<{ loading: boolean; data: string; error: string }>({
    loading: true,
    data: "",
    error: "",
  });

  useEffect(() => {
    let cancelled = false;
    setState({ loading: true, data: "", error: "" });
    fetch(`/api?q=${q}`)
      .then((r) => {
        if (!r.ok) throw new Error("failed");
        return r.json();
      })
      .then((d) => !cancelled && setState({ loading: false, data: d, error: "" }))
      .catch(() => !cancelled && setState({ loading: false, data: "", error: "Failed to load" }));
    return () => {
      cancelled = true;
    };
  }, [q]);

  return (
    <div>
      <input className="rounded border border-slate-300 px-3 py-1.5" value={q} onChange={(e) => setQ(e.target.value)} />
      {state.loading && <p className="mt-1 text-slate-500">Loading</p>}
      {state.error && <p className="mt-1 text-red-600">{state.error}</p>}
      {state.data && <p className="mt-1 text-slate-700">{state.data}</p>}
    </div>
  );
}
