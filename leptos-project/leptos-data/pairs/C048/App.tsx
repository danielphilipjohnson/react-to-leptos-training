export default function TimeGreeting({ hour }: { hour: number }) {
  const msg = hour < 12 ? "Good morning" : hour < 18 ? "Good afternoon" : "Good evening";

  return <h2 className="text-lg font-semibold text-slate-900">{msg}</h2>;
}
