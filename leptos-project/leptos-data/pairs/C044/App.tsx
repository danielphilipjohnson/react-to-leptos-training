import { useState } from "react";

export default function PasswordStrength() {
  const [pw, setPw] = useState("");

  const strength = pw.length === 0 ? 0 : pw.length < 6 ? 1 : pw.length < 10 ? 2 : 3;
  const labels = ["", "weak", "ok", "strong"];

  return (
    <div>
      <input
        type="password"
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Password"
        value={pw}
        onChange={(e) => setPw(e.target.value)}
      />
      <p className="mt-1 text-slate-700">Strength: {labels[strength]}</p>
    </div>
  );
}
