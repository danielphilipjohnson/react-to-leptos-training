import { useState } from "react";

export default function OnlineStatus() {
  const [online, setOnline] = useState(true);

  return (
    <button className="flex items-center gap-2 text-slate-700" onClick={() => setOnline((o) => !o)}>
      <span className={online ? "h-3 w-3 rounded-full bg-green-500" : "h-3 w-3 rounded-full bg-slate-300"} />
      {online ? "Online" : "Offline"}
    </button>
  );
}
