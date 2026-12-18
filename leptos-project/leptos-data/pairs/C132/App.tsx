import { useEffect, useState } from "react";

const STORAGE_KEY = "storage-draft";

export default function StorageDraft() {
  const [name, setName] = useState(() => {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw ? JSON.parse(raw).name ?? "" : "";
  });
  const [email, setEmail] = useState(() => {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw ? JSON.parse(raw).email ?? "" : "";
  });
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ name, email }));
    setSaved(true);
    const timer = setTimeout(() => setSaved(false), 1500);
    return () => clearTimeout(timer);
  }, [name, email]);

  const clear = () => {
    setName("");
    setEmail("");
    localStorage.removeItem(STORAGE_KEY);
  };

  return (
    <div>
      <input
        className="block rounded border border-slate-300 px-3 py-1.5"
        placeholder="Name"
        value={name}
        onChange={(e) => setName(e.target.value)}
      />
      <input
        type="email"
        className="mt-2 block rounded border border-slate-300 px-3 py-1.5"
        placeholder="Email"
        value={email}
        onChange={(e) => setEmail(e.target.value)}
      />
      <div className="mt-2 flex items-center gap-2">
        <button className="rounded bg-slate-200 px-3 py-1.5" onClick={clear}>
          Clear draft
        </button>
        {saved && <span className="text-sm text-green-600">Saved</span>}
      </div>
    </div>
  );
}
