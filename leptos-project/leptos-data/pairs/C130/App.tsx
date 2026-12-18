import { useEffect, useState } from "react";

function Child({ onMount, onUnmount }: { onMount: () => void; onUnmount: () => void }) {
  useEffect(() => {
    onMount();
    return () => onUnmount();
  }, [onMount, onUnmount]);
  return <p className="text-slate-700">Child is visible</p>;
}

export default function LifecycleLogger() {
  const [logs, setLogs] = useState<string[]>([]);
  const [showChild, setShowChild] = useState(false);

  const addLog = (msg: string) => {
    setLogs((prev) => [...prev, `[${new Date().toLocaleTimeString()}] ${msg}`]);
  };

  useEffect(() => {
    addLog("mounted");
  }, []);

  return (
    <div>
      <button
        className="rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setShowChild((s) => !s)}
      >
        {showChild ? "Hide child" : "Show child"}
      </button>
      {showChild && (
        <Child
          onMount={() => addLog("child mounted")}
          onUnmount={() => addLog("child unmounted")}
        />
      )}
      <ul className="mt-2 list-disc pl-5 text-sm text-slate-500">
        {logs.map((log, i) => (
          <li key={i}>{log}</li>
        ))}
      </ul>
      {logs.length > 0 && (
        <button
          className="mt-2 rounded bg-slate-200 px-3 py-1.5 text-sm"
          onClick={() => setLogs([])}
        >
          Clear log
        </button>
      )}
    </div>
  );
}
