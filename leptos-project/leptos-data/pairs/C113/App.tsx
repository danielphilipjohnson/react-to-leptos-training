import { useEffect, useState } from "react";

export default function DelayedMessage() {
  const [visible, setVisible] = useState(false);
  const [skipped, setSkipped] = useState(false);

  useEffect(() => {
    if (skipped) return;
    const timer = setTimeout(() => setVisible(true), 3000);
    return () => clearTimeout(timer);
  }, [skipped]);

  const show = visible || skipped;

  return (
    <div>
      {show ? (
        <p className="text-slate-700">Hello! This message was delayed.</p>
      ) : (
        <p className="text-slate-500">Loading...</p>
      )}
      {!show && (
        <button
          className="mt-2 rounded bg-slate-900 px-3 py-1.5 text-white"
          onClick={() => setSkipped(true)}
        >
          Show now
        </button>
      )}
    </div>
  );
}
