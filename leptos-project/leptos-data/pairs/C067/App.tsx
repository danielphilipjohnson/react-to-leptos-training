import { useState } from "react";

export default function PasswordMatch() {
  const [a, setA] = useState("");
  const [b, setB] = useState("");

  const match = a.length > 0 && a === b;

  return (
    <div className="flex flex-col gap-2">
      <input type="password" className="rounded border border-slate-300 px-3 py-1.5" placeholder="Password" value={a} onChange={(e) => setA(e.target.value)} />
      <input type="password" className="rounded border border-slate-300 px-3 py-1.5" placeholder="Repeat" value={b} onChange={(e) => setB(e.target.value)} />
      {b.length > 0 && (
        <p className={match ? "text-green-600" : "text-red-600"}>{match ? "Match" : "No match"}</p>
      )}
    </div>
  );
}
