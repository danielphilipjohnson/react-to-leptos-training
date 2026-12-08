import { useState } from "react";

const cities: Record<string, string[]> = {
  FR: ["Paris", "Lyon"],
  DE: ["Berlin", "Munich"],
};

export default function CountryCity() {
  const [country, setCountry] = useState("FR");
  const [city, setCity] = useState("Paris");

  return (
    <div className="flex gap-2">
      <select className="rounded border border-slate-300 px-3 py-1.5" value={country} onChange={(e) => setCountry(e.target.value)}>
        <option value="FR">France</option>
        <option value="DE">Germany</option>
      </select>
      <select className="rounded border border-slate-300 px-3 py-1.5" value={city} onChange={(e) => setCity(e.target.value)}>
        {(cities[country] || []).map((c) => (
          <option key={c} value={c}>
            {c}
          </option>
        ))}
      </select>
    </div>
  );
}
