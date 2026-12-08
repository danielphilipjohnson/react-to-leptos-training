import { useState } from "react";

export default function EmailCheck() {
  const [email, setEmail] = useState("");

  const valid = email.includes("@") && email.includes(".");

  return (
    <div>
      <input
        type="email"
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="you@example.com"
        value={email}
        onChange={(e) => setEmail(e.target.value)}
      />
      {email.length > 0 && (
        <p className={valid ? "mt-1 text-green-600" : "mt-1 text-red-600"}>
          {valid ? "Looks valid" : "Missing @ or ."}
        </p>
      )}
    </div>
  );
}
