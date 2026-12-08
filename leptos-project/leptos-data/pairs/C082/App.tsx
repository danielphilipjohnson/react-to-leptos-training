import { useState } from "react";

export default function ValidationSummary() {
  const [email, setEmail] = useState("");
  const [pw, setPw] = useState("");

  const errors: string[] = [];
  if (!email.includes("@")) errors.push("Email invalid");
  if (pw.length < 6) errors.push("Password too short");

  return (
    <form className="flex flex-col gap-2" onSubmit={(e) => e.preventDefault()}>
      <input className="rounded border border-slate-300 px-3 py-1.5" placeholder="Email" value={email} onChange={(e) => setEmail(e.target.value)} />
      <input type="password" className="rounded border border-slate-300 px-3 py-1.5" placeholder="Password" value={pw} onChange={(e) => setPw(e.target.value)} />
      {errors.length > 0 && (
        <ul className="list-disc pl-5 text-red-600">
          {errors.map((e) => (
            <li key={e}>{e}</li>
          ))}
        </ul>
      )}
    </form>
  );
}
