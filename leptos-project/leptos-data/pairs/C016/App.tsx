import { useState } from "react";

export default function ProfileForm() {
  const [first, setFirst] = useState("");
  const [last, setLast] = useState("");

  const fullName = [first, last].filter(Boolean).join(" ");

  return (
    <form className="flex flex-col gap-2" onSubmit={(e) => e.preventDefault()}>
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="First name"
        value={first}
        onChange={(e) => setFirst(e.target.value)}
      />
      <input
        className="rounded border border-slate-300 px-3 py-1.5"
        placeholder="Last name"
        value={last}
        onChange={(e) => setLast(e.target.value)}
      />
      <p className="text-slate-700">Full name: {fullName || "—"}</p>
    </form>
  );
}
