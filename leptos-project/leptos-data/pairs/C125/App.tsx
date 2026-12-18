import { useEffect, useState } from "react";

export default function PollingStatus() {
  const [status, setStatus] = useState("Connecting...");
  const [lastUpdated, setLastUpdated] = useState("");
  const [polling, setPolling] = useState(true);

  useEffect(() => {
    if (!polling) return;
    const fetchStatus = () => {
      fetch("/api/status")
        .then((r) => r.json())
        .then((data: { status: string }) => {
          setStatus(data.status);
          setLastUpdated(new Date().toLocaleTimeString());
        });
    };
    fetchStatus();
    const interval = setInterval(fetchStatus, 5000);
    return () => clearInterval(interval);
  }, [polling]);

  return (
    <div>
      <p className="text-slate-700">
        Status: <span className="font-semibold">{status}</span>
      </p>
      {lastUpdated && (
        <p className="text-sm text-slate-500">Last updated: {lastUpdated}</p>
      )}
      <button
        className="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setPolling((p) => !p)}
      >
        {polling ? "Pause polling" : "Resume polling"}
      </button>
    </div>
  );
}
