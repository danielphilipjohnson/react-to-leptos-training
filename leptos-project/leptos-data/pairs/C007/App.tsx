import { useEffect, useState } from "react";

export default function MountEffect() {
  const [status, setStatus] = useState("unmounted");

  useEffect(() => {
    setStatus("mounted");
    return () => setStatus("unmounted");
  }, []);

  return <p className="text-slate-700">{status}</p>;
}
