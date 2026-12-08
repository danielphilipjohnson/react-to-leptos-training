import { useState } from "react";

export default function Subscribe() {
  const [subscribed, setSubscribed] = useState(false);

  return (
    <label className="flex items-center gap-2 text-slate-700">
      <input
        type="checkbox"
        checked={subscribed}
        onChange={(e) => setSubscribed(e.target.checked)}
      />
      Subscribe to newsletter
    </label>
  );
}
