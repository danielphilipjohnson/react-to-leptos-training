import { useState } from "react";

export default function FileName() {
  const [file, setFile] = useState("");

  return (
    <div>
      <input
        type="file"
        className="text-sm text-slate-700"
        onChange={(e) => setFile(e.target.value.split("\\").pop() || "")}
      />
      {file && <p className="mt-1 text-slate-700">Selected: {file}</p>}
    </div>
  );
}
