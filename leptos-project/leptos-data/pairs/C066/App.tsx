import { useState } from "react";

export default function ImageFallback() {
  const [broken, setBroken] = useState(false);

  return (
    <div>
      {broken ? (
        <div className="flex h-24 w-32 items-center justify-center rounded bg-slate-200 text-slate-500">
          No image
        </div>
      ) : (
        <img
          src="https://example.com/missing.png"
          alt="demo"
          className="h-24 w-32 rounded object-cover"
          onError={() => setBroken(true)}
        />
      )}
    </div>
  );
}
